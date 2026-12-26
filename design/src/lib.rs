//! What a planet editor does, without a window, a renderer or an engine.
//!
//! - [`camera`]: where the globe is seen from, from far away to eye height.
//! - [`look`]: the views, their colours and legends.
//! - [`map`]: the whole planet on one flat picture.
//! - [`picture`]: a small picture of a planet.
//! - [`probe`]: why a place is what it is.
//! - [`shares`]: how much of the planet each biome covers.
//! - [`starts`]: the planets a new file can begin from.
//!
//! What a planet is, and the ground that follows from it, is in
//! `terrain_world`. Directions are from the planet's middle in its own frame,
//! north along +Y.

pub mod camera;
pub mod look;
pub mod map;
pub mod picture;
pub mod probe;
pub mod shares;
pub mod starts;
