//! What the engine's renderer is given to draw the globe: a scene of the tab's
//! own with one planet, a sun and a sky. No level holds any of it.
//!
//! The camera stands still at the middle of the scene and the planet moves in
//! front of it (`terrain_design::camera`), so every number is small where the
//! eye is, at any size of planet.

use std::sync::{Arc, Mutex};

use engine_backend::scene::components::TransformValue;
use engine_backend::scene::{
    SceneWorldExt as _, SharedScene, SpawnObject, hierarchy_transform, new_scene,
};
use engine_backend::services::gpu_renderer::{GpuRenderer, GpuRendererBuilder};
use engine_backend::subsystems::render::EditorCameraState;
use engine_backend::subsystems::render::helio_renderer::pipelines;
use glam::DVec3;
use pulsar_scene_model::attachments::NewInstance;
use pulsar_scenedb::{Entity, World};
use pulsar_world_registry::{ComponentPayload, attach_component};
use serde_json::{Value, json};
use terrain_component::{PlacedPlanet, Planet};

/// The radius of the Earth, whose air the sky's values are for.
const EARTH_KM: f64 = 6360.0;

/// The air round a planet, as the sky draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sky {
    /// From the planet's middle to the lowest ground.
    radius_km: f64,
    /// Light it scatters, against the Earth's: red, green and blue of the thin
    /// air, and the haze.
    scatter: [f64; 3],
    haze: f64,
}

impl Sky {
    /// `None` for a planet without air.
    pub fn of(planet: &Planet) -> Option<Self> {
        let (scatter, haze) = match planet.recipe.air.as_str() {
            "" | "None" => return None,
            "Thin" => ([0.35, 0.3, 0.25], 1.0),
            "Dusty" => ([1.6, 0.7, 0.35], 3.0),
            "Thick" => ([2.0, 1.6, 1.0], 4.0),
            // Earthlike, and what this version does not know.
            _ => ([1.0; 3], 1.0),
        };
        let ground = &planet.ground;
        Some(Self {
            radius_km: (ground.radius() + ground.range()[0]).max(1.0) / 1000.0,
            scatter,
            haze,
        })
    }

    /// The sky's component. A small planet gets a lower and denser air, so that
    /// from far away its edge glows as the Earth's does, and not like a ball of
    /// fog. It is not made as low as its size says, or mountains would stand
    /// out of it.
    fn component(&self) -> Value {
        let low = (self.radius_km / EARTH_KM).clamp(1.0e-6, 1.0).sqrt();
        let of_earth = [5.802e-3, 13.558e-3, 33.1e-3];
        let rayleigh: [f64; 3] = std::array::from_fn(|i| of_earth[i] * self.scatter[i] / low);
        let mie = 3.996e-3 * self.haze / low;
        json!({
            "placement": "PlanetAtOwner",
            "planet_radius_km": self.radius_km,
            "thickness_km": 100.0 * low,
            "rayleigh_scattering": rayleigh,
            "rayleigh_scale_height_km": 8.0 * low,
            "mie_scattering": [mie; 3],
            "mie_absorption": [mie * 0.11; 3],
            "mie_scale_height_km": 1.2 * low,
            "ozone_absorption": [0.65e-3 / low, 1.881e-3 / low, 0.085e-3 / low],
            "ozone_center_km": 25.0 * low,
            "ozone_width_km": 15.0 * low,
            "clouds_enabled": false,
        })
    }
}

/// What the globe shows.
#[derive(Clone)]
pub struct Shown {
    /// Where it is in front of the camera.
    pub planet: Planet,
    pub sky: Option<Sky>,
    /// The way to the sun, for the camera.
    pub sun: DVec3,
}

/// The parts of the scene that change.
pub struct Stage {
    planet: Entity,
    sun: Entity,
    sky: Entity,
    air: Option<Sky>,
}

fn attach(world: &mut World, object: Entity, class: &str, data: Value) -> Result<(), String> {
    attach_component(
        world,
        object,
        NewInstance::new(class),
        ComponentPayload::Json(data),
    )
    .map(|_| ())
    .map_err(|error| error.to_string())
}

/// The turn, in degrees, of a light that shines from `toward`.
fn shining_from(toward: DVec3) -> [f32; 3] {
    let toward = toward.try_normalize().unwrap_or(DVec3::Z);
    let (y, x) = (toward.x.atan2(toward.z), (-toward.y).asin());
    [x.to_degrees() as f32, y.to_degrees() as f32, 0.0]
}

