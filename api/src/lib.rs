//! What Planet Terrain's crates agree on.

use glam::{DQuat, DVec3};

/// A planet as it is placed this frame, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planet {
    /// Names the planet from one frame to the next.
    pub id: u64,
    pub centre: DVec3,
    pub rotation: DQuat,
    /// Metres from its middle to its ground.
    pub radius: f64,
}

/// The payload key the scene publishes its planets under.
pub const PLANETS_KEY: &str = "terrain.planets";

/// The planets the terrain pass draws.
#[cfg(feature = "gpu")]
pub const PLANETS: helio_core::PayloadContract<Vec<Planet>> =
    helio_core::PayloadContract::new(PLANETS_KEY);
