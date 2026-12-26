# Gaea: Planet Terrain for Pulsar

Gaea is a plugin for the [Pulsar](https://github.com/Far-Beyond-Pulsar) game engine that draws whole planets, so that a
camera can go from orbit to standing height without a loading screen or a change of scene. It doesn't use voxels. The
ground is a surface, built in tiles as you get close to it.

Its plugin id is `pulsar.terrain`.

## Status

Gaea draws a planet from a `.planet` file: continents, mountains, a climate, and biomes that grow where the climate suits
them. The planet can have any radius, is placed and turned by its object, and gets its detail where the camera is.
Without a file it is a smooth ball. A `.planet` file opens in a tab of the Pulsar editor, where you can shape the planet and
look at it from all sides.

It does not have these yet:

- Painting with brushes in the editor
- Blending between levels of detail
- Collision
- Shadows cast by the ground
- Material textures, or water: a sea is only blue ground below sea level

## The planet editor

Open a `.planet` file and it shows in a tab of the Pulsar editor: a globe drawn by the same renderer as in the game, a flat
map, the biomes with how much of the planet each one covers, and a chart that says where they grow.

![The planet editor with an Earth-like planet: biomes and presets, the globe, the climate chart, the flat map and the inspector](docs/images/editor/planet-editor.png)

**Start from a planet.** A new file offers six planets, a random one and an empty one. Try as many as you like: each click can be
undone.

![Clicking through the starting planets, then keeping one](docs/images/editor/start.gif)

| Volcanic | Desert |
| --- | --- |
| ![The volcanic starting planet](docs/images/editor/volcanic.png) | ![The desert starting planet](docs/images/editor/desert.png) |

**Move a biome by its climate.** Every biome is a dot on a chart of temperature and moisture. Drag the dot, and the biome moves
on the globe and the map. The white haze shows which climates the planet has. Double-click an empty place to add a biome.

![The savanna is dragged to a cooler, wetter climate and the planet follows](docs/images/editor/drag-biome.gif)

**Start from a preset.** Drop one of 24 biomes on the planet, and it grows wherever the climate is like that. Hold Alt, and it is
painted only there. Your own biomes can be saved as presets for the other planets of a project. Open one from the content
browser to change it.

![A swamp is dropped on the globe, then a moor is painted in one place](docs/images/editor/presets.gif)

**Change the numbers.** Type them, or drag their names. Here a planet gets an ice age, and then its sea rises.

![The equator gets colder until ice spreads, then the sea level rises](docs/images/editor/inspector.gif)

**Make variations.** *Randomise* changes a planet a little, a lot, or makes a whole new one. Close the lock beside a value,
a section or a biome first, and it stays. From the same planet, the same seed and locks always give the same result, and each
try can be undone.

![The desert is locked, then four new planets are made around it](docs/images/editor/randomise.gif)

**Find mistakes.** The editor says in plain words what is wrong, such as a biome that grows nowhere, and often fixes it with a
click.

![A desert is moved to a climate the planet does not have; the problem list says so and fixes it](docs/images/editor/problems.gif)

**Fly from orbit to the ground.** Drag to turn the planet, scroll to come closer, and double-click to land.

![Landing on a snowy mountain and flying back up](docs/images/editor/land.gif)

**See what shapes it.** Views colour the planet by its biomes, temperature, moisture, height, or what was painted.

![Going through the six views on the globe and the flat map](docs/images/editor/views.gif)

**Ask why.** Click a place and the editor says which biome grows there, why, and what would grow there next.

![Clicking places on the globe; a card explains each one](docs/images/editor/why.gif)

**Go there.** Each biome in the list has a button that flies to a place where it grows.

![Flying to a rainforest and then to the ice](docs/images/editor/go-there.gif)

**Move the sun.** A slider sets the time of day.

![Night gives way to day as the slider moves](docs/images/editor/sun.gif)

Undo, redo and save work as in the other editors, and open levels show your changes before you save.

These are planned, and not there yet:

- painting with brushes
- choosing plants and layered materials for each biome

- [Spec](docs/planet-editor-spec.md)
- [Mockup](docs/planet-editor-mockups.html): download it and open it in a browser to try it

## Gaea and Orrery

[Orrery](https://github.com/HeadClot/Plugin_Orrery) is a solar system layout tool for Pulsar, where designers lay out
stars, planets, moons and their orbits. Gaea is meant to be the ground of those planets: Orrery says where a world is and
how large it is, and Gaea draws it from orbit down to the surface.

In Orrery, select a planet, moon or rock, open *My own look* and choose a `.planet` file under *Planet*. *Planet seed* gives
several bodies different land from one file. The body keeps the size it has in Orrery. Without Gaea it stays a plain ball,
and so it does in Orrery's large and near view, where bodies are too small for real mountains.

With both plugins, Orrery also shows a picture of the planet there, with buttons to:

- make a **new planet** that suits the body, a desert for a desert world, or **edit** the one it has,
- take the **climate from the orbit**: how warm its stars and its air keep it.

![New planet gives a lava world in Orrery a file of its own, and Edit planet opens it in Gaea](docs/images/orrery/new-planet.gif)
*A new planet for a lava world. The loading is cut out.*

![A world moves to a frozen orbit in Orrery; Climate from the orbit freezes its planet in Gaea too](docs/images/orrery/climate-from-orbit.gif)
*A world moves to a cold orbit, and its planet takes the climate from there.*

Its problem list says when a base hangs in the air or sticks in a mountain, and puts it on the ground.

Each plugin works without the other: Orrery finds Gaea by name while the editor runs. Gaea's tools `planet_describe`,
`planet_create` and `planet_set_climate` are also there for AI assistants.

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

To start, make a planet file in your project, open it and choose a starting planet, or copy
[`world/starts/temperate.planet`](world/starts/temperate.planet). Open levels show the changes of an open tab before they are
saved, and those of a file that is saved elsewhere. New colours show at once; new ground shows when all of it that is in
view is built.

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
   "plugins/vendor/terrain/design",
   "plugins/vendor/terrain/editor",
   "plugins/vendor/terrain/feature",
   "plugins/vendor/terrain/world",
   ```

   and these to `[workspace.dependencies]`:

   ```toml
   terrain_plugin = { path = "plugins/vendor/terrain" }
   terrain_api = { path = "plugins/vendor/terrain/api", default-features = false }
   terrain_component = { path = "plugins/vendor/terrain/component" }
   terrain_design = { path = "plugins/vendor/terrain/design" }
   terrain_editor = { path = "plugins/vendor/terrain/editor" }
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
| `terrain_component` | `component/` | The component, reading planet files, unsaved versions, and what it publishes |
| `terrain_design` | `design/` | What the planet editor works out, such as the flat map, views and probe, with no engine or window |
| `terrain_editor` | `editor/` | The planet editor: the `.planet` file type and the tab that opens one |
| `helio-pass-terrain` | `feature/` | Tiles on the GPU and the pass that draws them |

## Testing

An engine-side test, `plugins/installed/tests/terrain_flight.rs`, flies over an Earth-sized planet and compares the
depth of the drawn ground with a perfect sphere. It found no holes from 20,000 km down to 2 m. It does the same over a planet
with mountains and biomes, from 3,000 km down to 2 m, and found none there either. That test is not part of this
repository.

## Design

The [design note](docs/terrain-design.md) describes the whole plan. The code differs from it in places.

## License

[Mozilla Public License 2.0](LICENSE).
