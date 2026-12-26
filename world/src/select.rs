//! Which tiles a view draws.

use glam::{DVec3, DVec4};

use crate::{TileBounds, TileId, finest_level};

/// A node splits when the camera is nearer than this many of its sides.
const SPLIT: f64 = 2.5;

/// What the view sees from, in the planet's frame.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: DVec3,
    /// Planes `n·p + w >= 0` inside, `n` of unit length; a zero plane passes
    /// everything.
    pub frustum: [DVec4; 6],
}

/// The tiles there are.
pub trait Tiles {
    /// Whether `tile` can be drawn now. Asking keeps it.
    fn ready(&mut self, tile: TileId) -> bool;
}

/// What [`select`] found.
#[derive(Debug, Default)]
pub struct Selection {
    /// Tiles to draw.
    pub draw: Vec<TileId>,
    /// Tiles to build, with how much each is needed (more is sooner).
    pub wanted: Vec<(TileId, f64)>,
}

impl Selection {
    fn clear(&mut self) {
        self.draw.clear();
        self.wanted.clear();
    }
}

/// Whether the planet itself, or the view's edge, hides all of a tile.
fn hidden(view: &View, radius: f64, bounds: &TileBounds) -> bool {
    let outside = view
        .frustum
        .iter()
        .any(|plane| plane.truncate().dot(bounds.centre) + plane.w < -bounds.radius);
    if outside {
        return true;
    }
    let distance = view.eye.length();
    if distance <= radius {
        return false;
    }
    // The angle from under the eye to the horizon, and what the tile reaches
    // past its middle.
    let horizon = (radius / distance).acos();
    let reach = 2.0 * (bounds.radius / (2.0 * radius)).min(1.0).asin();
    let away = (view.eye / distance).angle_between(bounds.centre);
    away > horizon + reach
}

/// How urgently a tile is needed: how large it looks.
fn need(view: &View, bounds: &TileBounds) -> f64 {
    bounds.edge / (view.eye.distance(bounds.centre) - bounds.radius).max(1.0)
}

/// The tiles of a planet of `radius` for `view`. A node is drawn until every
/// child in view is ready, so there are no holes.
pub fn select(radius: f64, view: &View, tiles: &mut impl Tiles, out: &mut Selection) {
    out.clear();
    let finest = finest_level(radius);
    for face in 0..6 {
        let root = TileId::root(face);
        let bounds = root.bounds(radius);
        if tiles.ready(root) {
            visit(radius, finest, view, root, bounds, tiles, out);
        } else {
            out.wanted.push((root, f64::MAX));
        }
    }
}

/// `tile` is ready.
fn visit(
    radius: f64,
    finest: u8,
    view: &View,
    tile: TileId,
    bounds: TileBounds,
    tiles: &mut impl Tiles,
    out: &mut Selection,
) {
    if hidden(view, radius, &bounds) {
        return;
    }
    let gap = view.eye.distance(bounds.centre) - bounds.radius;
    if tile.level >= finest || gap >= bounds.edge * SPLIT {
        out.draw.push(tile);
        return;
    }
    let children = tile.children().map(|child| (child, child.bounds(radius)));
    let mut all = true;
    let mut ready = [false; 4];
    for ((child, bounds), ready) in children.iter().zip(&mut ready) {
        if hidden(view, radius, bounds) {
            continue;
        }
        *ready = tiles.ready(*child);
        if !*ready {
            all = false;
            out.wanted.push((*child, need(view, bounds)));
        }
    }
    if !all {
        out.draw.push(tile);
        return;
    }
    for ((child, bounds), ready) in children.into_iter().zip(ready) {
        if ready {
            visit(radius, finest, view, child, bounds, tiles, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const EARTH: f64 = 6_371_000.0;

    struct Every;

    impl Tiles for Every {
        fn ready(&mut self, _: TileId) -> bool {
            true
        }
    }

    struct Some_(HashSet<TileId>);

    impl Tiles for Some_ {
        fn ready(&mut self, tile: TileId) -> bool {
            self.0.contains(&tile)
        }
    }

    fn all_round(eye: DVec3) -> View {
        View {
            eye,
            frustum: [DVec4::ZERO; 6],
        }
    }

    fn selected(eye: DVec3, tiles: &mut impl Tiles) -> Selection {
        let mut out = Selection::default();
        select(EARTH, &all_round(eye), tiles, &mut out);
        out
    }

    #[test]
    fn from_far_away_the_faces_in_sight_are_the_planet() {
        let out = selected(DVec3::X * EARTH * 100.0, &mut Every);
        assert!(
            !out.draw.is_empty() && out.draw.len() <= 5,
            "{:?}",
            out.draw
        );
        assert!(out.draw.iter().all(|t| t.level == 0));
    }

    #[test]
    fn near_the_ground_it_reaches_the_finest_level_under_the_eye() {
        let way = DVec3::new(0.3, 0.8, -0.2).normalize();
        let out = selected(way * (EARTH + 2.0), &mut Every);
        let finest = finest_level(EARTH);
        assert!(out.draw.iter().any(|t| t.level == finest));
        assert!(out.draw.len() < 1000, "{}", out.draw.len());
    }

    /// Drawn tiles that touch are at most one level apart, also across the
    /// cube's edges.
    #[test]
    fn neighbours_differ_by_one_level_at_most() {
        for way in [
            DVec3::new(0.3, 0.8, -0.2),
            DVec3::new(1.0, 1.0, 0.0),
            DVec3::new(1.0, 1.0, 1.0),
            DVec3::Z,
        ] {
            for height in [2.0, 500.0, 40_000.0, 2_000_000.0] {
                let eye = way.normalize() * (EARTH + height);
                let out = selected(eye, &mut Every);
                let drawn: HashSet<_> = out.draw.iter().copied().collect();
                let level_at = |up: DVec3| {
                    let at = pulsar_solids::round::OnFace::toward(up);
                    (0..=finest_level(EARTH)).find(|&level| {
                        let cells = f64::from(1u32 << level);
                        let cell = |a: f64| {
                            (((a + std::f64::consts::FRAC_PI_4) / std::f64::consts::FRAC_PI_2
                                * cells) as u32)
                                .min((1u32 << level) - 1)
                        };
                        drawn.contains(&TileId {
                            face: at.face,
                            level,
                            x: cell(at.angles[0]),
                            y: cell(at.angles[1]),
                        })
                    })
                };
                for tile in &out.draw {
                    // Just past the middle of each side.
                    for at in [[-0.01, 0.5], [1.01, 0.5], [0.5, -0.01], [0.5, 1.01]] {
                        if let Some(other) = level_at(tile.up(at)) {
                            assert!(
                                other.abs_diff(tile.level) <= 1,
                                "{tile:?} beside level {other} at height {height}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_node_is_drawn_until_its_children_are_ready() {
        let eye = DVec3::X * (EARTH + 2.0);
        let mut tiles = Some_((0..6).map(TileId::root).collect());
        let out = selected(eye, &mut tiles);
        assert!(out.draw.contains(&TileId::root(0)));
        assert!(
            TileId::root(0)
                .children()
                .iter()
                .any(|child| out.wanted.iter().any(|(t, _)| t == child))
        );
    }

    #[test]
    fn what_is_behind_the_planet_is_not_drawn() {
        let out = selected(DVec3::X * (EARTH + 2.0), &mut Every);
        assert!(out.draw.iter().all(|t| t.face != 1), "{:?}", out.draw);
    }
}
