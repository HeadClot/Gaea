//! The planet component, and the planets it publishes for drawing.

use std::any::Any;
use std::sync::Arc;

use engine_class_derive::{engine_class, world_component};
use glam::DQuat;
use pulsar_scene_model::attachments::{self, ComponentOwner};
use pulsar_scene_model::hierarchy_transform::world_matrix_of;
use pulsar_scenedb::World;

pub mod library;

use library::Answer;
pub use terrain_api::{PLANETS_KEY, Planet};
pub use terrain_world;

pulsar_world_registry::asset_path_type! {
    /// A planet file, project-relative.
    pub PlanetPath,
    empty = "Smooth ball",
    extensions = ["planet"]
}

/// A planet's ground. The object's place and turn are the planet's middle and
/// turn; its scale is not used.
#[engine_class(category = "Rendering", clone, debug, serialize, deserialize)]
#[serde(default)]
pub struct PlanetTerrainComponent {
    #[property]
    pub enabled: bool,
    /// Metres from the middle to the ground.
    #[property]
    pub radius_m: f64,
    /// The planet: its land, climate and biomes. Without one it is a smooth
    /// ball.
    // Ends in `_asset`, by which packaging knows the game needs the file.
    #[property]
    pub planet_asset: PlanetPath,
    /// Gives this planet other land than the file's, so that one file serves
    /// several. 0 is the file's own.
    #[property]
    pub seed: u32,
}

impl Default for PlanetTerrainComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            radius_m: 1000.0,
            planet_asset: PlanetPath::default(),
            seed: 0,
        }
    }
}

// A world class, registered by the plugin's root (not here).
#[world_component]
impl PlanetTerrainComponent {}

impl PlanetTerrainComponent {
    /// Its ground, to ask for heights, climate and biomes. `None` while its
    /// file is being read, and when it is off.
    pub fn ground(&self) -> Option<Arc<terrain_world::Ground>> {
        match self.answer()? {
            Answer::Ready(_, ground) | Answer::Failed(_, ground, _) => Some(ground),
            Answer::Waiting => None,
        }
    }

    fn is_shown(&self) -> bool {
        self.enabled && self.radius_m.is_finite() && self.radius_m > 0.0
    }

    fn answer(&self) -> Option<Answer> {
        let seed = (self.seed != 0).then_some(u64::from(self.seed));
        self.is_shown()
            .then(|| library::ground(&self.planet_asset.0, self.radius_m, seed))
    }
}

/// Every planet of `world` there is to draw. What is wrong with the others'
/// files goes into `problems`.
pub fn planets(world: &World, problems: &mut Vec<String>) -> Vec<Planet> {
    world
        .query::<(&PlanetTerrainComponent, &ComponentOwner)>()
        .filter_map(|(instance, (planet, owner))| {
            if !planet.is_shown() || !attachments::is_enabled(world, instance) {
                return None;
            }
            let at = world_matrix_of(world, owner.entity())?;
            let (_, rotation, centre) = at.to_scale_rotation_translation();
            let (recipe, ground) = match planet.answer()? {
                Answer::Ready(recipe, ground) => (recipe, ground),
                Answer::Failed(recipe, ground, problem) => {
                    problems.push(problem);
                    (recipe, ground)
                }
                Answer::Waiting => return None,
            };
            Some(Planet {
                id: instance.0,
                centre,
                rotation: if rotation.is_finite() {
                    rotation
                } else {
                    DQuat::IDENTITY
                },
                ground,
                recipe,
            })
        })
        .collect()
}

/// The scene's payload (`ScenePayloadRegistration`).
pub fn publish_planets(
    world: &World,
    problems: &mut Vec<String>,
) -> Option<Arc<dyn Any + Send + Sync>> {
    let planets = planets(world, problems);
    (!planets.is_empty()).then(|| Arc::new(planets) as Arc<dyn Any + Send + Sync>)
}

/// Whether a planet's file is still being read.
pub fn settling(world: &World) -> bool {
    world
        .query::<&PlanetTerrainComponent>()
        .any(|(_, planet)| planet.is_shown() && library::is_waiting(&planet.planet_asset.0))
}
