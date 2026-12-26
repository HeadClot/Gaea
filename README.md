# Gaea: Planet Terrain for Pulsar

Gaea is a plugin for the [Pulsar](https://github.com/Far-Beyond-Pulsar) game engine that draws whole planets, so that a
camera can go from orbit to standing height without a loading screen or a change of scene. It doesn't use voxels. The
ground is a surface, built in tiles as you get close to it.

Its plugin id is `pulsar.terrain`.

## Status

This is the first phase: **a bare, smooth planet**. It proves that the tiles, the precision and the drawing hold up
across the whole range of distances.

It draws a planet of any radius, placed and turned by its object, with detail that follows the camera.

It does not have these yet:

- Hills, craters or any other height
- Blending between levels of detail
- Collision
- Shadows cast by the ground
- Biomes, materials or oceans

## Gaea and Orrery

[Orrery](https://github.com/HeadClot/Plugin_Orrery) is a solar system layout tool for Pulsar, where designers lay out
stars, planets, moons and their orbits. Gaea is meant to be the ground of those planets: Orrery says where a world is and
how large it is, and Gaea draws it from orbit down to the surface.

The two are not connected yet. Gaea works on its own, and doesn't need Orrery.

## How it works

- **Cube sphere.** A planet is a cube pushed out into a ball. Each of the six faces is a quadtree of tiles.
- **Tiles.** Every tile is a grid of 65 by 65 points. Nearer ground is split into smaller tiles, down to points about
  0.7 m apart, and skirts along the edges cover the seams between levels.
- **Precision.** Each tile's centre is kept in 64-bit numbers, and its points are 32-bit offsets from that centre, so
  the ground doesn't shake far from the world's origin.
- **Loading.** Tiles are built on background threads as the camera moves.
- **Culling.** Tiles behind the horizon or outside the view are not drawn.

## Using it

Add a `PlanetTerrainComponent` to an object.

| Field | Meaning |
| --- | --- |
| `enabled` | Whether the planet is drawn |
| `radius_m` | Metres from the middle to the ground. A new component has 1000; the Earth is about 6371000 |

The object's position is the middle of the planet and its rotation turns it. Its scale is not used.

## Installing

Gaea builds only inside a Pulsar-Native checkout.

1. Clone it into the engine folder:

   ```
   git clone https://github.com/HeadClot/Gaea plugins/vendor/terrain
   ```

2. In the engine's root `Cargo.toml`, add these to `members`:

   ```toml
   "plugins/vendor/terrain",
   "plugins/vendor/terrain/api",
   "plugins/vendor/terrain/component",
   "plugins/vendor/terrain/feature",
   "plugins/vendor/terrain/world",
   ```

   and these to `[workspace.dependencies]`:

   ```toml
   terrain_plugin = { path = "plugins/vendor/terrain" }
   terrain_api = { path = "plugins/vendor/terrain/api", default-features = false }
   terrain_component = { path = "plugins/vendor/terrain/component" }
   terrain_world = { path = "plugins/vendor/terrain/world" }
   helio-pass-terrain = { path = "plugins/vendor/terrain/feature" }
   ```

3. Add it to the installed plugins, in name order. In `plugins/installed/Cargo.toml`, put
   `terrain_plugin = { workspace = true }` under `[dependencies]` and `"terrain_plugin/editor",` in the `editor`
   feature. In `plugins/installed/src/lib.rs`, add `pub use terrain_plugin;`.

4. Build and start the editor: `just run-linked --project-path <your project>`

## Crates

| Crate | Folder | Owns |
| --- | --- | --- |
| `terrain_plugin` | `.` | What the plugin registers with the engine |
| `terrain_api` | `api/` | The planet the renderer is handed |
| `terrain_world` | `world/` | Faces, tiles, meshes and selection, with no engine or renderer |
| `terrain_component` | `component/` | The component and what it publishes |
| `helio-pass-terrain` | `feature/` | Tiles on the GPU and the pass that draws them |

## Testing

An engine-side test, `plugins/installed/tests/terrain_flight.rs`, flies over an Earth-sized planet and compares the
depth of the drawn ground with a perfect sphere. In the phase 1 run it found no holes from 20,000 km down to 2 m. That
test is not part of this repository.

## Design

The [design note](docs/terrain-design.md) describes the whole plan. The code differs from it in places.

## Planned: a planet editor

![A biome is moved on the climate chart and the planet follows](docs/images/planet-editor/drag-biome.gif)

A tab in the Pulsar editor where a level designer says which biomes a planet has and where they grow. It isn't built yet:
the picture comes from a clickable mockup.

- [Spec](docs/planet-editor-spec.md)
- [Mockup](docs/planet-editor-mockups.html): download it and open it in a browser to try it

## License

[Mozilla Public License 2.0](LICENSE).
