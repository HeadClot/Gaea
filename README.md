# Gaea: Planet Terrain for Pulsar

Gaea is a plugin for the [Pulsar](https://github.com/Far-Beyond-Pulsar) game engine that draws whole planets, so that a
camera can go from orbit to standing height without a loading screen or a change of scene. It doesn't use voxels. The
ground is a surface, built in tiles as you get close to it.

Its plugin id is `pulsar.terrain`.

## Status

Gaea draws a planet from a `.planet` file: continents, mountains, a climate, and biomes that grow where the climate suits
them. The planet can have any radius, is placed and turned by its object, and gets its detail where the camera is.
Without a file it is a smooth ball.

It does not have these yet:

- An editor for `.planet` files. They are JSON, so for now you copy and change one by hand
- Blending between levels of detail
- Collision
- Shadows cast by the ground
- Material textures, or water: a sea is only blue ground below sea level

## Gaea and Orrery

[Orrery](https://github.com/HeadClot/Plugin_Orrery) is a solar system layout tool for Pulsar, where designers lay out
stars, planets, moons and their orbits. Gaea is meant to be the ground of those planets: Orrery says where a world is and
how large it is, and Gaea draws it from orbit down to the surface.

In Orrery, select a planet, moon or rock, open *My own look* and choose a `.planet` file under *Planet*. *Planet seed* gives
several bodies different land from one file. The body keeps the size it has in Orrery. Without Gaea it stays a plain ball,
and so it does in Orrery's large and near view, where bodies are too small for real mountains.

What Orrery places on the ground stands at the body's radius, not on the hills yet: it can float above a valley or be
inside a mountain.

Gaea works on its own too, and doesn't need Orrery.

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
| `radius_m` | Metres from the middle to height 0. A new component has 1000; the Earth is about 6371000 |
| `planet_asset` | The `.planet` file. Without one the planet is a smooth ball |
| `seed` | Gives other land than the file's, so that one file serves several planets. 0 is the file's own |

To start, copy [`world/starts/temperate.planet`](world/starts/temperate.planet) into your project. When the file is saved,
open levels show the change. New colours show at once; new ground shows when all of it that is in view is built.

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
| `terrain_world` | `world/` | The `.planet` file, climate, biomes, heights, tiles and selection, with no engine or renderer |
| `terrain_component` | `component/` | The component, reading planet files, and what it publishes |
| `helio-pass-terrain` | `feature/` | Tiles on the GPU and the pass that draws them |

## Testing

An engine-side test, `plugins/installed/tests/terrain_flight.rs`, flies over an Earth-sized planet and compares the
depth of the drawn ground with a perfect sphere. It found no holes from 20,000 km down to 2 m. It does the same over a planet
with mountains and biomes, from 3,000 km down to 2 m, and found none there either. That test is not part of this
repository.

## Design

The [design note](docs/terrain-design.md) describes the whole plan. The code differs from it in places.

## Planned: a planet editor

![A biome is moved on the climate chart and the planet follows](docs/images/planet-editor/drag-biome.gif)

A tab in the Pulsar editor where a level designer says which biomes a planet has and where they grow. The planet file and
its ground are built; the tab is not. The picture comes from a clickable mockup.

- [Spec](docs/planet-editor-spec.md)
- [Mockup](docs/planet-editor-mockups.html): download it and open it in a browser to try it

## License

[Mozilla Public License 2.0](LICENSE).
