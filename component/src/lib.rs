//! The planet component, and the planets it publishes for drawing.

use std::any::Any;
use std::sync::Arc;

use engine_class_derive::{engine_class, world_component};
use glam::DQuat;
use pulsar_scene_model::attachments::{self, ComponentOwner};
use pulsar_scene_model::hierarchy_transform::world_matrix_of;
use pulsar_scenedb::World;

pub use terrain_api::{PLANETS_KEY, Planet};

/// A planet's ground. The object's place and turn are the planet's middle and
/// turn; its scale is not used.
#[engine_class(category = "Rendering", clone, debug, serialize, deserialize)]
pub struct PlanetTerrainComponent {
    #[property]
    pub enabled: bool,
    /// Metres from the middle to the ground.
    #[property]
    pub radius_m: f64,
}

impl Default for PlanetTerrainComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            radius_m: 1000.0,
        }
    }
}

// A world class, registered by the plugin's root (not here).
#[world_component]
impl PlanetTerrainComponent {}

/// Every planet of `world` there is to draw.
pub fn planets(world: &World) -> Vec<Planet> {
    world
        .query::<(&PlanetTerrainComponent, &ComponentOwner)>()
        .filter_map(|(instance, (planet, owner))| {
            let radius = planet.radius_m;
            if !planet.enabled || !(radius > 0.0) || !attachments::is_enabled(world, instance) {
                return None;
            }
            let at = world_matrix_of(world, owner.entity())?;
            let (_, rotation, centre) = at.to_scale_rotation_translation();
            Some(Planet {
                id: instance.0,
                centre,
                rotation: if rotation.is_finite() {
                    rotation
                } else {
                    DQuat::IDENTITY
                },
                radius,
            })
        })
        .collect()
}

/// The scene's payload (`ScenePayloadRegistration`).
pub fn publish_planets(
    world: &World,
    _problems: &mut Vec<String>,
) -> Option<Arc<dyn Any + Send + Sync>> {
    let planets = planets(world);
    (!planets.is_empty()).then(|| Arc::new(planets) as Arc<dyn Any + Send + Sync>)
}
