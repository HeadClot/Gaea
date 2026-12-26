# Seamless space-to-planet terrain: design

> The recipe, heights and biomes here were replaced by the `.planet` file: see
> [planet-editor-spec.md](planet-editor-spec.md#what-the-terrain-design-has-to-change).

Written 2026-12-26.

## Summary

A new plugin, `pulsar.terrain`, draws planets as a cube sphere of heightfield tiles, one quadtree per face. The same
tree serves orbit and ground, so landing has no model swap or loading screen. Orrery places it and no longer needs the
voxel plugin.

This note rests on reading the code of the time. When it was written nothing had been built or measured, and every cost
figure is an estimate.

**Goals**

- Earth and Moon sized planets, from orbit down to about 0.6 m between vertices.
- The same ground for drawing, collision, queries and structure placement.
- The same recipe gives the same ground on every machine.
- Per-frame cost follows what is visible, not the size of the planet.

**Not in this design**

- Caves, overhangs and digging, which a heightfield cannot hold.
- Rivers and eroded landforms. They come later as a new generator version.
- Hand sculpting and terrain editing tools.

**Decisions**

| Choice | Taken | Instead of | Because |
| --- | --- | --- | --- |
| Surface | Cube sphere quadtree of fixed-grid tiles | Concurrent binary trees | Collision needs tiles anyway; no 64-bit shader arithmetic |
| Heights | CPU, 64-bit, cached | GPU compute | One answer for drawing and physics, the same on every machine |
| Owner | A terrain plugin | Code inside Orrery | Useful without Orrery; one owner per concept |
| Ray tracing | Terrain's own acceleration structure and tracer | Sharing the meshes' structure | No dependency on the meshes feature |

## Crates and ownership

The plugin lives at `plugins/vendor/terrain/`, following the voxel plugin's split. It is a plugin-layer crate set, and
no core, editor or Helio crate learns that terrain exists. Its repository is
[Gaea](https://github.com/HeadClot/Gaea).

| Crate | Folder | Owns | Depends on |
| --- | --- | --- | --- |
| `terrain_plugin` | `.` | `pulsar-plugin.toml`; the only place that registers anything | the others |
| `terrain_api` | `api/` | `component_api!`, the height query trait, GPU row layouts and WGSL snippets; no statics | |
| `terrain_world` | `world/` | Face maths, the height function, tile and collision block building, the cache and its workers. No engine, editor or renderer dependency | |
| `terrain_component` | `component/` | `PlanetTerrainComponent`, scene rows, gravity, solids, camera ground answers. This is what a game links | `terrain_api`, `terrain_world` |
| `terrain_feature` | `feature/` | Tile selection and upload, drawers, tracer, render settings | `terrain_api`, `terrain_world` |
| `terrain_design` | `design/` | What the planet editor works out, without an engine or a window | `terrain_world` |
| `terrain_editor` | `editor/` | The planet editor: the `.planet` file type and its tab | `terrain_component`, `terrain_design`, `terrain_world` |

Two things are reused and not copied. The cube face mapping comes from `pulsar_solids::round::OnFace`. The indirect
draw helper now sits in the meshes plugin's `helio-mesh-api`, but it knows nothing about meshes. It moves into Helio
core in the first phase, so terrain does not depend on the meshes plugin.

## Contracts

The plugin provides two contracts and meets everything else through ones that already exist.

```toml
id = "pulsar.terrain"
name = "Planet Terrain"
enabled_by_default = true
provides = [
  { id = "pulsar.terrain.classes", kind = "class", members = ["PlanetTerrainComponent"], version = 1 },
  { id = "pulsar.terrain.api", kind = "api", members = ["terrain_api"], version = 1 },
]
requires = [
  { id = "pulsar.sky.classes", optional = true },
  { id = "pulsar.foliage.api", optional = true },
  { id = "pulsar.materials.api", optional = true },
  { id = "pulsar.lights.api", optional = true },
]
root = "terrain_plugin"
```

### The component

The object's `Transform` is the planet's centre and turn. The properties are the recipe.

| Property | Type | Meaning |
| --- | --- | --- |
| `radius_m` | f64 | Radius without hills or valleys, at game size |
| `seed` | u64 | Selects the landscape |
| `generator` | u32 | Version of the height function; a released version never changes |
| `relief_m` | f64 | Highest minus lowest ground |
| `sea_level_m` | f64 | Height used for shore colours |
| `gravity_m_s2` | f64 | Pull at `radius_m` |
| `air` | string | Passed to the sky's `follow_ground` |
| `look` | list | Ground materials by height, slope and latitude |

### Height query

`terrain_api` offers one trait, found in the `World`, for code that must stand things on the ground. It takes a batch of
directions and fills a caller's buffer with heights, without allocating. It is a pure function of the recipe, so it
answers before any tile exists. It needs a case in `plugin_api_costs`.

### Existing contracts the plugin answers

| Contract | What terrain registers | Effect |
| --- | --- | --- |
| `pulsar_gravity::GravityRegistration` | One `Well` per planet | Falling, character up, camera up and round water |
| `pulsar_solids::SolidsRegistration` | One `SolidSource` per planet: `ball`, `frame`, `blocks`, `block`, `columns`, `footing`, `round_footing`, `raycast`, `surface_at` | Physics, fluids and whatever walks |
| Camera ground methods | `eye_altitude`, `ground_up_x/y/z`, `ground_lift`, `clip_near`, `clip_far` | Camera speed by altitude, never inside the ground |
| `SceneRowsRegistration` | `terrain.planets` rows | The feature sees planets without reading components |
| `Phase::GBuffer`, `Phase::ShadowCasters` | One drawer each | Depth, lighting, occlusion |
| Ray streams | One `Tracer` | Ray-traced shadows and bounce light |
| `SettingsGroupRegistration` | Grid size, pixel error, tile budget, shadow and ray distance | Quality scales up and down |
| `AtmosphereComponent::follow_ground` | Called by name when the recipe has air | Sky centred on the planet |
| Foliage `GroundGeometry` and ground hits | Cube face chart and hit pass | Foliage on planets, in a later phase |

## Surface geometry

A tile is named by face, level and two grid coordinates, and holds 65 × 65 vertices in the recommended setting.

**Mapping.** Faces are cut by equal angles, using `OnFace` from `pulsar_solids`. Tiles, collision columns and foliage
then share one set of face coordinates.

**Levels.** An Earth face edge is about 10,000 km and the Moon's about 2,700 km.

| Body | Finest level | Tile edge | Vertex spacing |
| --- | --- | --- | --- |
| Earth, 6,371 km | 18 | 38 m | 0.6 m |
| Moon, 1,737 km | 16 | 42 m | 0.65 m |

**Selection.** A node splits when the camera is closer than a factor times its edge length. The factor comes from the
pixel-error setting and the output resolution. Neighbours differ by at most one level. A parent stays drawn until all
four children are ready, so there are never holes.

**Transitions.** Each vertex also carries its height on the parent grid, and the vertex shader blends between them by
distance. The previous position uses the same blend, so motion vectors stay correct. Short skirts cover what is left at
level borders.

**Culling.** The CPU culls each node against the view and against the planet's horizon, with a box grown by the node's
height range. Culling against the depth pyramid comes later.

**Precision.** A 32-bit float resolves only 0.5 m at Earth's radius, so no vertex is ever stored relative to the
planet's centre.

- A tile stores its centre in 64 bits, in the planet's frame.
- Vertices are 32-bit offsets from that centre.
- Each frame the CPU places each visible tile as planet transform, then tile centre, minus the renderer's world origin,
  all in 64 bits.
- Only that small result is sent to the GPU.

Depth needs nothing new: Helio already uses 32-bit reverse-Z with an infinite far plane.

**From far away.** The six root tiles are the planet, about 49,000 triangles. No separate impostor or ball mesh is
needed.

## Heights, tiles and workers

Height is a pure function of the recipe and a direction from the planet's centre, computed in 64 bits by
`terrain_world`.

**Same result everywhere.** The function uses integer lattice hashing, basic arithmetic, square roots and `libm`. It
never uses the platform's trigonometry, which follows Orrery's rule. Stored digit tests guard each generator version.

**Layers of the first generator.** Continents, then mountain ridges weighted by a mask, then hills and ground detail. A
coarse tile leaves out octaves smaller than its vertex spacing, so it does not alias. The finest level includes all of
them.

**Physics matches the picture.** Collision blocks are always built at the finest level, whatever the camera does. Near a
player, the drawn level is that same one.

**Workers.** Tiles are built on `helio_tasks` services, ordered by how large their error is on screen. The frame never
waits for them.

**Memory.** The cache is a fixed budget that drops the least recently used tiles. About 17 bytes per vertex gives
roughly 70 KB per tile, so 1,024 tiles take about 75 MB. The budget is a setting. Nothing is written to disk in the
first version.

**Scaling.** Work follows the number of new tiles, which follows camera speed, and it spreads over all cores. A moving
camera looks ahead along its velocity. If tiles cannot keep up, the parent stays and detail arrives late.

## Rendering

Terrain is one more G-buffer drawer, so lighting, ambient occlusion, reflections and fog work without changes.

| Node | Where | Does |
| --- | --- | --- |
| `terrain_tiles` | prepare | Selects nodes from the camera, asks for missing tiles, uploads ready ones through `FrameUploads` under a byte budget, writes draw arguments |
| `terrain_gbuffer` | `Phase::GBuffer` | One indirect multi-draw of all visible tiles with a shared index buffer |
| `terrain_shadows` | `Phase::ShadowCasters` | Draws the tiles in each shadow face, using a coarser cut at distance |
| `terrain_rays` | `Tracer` | Ray query against terrain's own acceleration structure |

**Shadows and bounce light.** The shadow atlas is only built without ray queries or in a few other cases, so a tracer is
required, not optional. Terrain builds one static BLAS (ray acceleration structure) per tile with Helio's
`BlasManager`, and keeps its own top-level structure. Far tiles use coarser cuts. BLAS memory is the main unknown and is
measured in the second phase. Mountain shadows from orbit, beyond the ray distance setting, use a march over the height
data.

**Materials.** The first version colours ground by height, slope and latitude. The next uses the scene's material table
and texture streaming, as the voxel plugin's `scene_materials.wgsl` does, with texture coordinates from tile-local
positions. Fine normal detail is computed in the shader from integer noise coordinates per tile, because it is only
visual.

**Sky.** `follow_ground` centres an atmosphere on the planet. Only one planet at a time gets clouds and aerial
perspective, so moving between two planets with air may show a change. That is a sky plugin limit and is listed as a
risk.

**Ocean.** A water volume on the planet object is already round, because the water plugin reads gravity wells. Terrain
adds no water code.

**Absent plugins.** Without sky there is no air, without materials the built-in colours are used, and without lights the
frame's stand-ins apply.

## Physics, moving planets and Orrery

Physics already handles ground that moves and turns, so terrain only has to report where the planet is.

**Collision.** `blocks` names finest-level patches of 32 × 32 quads in the planet's frame. `block` answers `Loading`
until the triangles exist, and physics waits. Physics only asks near dynamic bodies and characters, so cost follows
bodies, not planet size.

**Moving planets.** A source's `frame` is the planet's placement. Physics hangs colliders on anchor bodies that follow
it, which carries whatever rests on them. Fast orbits combined with a fast game clock have not been tried. The separate
reference-frame change in the physics plugin is still marked as a prototype, and this design does not depend on it.

**Orrery changes**

- `pulsar-plugin.toml`: drop both voxel requirements; add `pulsar.terrain.classes` and `pulsar.terrain.api` as optional.
  Without terrain, bodies stay plain balls.
- `.starsystem`: a body gets optional terrain settings with a default. Raise `FORMAT`, turn old voxel settings into
  terrain settings, and keep an old file as a test.
- `wanted.rs`: a body with terrain asks for a terrain object in place of a ball. `sync.rs` makes it and updates it like
  any other body.
- *Make voxel planets*, `planets.rs` and the time freeze on those planets are removed. Terrain holds no player edits, so
  the level need not own it.
- Structures on the ground: `core/src/ground.rs` keeps the flat-face height for balls. The component adds the terrain
  height from the height query.
- The radius passed to terrain is the game radius, including `size_scale`.

Moving a base onto real terrain changes where it stands in existing systems. This happens once, when a body switches
terrain on.

## Cost and comparison

Per-frame cost follows visible tiles, a few hundred in a typical view, or one to three million triangles. These are
estimates to be replaced by measurements.

| Cost | Grows with |
| --- | --- |
| CPU per frame | Visible nodes and planets on screen |
| Tile building | Camera speed and detail setting; spread over cores |
| GPU drawing | Visible tiles × grid size, plus shadow faces |
| GPU ray memory | Resident tiles within ray distance |
| Physics | Bodies touching or near the ground |

| Approach | Strength | Where it breaks | Here |
| --- | --- | --- | --- |
| Chunked and CDLOD quadtrees | Simple, well understood, tiles double as collision data | CPU selection and many tiles at very high detail | Chosen |
| Concurrent binary trees ([Benyoub and Dupuy 2024](https://arxiv.org/html/2407.02215)) | GPU subdivision of a whole planet | Needs 64-bit shader support; still needs height data and collision | Can replace selection later |
| Flat terrain systems with large worlds | Mature editing tools | Assume a flat ground with one up direction | Not suitable |
| Voxel planets | Caves, digging | Cost and complexity Orrery does not need | Ruled out |

The strongest argument for the alternative is GPU cost at very high triangle density. The tile cache, height function
and every contract here stay the same if selection moves to the GPU later.

## Order of work

Each phase ends in something that can be checked.

1. **Bare planet.** Face maths, quadtree, precision scheme and a G-buffer drawer. Done when a flight from orbit to 2 m
   shows no jitter or cracks, and tile rate and frame time are recorded.
2. **Ground.** Height generator, workers, morphing, colours, tracer and shadow drawer. Done when digit tests pass and
   BLAS memory is known.
3. **Standing on it.** Solid source, gravity well, camera answers, atmosphere. Done when a character walks on a turning
   planet in Play and in a packaged game.
4. **Orrery.** The changes listed above. Done when the sample systems open, old files convert and bases stand on the
   ground.
5. **Depth.** Materials, ocean shores, foliage, erosion.

### Verification

- `just arch`, `cargo repo-check plugins`, `cargo test -p one_owner`.
- `plugin_api_costs` for `terrain_api`; layout tests for the GPU rows.
- `plugin_pass_lists` and `render_acceptance` before and after.
- Cross-plugin tests in `plugins/installed/tests`.
- Earth and Moon sized scenes, with each optional plugin switched off in turn.

### Risks

| Risk | Response |
| --- | --- |
| Ray structure memory is too high | Shorter ray distance and coarser cuts; a height-march tracer as the fallback design |
| Tiles fall behind a fast ship | Look-ahead and coarser cut; if still short, move height building to the GPU for drawing only |
| Sky changes between two planets | Raise with the sky plugin before phase 3 |
| Physics on fast-moving planets jitters | Test at the start of phase 3 |
| Noise landscapes look uniform | Erosion as generator version 2 |

### Open questions

- [x] Is `terrain` the right plugin name, and should it be its own repository from the start? *Yes: Gaea, with the id
  `pulsar.terrain`.*
- [ ] Should the voxel feature in Orrery be removed at once, or only when terrain replaces it?
- [ ] Must Orrery's games support hardware without ray queries in the first release?
- [ ] Is Earth size the largest planet that must work?
