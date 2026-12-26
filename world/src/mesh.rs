//! A tile's vertices, and the triangles every tile shares.

use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Vec3};

use crate::TileId;

/// Quads along a tile's side.
pub const GRID: u32 = 64;

const SIDE: u32 = GRID + 1;
const PERIMETER: u32 = GRID * 4;

/// Vertices of a tile: its grid, then its skirt.
pub const VERTICES: u32 = SIDE * SIDE + PERIMETER;

/// How far a skirt hangs, in grid spacings.
const SKIRT: f64 = 2.0;

/// A vertex as the GPU reads it.
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    /// From the tile's centre, in the planet's frame.
    pub offset: [f32; 3],
    /// The way out there, `x`, `y` and `z` as signed bytes.
    pub normal: u32,
}

/// A tile ready to upload.
#[derive(Clone, Debug)]
pub struct TileMesh {
    /// What the offsets are from, in the planet's frame.
    pub centre: DVec3,
    pub vertices: Vec<Vertex>,
}

fn pack(normal: DVec3) -> u32 {
    let byte = |v: f64| u32::from((v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8);
    byte(normal.x) | byte(normal.y) << 8 | byte(normal.z) << 16
}

/// The grid index of perimeter vertex `n`, walking the edge counter-clockwise
/// seen from outside.
fn rim(n: u32) -> u32 {
    let (side, step) = (n / GRID, n % GRID);
    let (x, y) = match side {
        0 => (step, 0),
        1 => (GRID, step),
        2 => (GRID - step, GRID),
        _ => (0, GRID - step),
    };
    y * SIDE + x
}

impl TileMesh {
    pub fn build(radius: f64, tile: TileId) -> Self {
        let centre = tile.up([0.5, 0.5]) * radius;
        let skirt = radius * tile.span() / f64::from(GRID) * SKIRT;
        let vertex = |x: u32, y: u32, drop: f64| {
            let at = [x, y].map(|v| f64::from(v) / f64::from(GRID));
            let up = tile.up(at);
            Vertex {
                offset: (up * (radius - drop) - centre).as_vec3().to_array(),
                normal: pack(up),
            }
        };
        let mut vertices = Vec::with_capacity(VERTICES as usize);
        for y in 0..SIDE {
            vertices.extend((0..SIDE).map(|x| vertex(x, y, 0.0)));
        }
        for n in 0..PERIMETER {
            let at = rim(n);
            vertices.push(vertex(at % SIDE, at / SIDE, skirt));
        }
        Self { centre, vertices }
    }

    pub fn offset(&self, index: u32) -> Vec3 {
        Vec3::from(self.vertices[index as usize].offset)
    }
}

/// The triangles of any tile, counter-clockwise seen from outside.
pub fn indices() -> Vec<u32> {
    let mut out = Vec::with_capacity(((GRID * GRID + PERIMETER) * 6) as usize);
    for y in 0..GRID {
        for x in 0..GRID {
            let a = y * SIDE + x;
            let (b, c, d) = (a + 1, a + SIDE + 1, a + SIDE);
            out.extend([a, b, c, a, c, d]);
        }
    }
    let below = SIDE * SIDE;
    for n in 0..PERIMETER {
        let next = (n + 1) % PERIMETER;
        let (p0, p1) = (rim(n), rim(next));
        let (s0, s1) = (below + n, below + next);
        out.extend([p0, s0, s1, p0, s1, p1]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_triangles_face_out_on_every_face() {
        let indices = indices();
        for face in 0..6 {
            let tile = TileId::root(face).children()[1];
            let mesh = TileMesh::build(1000.0, tile);
            for t in indices[..(GRID * GRID * 6) as usize].chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.offset(i).as_dvec3());
                let out = mesh.centre + (a + b + c) / 3.0;
                assert!((b - a).cross(c - a).dot(out) > 0.0);
            }
        }
    }

    #[test]
    fn skirt_triangles_face_away_from_the_tile() {
        let tile = TileId::root(2).children()[0].children()[3];
        let mesh = TileMesh::build(1000.0, tile);
        for t in indices()[(GRID * GRID * 6) as usize..].chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.offset(i).as_dvec3());
            let away = (a + b + c) / 3.0;
            assert!((b - a).cross(c - a).dot(away) > 0.0);
        }
    }

    #[test]
    fn neighbours_share_their_edge_vertices_at_earth_size() {
        let radius = 6_371_000.0;
        let left = TileId {
            face: 0,
            level: 18,
            x: 1000,
            y: 77,
        };
        let right = TileId { x: 1001, ..left };
        let (a, b) = (
            TileMesh::build(radius, left),
            TileMesh::build(radius, right),
        );
        for y in 0..SIDE {
            let ours = a.centre + a.offset(y * SIDE + GRID).as_dvec3();
            let theirs = b.centre + b.offset(y * SIDE).as_dvec3();
            assert!(ours.distance(theirs) < 1.0e-4, "{}", ours.distance(theirs));
        }
    }
}
