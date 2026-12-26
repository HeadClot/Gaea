//! A planet as a cube sphere: six faces, each a quadtree of tiles.
//!
//! Everything is in the planet's own frame, its middle at zero. Distances are
//! `f64`; only offsets from a tile's centre are `f32`.

mod mesh;
mod select;
mod tile;

pub use mesh::{GRID, TileMesh, VERTICES, Vertex, indices};
pub use select::{Selection, Tiles, View, select};
pub use tile::{TileBounds, TileId, finest_level};