fn spawn_sky(world: &mut World, sky: Option<&Sky>, centre: DVec3) -> Result<Entity, String> {
    let mut object = SpawnObject::new("sky");
    object.transform.position = centre.to_array();
    let object = world
        .spawn_object(object)
        .map_err(|error| error.to_string())?;
    let data = sky.map_or_else(
        || json!({ "placement": "OpenSpace", "clouds_enabled": false }),
        Sky::component,
    );
    attach(world, object, "AtmosphereComponent", data)?;
    Ok(object)
}

impl Stage {
    fn new(world: &mut World, shown: Shown) -> Result<Self, String> {
        let mut sun = SpawnObject::new("sun");
        sun.transform.rotation = shining_from(shown.sun);
        let sun = world.spawn_object(sun).map_err(|error| error.to_string())?;
        let light = json!({
            "general": { "light_type": "Directional" },
            "intensity": { "intensity": 6.0 },
            // Hills shade themselves. A shadow map has no reach from orbit.
            "shadows": { "cast_shadows": false },
        });
        attach(world, sun, "LightComponent", light)?;
        let sky = spawn_sky(world, shown.sky.as_ref(), shown.planet.centre)?;
        let planet = world.spawn();
        world.insert(planet, PlacedPlanet(shown.planet));
        Ok(Self {
            planet,
            sun,
            sky,
            air: shown.sky,
        })
    }

    /// Shows `shown` instead, all of it in one frame.
    pub fn show(&mut self, world: &mut World, shown: Shown) {
        let centre = shown.planet.centre;
        world.insert(self.planet, PlacedPlanet(shown.planet));
        if self.air != shown.sky {
            world.despawn_tree(self.sky);
            match spawn_sky(world, shown.sky.as_ref(), centre) {
                Ok(sky) => self.sky = sky,
                Err(error) => tracing::warn!("the globe has no sky: {error}"),
            }
            self.air = shown.sky;
        }
        let sun = TransformValue {
            rotation: shining_from(shown.sun),
            ..TransformValue::default()
        };
        let sky = TransformValue {
            position: centre.to_array(),
            ..TransformValue::default()
        };
        hierarchy_transform::write_transforms(world, &[(self.sun, sun), (self.sky, sky)]);
    }
}

/// A renderer and the scene it draws.
pub struct Built {
    pub engine: Arc<Mutex<GpuRenderer>>,
    pub scene: SharedScene,
    pub stage: Stage,
}

/// Makes them. It takes a while, so it runs in a task.
pub fn build(shown: Shown) -> Result<Built, String> {
    profiling::profile_scope!("Terrain::editor_scene");
    let scene: SharedScene = Arc::new(parking_lot::RwLock::new(new_scene()));
    let stage = Stage::new(&mut scene.write().world, shown)?;
    let engine = GpuRendererBuilder::new(1, 1)
        .scene_db(scene.clone())
        .build();
    pipelines::ensure_project_pipelines();
    if let Some(mailbox) = engine.editor_mailbox() {
        let shipped = pipelines::LEGACY_DEFAULT_PIPELINE.to_string();
        mailbox.set_render_pipeline(Some(pipelines::migrate_pipeline_id(shipped)));
        // Nothing in the scene moves by itself, so nothing is drawn for it.
        mailbox.set_viewport_realtime(false);
        mailbox.set_viewport_grid(false);
        mailbox.queue_camera(EditorCameraState {
            position: [0.0; 3],
            yaw: 0.0,
            pitch: 0.0,
        });
    }
    Ok(Built {
        engine: Arc::new(Mutex::new(engine)),
        scene,
        stage,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_shines_away_from_the_sun() {
        for toward in [
            DVec3::new(0.0, 0.0, 1.0),
            DVec3::new(0.3, 0.8, -0.5).normalize(),
            DVec3::new(-0.9, -0.2, 0.1).normalize(),
        ] {
            let [x, y, _] = shining_from(toward).map(|degrees| f64::from(degrees).to_radians());
            let turn = glam::DQuat::from_rotation_y(y) * glam::DQuat::from_rotation_x(x);
            // A light shines along its own -Z.
            assert!((turn * DVec3::NEG_Z + toward).length() < 1.0e-6);
        }
    }
}
