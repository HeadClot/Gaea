# Planet editor: spec

Written 2026-12-26. It builds on [terrain-design.md](terrain-design.md).

## Summary

A tab in the Pulsar editor where a level designer makes a planet by saying which biomes it has and where they grow. A
planet is one file, `.planet`. The same file gives the same ground in the editor, in the game and on every machine.

The main control is the **climate chart**: temperature one way, moisture the other. Each biome is a dot on it. Drag the
dot and the biome moves on the globe, on the map and on the ground at once.

**Target:** a good planet in 5 minutes, and a usable one from a preset in 30 seconds.

**Mockups:** [planet-editor-mockups.html](planet-editor-mockups.html). Open it in a browser. The chart, globe, brushes and
randomiser respond, using a simplified version of the biome rules below.

Phases 1 to 3 are built: the file and its ground, the tab that shows a planet, and the chart, inspector, presets and checks
that change it. No designer has tried them yet; see [Phases](#phases). Unless a number is called measured, it is an estimate
or a target.

**Main decisions**

| Choice | Taken | Instead of | Because |
| --- | --- | --- | --- |
| Owner | Gaea (`pulsar.terrain`) | Orrery | Planets are useful without solar systems, and each concept has one owner |
| Placing biomes | Dots on a climate chart, plus a few special rules | A node graph, or rectangles in a table | No gaps or overlaps are possible, and one drag is one change |
| What is saved | The rules and the brush strokes | Baked biome maps | Small, readable, sharp at any distance, and the same everywhere |
| Preview | The engine's own terrain renderer | A separate preview shader | What the designer sees is what the game draws |
| Random | Writes ordinary values into the file | A seed that is expanded while the game runs | A better randomiser later never changes a finished planet |

## Who uses it

| Person | Wants | Uses mostly |
| --- | --- | --- |
| Level designer (the main user) | A planet that suits a place in the game, soon | Starting points, chart, presets, brushes |
| Environment artist | The exact look of each biome | Ground layers, materials, ground view |
| System designer in Orrery | Ten planets that differ | Presets, *Randomise*, *Take climate from the orbit* |
| Programmer | Which biome is here? | The ground query, from Rust and Blueprints |

### Workflows

| # | Task | Steps | Target |
| --- | --- | --- | --- |
| 1 | Usable planet from a preset | New planet, pick a picture, save | 30 s |
| 2 | Good planet from a preset | Pick a picture; set sea and warmth; add, move or drop two biomes; look at the ground; save | 5 min |
| 3 | A planet to a brief ("cold, with one green valley to land in") | As 2, then paint the valley and check it from the ground | 10 min |
| 4 | Variations of one planet | Lock what must stay, press *Randomise* until one fits | 1 min each |
| 5 | A biome of one's own, for reuse | Duplicate a biome, change its layers, *Save as preset* | 5 min |
| 6 | Change a planet that a level uses | Open from Orrery or the level, change, look in the level, save | 1 min |

A planet counts as **good** when:

- at least three biomes each cover 3% of its land;
- the problem list has no errors or warnings;
- it looks right from orbit, from 10 km and from eye height;
- someone who has only read the brief recognises it.

The 5 minutes are measured with three level designers who have not used the tool before, after a two-minute
introduction. Two of the three must make it.

### Principles, taken from Orrery

1. One drag, one click or one typed number for every common action.
2. The tool warns and never blocks saving.
3. Nothing moves by surprise. A change that moves ground under existing bases says so first.
4. Every edit is one step to undo, including *Randomise* and a whole brush stroke.
5. Simple choices first, exact numbers under *Advanced*.

## Screen

```
+--------------------------------------------------------------------------------------------+
| Save  Undo Redo | Look  Paint | Orbit  Flight  Ground | View: Natural v | Sun | Randomise   |
+----------------+----------------------------------------------------------+----------------+
| Biomes         |                                                          | Inspector      |
|  search, +     |                     Globe                                |  name, share   |
|  by climate    |           (the engine's renderer)                        |  climate       |
|  special       |                                                          |  ground shape  |
+----------------+----------------------------+-----------------------------+  ground layers |
| Presets        | Climate chart              | Flat map                    |  plants        |
|  biomes        |                            |                             |  Advanced      |
|                +----------------------------+-----------------------------+                |
|                | Problems                                                 |                |
+----------------+----------------------------------------------------------+----------------+
```

The panels sit in the engine's dock, as Orrery's do: they can be moved, closed and reset. Selecting a biome in any place
selects it in all of them. In the view *Biomes* the globe and the map then dim everything else.

**Built so far:** every panel above, with *Problems* as a tab beside the flat map, and above them *Save*, *Undo*, *Redo*,
*Orbit*, *Ground*, the view, the sun with its time of day, and *Reset panels*. The arrangement of the panels is not saved.

### Start

A new file opens on pictures of starting points: *Temperate*, *Desert*, *Ice*, *Ocean*, *Volcanic*, *Barren moon*,
*Surprise me* and *Empty*. Each click is one step to undo. *Keep this one* goes on to the full layout.

*Surprise me* is one of the other planets with another seed. The page opens for every file without a biome, so also after
undoing the choice. The file keeps its id, and its name if it has one.

### Globe

| Do this | It does |
| --- | --- |
| Drag | Turns the planet |
| Wheel | Flies from orbit to the ground, toward the pointer |
| Click | Selects the biome there and shows why it grows there |
| Right-drag | Looks around: to the side, and up to the horizon |
| Double-click, or *Ground* | Lands there, at eye height |
| *Orbit* | Flies back until the whole planet is in sight |
| Drop a biome preset | Adds the biome, with its dot at the climate of that place, so it grows wherever it is like this |
| Alt-drop | Adds it only here, as one brush dab |
| *Go there* on a biome | Flies to a good example of it |

**The probe.** Clicking a place answers the question designers ask most: *why is this here?*

> **Grassland**, because of the climate. 14 °C, moisture 52%, 340 m above the sea, 41° north. Next nearest: Savanna.

For a painted place it says *because it was painted*, with a button that selects the stroke (that button is not built).
A ring marks the place on the globe and on the map.

**Views.** *Natural*, *Biomes* (flat colours), *Temperature*, *Moisture*, *Height* and *Painted*. A legend shows what the
colours mean. The sun has its own slider for the time of day at the place below the camera, and is not saved. It shines only
in the view *Natural*. The other views have even light and no air, so that their colours can be read on every side.

### Climate chart

Temperature runs left to right, moisture bottom to top. Every point belongs to the nearest biome, so the chart is always
full.

- Drag a dot to move a biome. Drag its ring to let it reach further.
- Double-click an empty place to add a biome. Delete removes one, and its neighbours close the gap.
- **The haze of small points shows the climates this planet really has.** A biome where there are none never appears.
  This is the most common mistake with such charts, so it is shown before it is made.
- Moving the pointer over the globe or the flat map moves a cross on the chart. Pointing at the chart says which biome
  grows in that climate, and marks nothing on the globe: one climate can be in many places.

The chart goes from -50 to 50 °C. For a hotter or colder planet it is wider, so that its climates near the sea and all
its dots are on it. High mountains can be colder than that, and their haze is at the chart's side. The chart keeps its scale
while a dot is dragged.

Special biomes are not on the chart. They are in their own list, in order, with the topmost winning.

### Flat map

The whole planet at once, for judging shares and for painting across the far side. A click asks about a place, as on the
globe, and a double-click flies the globe there. Presets can be dropped on it as on the globe, and brushes will work there
too. It is drawn by the CPU from the
same rules, so it also works while the globe is still starting. Another view only paints it again.

### Painting

| Brush | Effect | Good for |
| --- | --- | --- |
| Biome | This biome grows here, whatever the climate | One valley, one oasis |
| Warmer / Colder | Shifts temperature | A warm bay with a natural-looking border |
| Wetter / Drier | Shifts moisture | A green river plain |
| Erase | Takes painting away | |

The climate brushes come first in the toolbar, because the chart still decides, so their edges look natural. Brush size
goes from 50 m to a third of the planet; `[` and `]` change it. Each stroke is listed under *Painted*, where it can be
hidden, reordered or deleted.

### Randomise

*Randomise* (R) opens a small card: *how different* (a little, a lot, everything), the seed, and *Again*. With the card open, R
makes the next try and Esc closes the card.

- A lock sits beside every section and value: land, sea, climate, each biome, each number. The ground layers of a biome have one
  lock together.
- A locked biome keeps its dot and its look. Painting is kept unless the box *Also remove what is painted* is on.
- The result depends only on the planet, the seed, the settings and what is locked. For *everything*, what is not locked does not
  count, as in Orrery's *Generate*.

| How different | Land | Climate and numbers | Biomes |
| --- | --- | --- | --- |
| A little | Stays where it is | A little other | The same |
| A lot | Another seed, so other continents | Other | The same, in other shades |
| Everything | Another look, sea and seed | New | Others, chosen for the climate that comes out |

Name, size and the materials of the ground layers stay in the first two. *Everything* keeps the name and the size. A biome that
something is locked of, or that is painted somewhere, keeps its id and slot and gets a new look.

*Again* takes the next seed, and varies the planet that was there before the first try, not the last try. Otherwise a planet
would drift away step by step. A change by hand, a lock among them, makes what is shown the new start.

Every value has random numbers of its own, by its name. So a lock leaves the other values as that seed had them. Each try is
judged by the checks of the problem list, and one with new problems is made again, up to five times, before it is shown.

### Inspector

It shows the selected biome, or the planet when nothing is selected.

| Planet | Biome |
| --- | --- |
| Look of the land (one continent, several, islands), sea level, relief | Name, colour on the map, share of the land |
| Warm or cold, wet or dry, bands | Temperature, moisture, reach |
| Air and gravity | Ground shape: kind, height, size |
| Seed, size to design at | Ground layers, plants (not built), mountains kept |

A number is typed, or changed by dragging its name to the left or right, ten times finer with Shift. *Advanced* holds what is
seldom needed. A biome changes between *By climate* and *By its own rules* here.

As in Orrery it is one table (`fields/`). A new value is one new row with its text in `en.yml`. The assistant tools read
the same table.

### Keys

| Key | Does | |
| --- | --- | --- |
| V | Next view | Built |
| G | Lands at the place that was clicked, or below the camera | Built |
| Home | Whole planet | Built |
| Space | Sun on or off | Built |
| Esc | Closes *Randomise*, or selects no biome | Built |
| Ctrl+S | Save | Built |
| Undo and redo | The editor's own commands and keys | Built |
| Delete, Ctrl+D | Removes the selected biome, duplicates it | Built |
| R | Opens *Randomise*, and then makes the next try | Built |
| B | Paint | Later, with what it does |

All can be changed in the editor's keyboard shortcuts. The single keys do nothing while text is typed.

## Biome model

### Two questions, kept apart

- **Biome: what grows here?** Decided by climate, altitude, latitude and paint.
- **Ground layer: what does this spot look like?** Decided inside a biome by slope, height and noise. For example,
  grass turns to rock above 35°.

Slope never chooses a biome. It changes with the detail level of a tile, so borders would crawl as the camera comes
closer.

### Order of calculation

Biomes change the ground, and the ground changes the climate. To avoid a circle, the steps run once, in this order:

| Step | Gives | From |
| --- | --- | --- |
| 1. Broad shape | Continents and mountains | Direction, seed |
| 2. Climate altitude | Height above the sea | Step 1, always with the same octaves at every tile level |
| 3. Climate | Temperature and moisture | Latitude, climate altitude, noise, climate strokes |
| 4. Biomes | A weight for each biome | Step 3, special rules, biome strokes |
| 5. Ground shape | Final height | Step 1 and each biome's own shape, by weight |
| 6. Layers | Colour or material | Step 4, final height, slope |

Steps 1 to 5 run on the CPU in 64 bits, in `terrain_world`. Step 6 is only visual and runs on the GPU.

Altitude rules use the climate altitude, not the final height. The probe shows both when they differ by more than 50 m.

### Climate

- **Temperature** goes from an equator value to a pole value along a curve over the sine of the latitude. It falls with
  altitude (6.5 °C per km unless changed), and noise bends the bands.
- **Moisture** follows a curve over latitude, is raised near the sea and varied by noise. "Near the sea" is read from the
  continent shape, not measured, because a real distance is not a local calculation.
- Rain shadows and rivers need a map of the whole planet. The voxel plugin bakes one (`planet_maps.rs`). That is a later
  generator version, together with erosion.

### Biomes on the chart

One step on the chart is 10 °C or 10 points of moisture. This scale is fixed, so zooming the chart changes nothing.

```
score  = (distance from the dot, in steps)^2 - reach^2
weight = max(0, 1 - (score - lowest score) / blend)^2        then made to add up to 1
```

The lowest score wins, and biomes within `blend` (at least 0.1) of it mix. Weights change smoothly, so the ground has no
cliff at a border. Noise added to the climate makes borders ragged.

### Special biomes

These lie over the chart's result, in list order. Each multiplies up to three conditions, with soft edges:

- altitude above the sea, such as *beach* (-5 to 8 m) or *sea floor* (below 0 m);
- latitude, such as *ice cap*;
- patches, a noise with a size and an amount, such as *volcanic field*.

A special biome with no conditions appears only where it is painted.

### Ground shape

Each biome adds one of a few shapes: *flat, rolling, dunes, mesas, craters, cracked*, each with a height and a size in
metres. *Mountains kept* (0 to 1) lets a plain flatten the planet's mountains. A coarse tile leaves out octaves finer than
its own spacing, as in the terrain design.

### Size

Continents scale with the radius, while mountains, dunes and ground detail are in metres. A planet shown at another
radius therefore keeps its geography and its human scale. Brush strokes belong to the geography, so they scale too. The
file keeps the radius it was designed at, and a check warns when it is used at less than half or more than twice that.

### Limits

| What | Most | Because |
| --- | --- | --- |
| Biomes per planet, special ones included | 32 | The foliage plugin's `ground_mask` has 32 bits |
| Ground layers per biome | 4 | Cost of the ground shader |
| Strokes per planet | 4,000 | Loading and file size |
| Strokes over one place | 64 | Cost of a tile. A check offers to remove strokes that are fully covered |

## The file

`.planet` is JSON in `assets/planets/`. Only what the designer decided is saved.

```json
{
  "format": 1,
  "generator": 1,
  "id": "p7k2m9qx",
  "name": "Veyra",
  "seed": 48213,
  "design_radius_m": 1200000.0,
  "land": { "style": "continents", "sea_level_m": 0.0, "relief_m": 7200.0 },
  "climate": {
    "equator_c": 31.0, "pole_c": -28.0, "lapse_c_per_km": 6.5,
    "moisture": [[0.0, 80.0], [0.45, 25.0], [0.8, 60.0], [1.0, 30.0]],
    "sea_influence": 0.4, "roughness": 0.35
  },
  "blend": 0.6,
  "biomes": {
    "b1f0": {
      "slot": 0, "name": "Grassland", "map_color": "#7f9c4a",
      "place": { "temperature_c": 14.0, "moisture": 52.0, "reach": 0.4 },
      "ground": { "shape": "rolling", "height_m": 60.0, "size_m": 900.0, "mountains": 0.6 },
      "layers": [
        { "name": "Grass", "color": "#6d8a3e", "material_asset": "" },
        { "name": "Rock", "color": "#77706a", "material_asset": "", "slope_deg": [35.0, 90.0] }
      ],
      "locked": []
    },
    "b2c4": {
      "slot": 1, "name": "Beach", "map_color": "#d9c58f",
      "special": { "order": 10, "altitude_m": [-5.0, 8.0], "soft_m": 3.0 },
      "layers": [{ "name": "Sand", "color": "#d6c08a", "material_asset": "" }]
    }
  },
  "strokes": [
    { "id": "s01", "kind": "moisture", "amount": 30.0, "radius_m": 40000.0, "soft": 0.5,
      "path": [[536870912, 805306368, 452901234], [536901120, 805211008, 453020010]] }
  ],
  "air": "Earthlike",
  "gravity_m_s2": 9.1
}
```

- **Biomes are kept by id.** Two people's changes usually merge. `slot` (0 to 31) is what the game and foliage see. It
  never changes while the biome exists.
- **`locked`** names locked values, as `locked_values` does in Orrery. The planet has such a list, and each biome. The names are
  the keys of the field table, and `biome` for a whole biome and `layers` for its ground layers. Locks change no ground.
- **Unknown fields are kept** when a newer file is opened and saved.
- **Asset fields end in `_asset`**, so the packager finds them. The `.planet` cook handler also names the materials itself.

### Two version numbers

| Number | Goes up when | An old file |
| --- | --- | --- |
| `format` | A field changes its meaning | Is brought forward on reading. The ground stays the same |
| `generator` | The same values would give other ground | Keeps its number and its ground. A button, *Use the newest ground*, shows before and after first |

`generator` covers height, climate **and** biome weights, because each changes the ground. A released version never
changes and is never removed.

### How it stays the same everywhere

- Only integer hashing, basic arithmetic and square roots are used in steps 1 to 5, and `libm` where nothing else will do.
  Latitude enters as its sine, which is just one coordinate of the direction.
- Curves are straight lines between points. Colours never enter steps 1 to 5.
- Each noise takes its own seed from the planet's seed and a **stable name**: a fixed word for land and climate, the
  biome's id for its shape. Adding, renaming or sorting biomes never changes another one.
- Stroke points are whole numbers (a direction times 2^30), so reading them loses nothing. That is about 6 mm on Earth.
  Distances to strokes are straight-line distances in space, without trigonometry.
- Strokes apply in file order.
- Stored digit tests cover height, temperature, moisture and biome weights for each generator version.

### Why strokes and not a painted picture

| | Strokes | Picture on six cube faces |
| --- | --- | --- |
| Sharpness | Any | 1,024 texels a side is 10 km a texel on Earth |
| File | About 1 KB each | Megabytes; two people's changes do not merge |
| Undo | Remove one | Keep the old texels |
| Cost | Grows with strokes over one place | Constant |

Each tile first drops the strokes that do not touch it. If the limit of 64 is too low in practice, old strokes can be
turned into a sparse picture later, as a new kind of stroke.

### Presets

- **Planets:** the starting points are ordinary `.planet` files in `design/starts/`, as in Orrery's `starts/`. Only
  *Temperate* is in `world/starts/`, because the tests of the ground use it too. *Empty* is made by code.
- **Biomes:** built-in ones are data in `presets/built_in.json`. A project's own are `.biome` files in
  `assets/biome_presets/`, made with *Save as preset*, which never writes over another one.
- **A `.biome` file opens** from the content browser in the same kind of tab, on a planet made for it. One with a climate covers
  all of that planet. A special one grows where its rules hold, on bare ground. The tab only has the globe and the inspector,
  has no locks and no *Randomise*, and saves the biome alone. New ones are made with *Biome Preset* under *World*.
- A click adds a preset with its own climate or rules. Dropped on the globe, the flat map or the chart, it gets the climate of
  that place. A special one that is dropped where its rules already hold, such as *Sea floor* on the sea, keeps them.
- A preset is **copied** into the planet. Changing the preset later does not change finished planets (question 2 below).

## How it plugs in

### Crates

| Crate | Folder in `terrain/` | Holds | Like |
| --- | --- | --- | --- |
| `terrain_world` (exists) | `world/` | `Recipe`, reading and writing the file, steps 1 to 5 | `orrery_core` |
| `terrain_component` (exists) | `component/` | The recipe library with unsaved versions, the ground query, `PlacedPlanet` for the globe | `orrery_component` |
| `terrain_design` (exists) | `design/` | The camera, views, flat map, shares, probe, small pictures and starting points. Edits, the climate chart, fields, checks, presets, locks and randomise. Later brushes. No engine, no UI | `orrery_design` |
| `terrain_editor` (exists) | `editor/` | The tab, the open file with its undo steps, the file type, thumbnails | `orrery_editor` |
| `terrain_plugin` (exists) | `.` | Registers them, the last two behind its `editor` feature | `orrery_plugin` |

| Registration | For | |
| --- | --- | --- |
| `PluginEditorProvider` | The `.planet` file type and its tab. The file type also puts *Planet* under *World* where new files are made, and has the cook handler, so no `CreateEntry` is needed | Built |
| `ThumbnailRendererRegistration` | Pictures of planets and presets, 256 × 256, drawn by the CPU | Built |
| `AssetChangeKind`, `AssetChangedRegistration` | A saved file reaches every open level that shows it | Built |
| `SceneSubsystemRegistration` | `PlanetVersions` tells a level about each new version, saved or not, so that all its views draw again | Built |
| `PluginEditorProvider` | The `.biome` file type, which opens in the same editor | Built |
| Assistant tools | `planet_list_biomes`, `planet_edit_biome`, `planet_probe` and so on, from the field table | Not built |

The globe uses the light and the atmosphere of other plugins by class name, so `pulsar.lights.classes` and
`pulsar.sky.classes` are optional requirements.

Orrery already has code for a recovery copy, noticing changes from outside, a saved dock layout and an inspector made
from a table. It is private to `orrery_editor`, and the repository's rules forbid copying it. It should move to a shared
editor crate that both use (question 5).

### What the terrain design has to change

Items 1 to 5, 7 and 9 are built. Of item 6, Rust code can ask one place at a time through `PlanetTerrainComponent::ground`; the
batch contract is not there. Item 8 is a decision. Of item 10 the `.planet` file type is built. Its cook handler copies the
file as it is and names the materials it needs. The type is registered by code, so `provides` still lists only the class.

| # | Terrain design today | Change |
| --- | --- | --- |
| 1 | The recipe is properties of `PlanetTerrainComponent` | The component keeps `enabled`, `radius_m` and an optional `seed`, and gains `planet_asset`. The rest moves to the file. Without a file it uses a built-in recipe |
| 2 | `look` lists materials by height, slope and latitude | Removed. The recipe has biomes with layers. The first one has a single biome |
| 3 | The height function takes seed, radius, relief and version | It takes a `Recipe` and runs steps 1 to 5. `generator` covers climate and biomes too |
| 4 | A tile's name is its planet's radius and place (`Key` in `feature/src/cache.rs`) | It also has a fingerprint of everything that changes the ground. Colours are not part of it |
| 5 | A vertex has 16 bytes as built, about 17 in the design | Plus 8 bytes: four biome slots and four weights. A tile grows from about 72 to 108 KB, and 1,024 tiles from about 73 to 110 MB |
| 6 | The height query gives heights | It can also give temperature, moisture and biome weights, in the same batch |
| 7 | A tile stays until its children are ready | Also: the old ground stays until the new recipe's visible tiles are ready, then all change in one frame |
| 8 | "Hand sculpting and terrain editing tools" are out | Placing and painting biomes come in. Sculpting heights stays out |
| 9 | The drawer has no views | Views for biomes, temperature, moisture, height and paint, and dimming all but one biome. The drawer still knows none of them; see *Drawing views* below |
| 10 | `provides` lists classes and an api | Also the `.planet` and `.biome` file types and their cook handler |

If the second phase ships its generator without steps 3 to 5, biomes become generator 2, and every planet made until then
has to be moved by hand.

**Drawing biomes.** Slots cannot be interpolated between vertices. The fragment shader therefore takes its place in the
tile's grid, reads the four corners around it from the vertex buffer that the shader already reads, and mixes the results.
This needs no optional GPU feature. A vertex keeps its four strongest biomes for drawing; the height uses all of them.

**Drawing views.** The renderer, its tile cache and its shader did not change for them. A tile names slots, and the recipe has
a colour for each slot. A view uses both:

- `Ground::showing(Shows)` gives the same ground with tiles that name something else than biomes. For temperature, moisture
  and height the 32 slots are steps of a scale, and a vertex names the two steps its value lies between. For paint each slot
  is a kind of brush.
- `look::display` gives a recipe that has nothing but a colour for each of the 32 slots.

What the tiles name is part of the ground's fingerprint, so each view has tiles of its own and the cache keeps them apart.
*Natural* and *Biomes* share theirs. Going between those two, or dimming all but one biome, builds no tile. The scale of
temperature is fixed at -50 to 50 °C, so two planets can be compared. The coast is always in the middle of the scale of
heights.

### Orrery

- **Built:** a body names its planet in `look: { "planet_asset": "...", "planet_seed": optional }`, beside the model and
  material it can wear, in place of the terrain settings that the terrain design planned. The radius stays the body's.
- **Built:** the inspector shows a picture of the planet with *Edit planet* and *New planet*, below the list to choose one from.
  *New planet* starts from the body's look: a desert body gets the desert starting point. It gets land of its own, the size of
  the body and a new file in `assets/planets`.
- **Built:** *Climate from the orbit* works out a mean temperature from the light of the stars, the distance, how much light
  the body reflects and how dense its air is, and moves the planet's equator and poles by the same amount. That is one step in
  the planet's own tab, not saved. It happens only on that button, so moving an orbit never changes finished ground.
- **Built:** one file can serve several bodies with different seeds. A check warns when such a planet has painting, because the
  paint stays while the land under it changes.
- **Built:** Orrery lists the bases that stand more than 1 m off the ground, with a fix that puts them on it. It compares with the
  planet as its tab shows it, so changes that are not saved count. It looks when a system is opened or changed, and when you
  come back to its tab.
- **How they are connected:** neither plugin links the other. Gaea offers tools to the editor (`editor/src/tools.rs`), as it
  would to an assistant, and Orrery finds them by name while the editor runs:

  | Tool | What it does |
  | --- | --- |
  | `planet_describe` | Name, seed, main colour, share of sea, warmth, air, whether it is painted, and the height of the ground at given places |
  | `planet_create` | A new file from a starting point. Never writes over another |
  | `planet_set_climate` | Another mean temperature, as one step in the planet's tab |

  Without Gaea there are no such tools: Orrery leaves the buttons out, asks nothing, and the body stays a ball. Their names,
  arguments and answers may be added to, never changed. They are for editors only: they use JSON and are looked up by name,
  so nothing calls them during a frame.

### Levels, games and other plugins

- **Built:** an unsaved planet shows in open levels at once (`library::show_unsaved`), as Orrery's does for systems. It is only
  in memory. It ends when the planet is saved, when its changes are undone and when the tab closes. A packaged game has what
  was saved.
- **Game code** asks for the biome at a place, from Rust and as a Blueprint node.
- **Foliage** already chooses plants by a ground id. The biome's slot is that id. Two planets in one level can use the
  same slot for different biomes, so plant lists have to belong to a planet. That is work for the foliage plugin.
- **Materials** come from the scene's material table. Without that plugin the colours are used.
- **Sky** takes `air` by the names it knows: `None`, `Thin`, `Earthlike`, `Dense`, `Custom`.

### Checks

Each has a fixed key, a sentence, and a fix where one is possible.

| Check | Level | Fix |
| --- | --- | --- |
| A biome never appears, or covers under 0.5% | Info | Move its dot to the nearest climate the planet has |
| A material file is missing | Error | Use the colour |
| Two biomes have the same slot, as after git merged two new ones | Error | Give one a free slot |
| Made with a generator this engine does not have | Error | |
| A biome's ground is so high that its border is a wall | Warning | Lower it, or widen the blend |
| Relief is more than 5% of the radius | Warning | Lower the relief |
| Too many strokes over one place | Warning | Remove covered strokes |
| Used at a very different radius, or painted and used with another seed | Warning | |

They run in a task once the flat map is ready, and never while something is dragged. The title of the panel says how many there
are. None of the starting planets has any. The last check is built, but the tab does not run it yet: nothing tells the tab
where levels and Orrery use a planet.

Shares are counted on the flat map, always at 512 × 256 cells and by the true area of each cell, so everyone gets the same
numbers and they agree with the picture. Each cell counts for its strongest biome. A test compares them with 221,184 places
spread over the cube faces: no share is off by more than 0.2% of the planet.

## Preview

The globe is a render runtime of the engine (`render_runtimes`, mode `WhenVisible`) over a small private scene with one
planet, one sun and a sky. The vehicles plugin's 3D view already works this way. The editor has no renderer and no shader of
its own. The planet is a `PlacedPlanet`: the drawer takes it exactly as given, without a file or a component. The ring of the
probe is an ordinary part of the window on top of the picture. The brush ring will be drawn with the engine's editor lines.

**The camera stands still and the planet moves.** The renderer's camera is always at the middle of the scene and looks the
same way. The editor puts and turns the planet in front of it, and the sky and the sun with it. So the numbers near the eye
stay small at any size of planet, and the horizon stays level. The rules are in `design/src/camera.rs`, without a window:

- A camera is the place below the eye, what is up in the picture, a lean, and the height above the ground.
- From far away it looks straight down, as on a map. Below 30 km, or 30% of the radius on a small planet, it looks up by
  itself, until at eye height (1.7 m) it sees the land as somebody who stands there.
- Dragging holds the place under the pointer. The wheel goes a fifth closer with each step and also holds that place.
- The eye always stays above the ground, also beside a steep slope. The height comes from the ground's rules and not from
  tiles, so it is right before any tile is built.
- *Ground*, *Orbit* and *Go there* fly in a curve that takes 0.6 to 1.8 s. With the editor's setting for less motion they
  jump.

**The air of small planets is lower.** The sky plugin's air is 100 km high on every planet, 200 km for *Dense*. A planet of less
than about 46 km in radius was therefore seen from inside its own air. On the globe the air now reaches at most half the
planet's radius. Each of its layers holds as much air as before, so the planet looks like a larger one of the same kind. Large
planets, from 200 km in radius with *Earthlike* air, are not changed. This is only so on the globe: a level has the sky that is
set there.

Nothing in the scene moves by itself, so the renderer only draws when the editor has changed something.

### What a change costs

| Change | Work |
| --- | --- |
| Colour, material, layer | One small table on the GPU. No tile is built |
| View | All visible tiles, once for each view, as long as the cache keeps them. *Natural* and *Biomes* share theirs |
| Brush stroke | The tiles under the brush |
| Dot, climate, special rule, ground shape | All visible tiles, from step 3 |
| Land, sea, seed, radius | All visible tiles, from step 1 |

While something is dragged, the globe builds a coarser cut with less than half as many tiles, and the flat map has half its
size. On release both are built in full. The globe finishes the cut it has begun before it takes the newest planet: were it to
start again with every move, a long drag would show nothing until it ends. What lies between is left out.

### Budgets

The targets assume about 1 µs for each vertex, which is 4.5 ms a tile on one core.

**Measured:** 7 to 15 ms a tile on one core, slowest at the finest level, for the 11 biomes of `temperate.planet`. That was on
a computer busy with other work, so it is an upper bound and has to be measured again. If it holds, the targets below that
depend on building tiles need the coarser cut while dragging.

**Measured for phase 2,** without the engine, in optimised code on a Ryzen 7 5700X (8 cores, 16 threads). Other work kept all
of its cores busy, so these too are upper bounds:

| What | Best run | Middle run |
| --- | --- | --- |
| Flat map, 512 × 256, five of the starting planets | 90 to 210 ms | 240 to 350 ms |
| Painting that map in the colours of another view | 5 to 9 ms | 23 to 56 ms |
| Counting the shares on it | 2 ms | 2 ms |
| Small picture of a planet, 256 × 256 | 50 to 140 ms | 120 to 290 ms |
| Asking the probe about one place | 2 µs | 2 to 3 µs |
| Placing the planet for one frame | 2 µs | 2 µs from far away, 10 to 18 µs near the ground |
| Finding the place under the pointer | not recorded | 13 to 71 µs, and 0.6 ms at eye height, looking near the horizon |
| Moving the planet by a drag | not recorded | 24 to 133 µs |

The flat map has not met its target of 50 ms. It has to be measured again on a quiet computer.

| What | Target on 8 worker threads |
| --- | --- |
| Colour change | Next frame |
| Globe while dragging | New picture within 100 ms (about 35 ms of tile building) |
| Full detail after release, orbit | 0.5 s (300 tiles, about 170 ms of building) |
| Full detail after release, ground | 1 s |
| Brush under the pointer | 50 ms |
| Flat map, 512 × 256 | 50 ms |
| Tab open to first picture | 2 s, with the flat map after 0.3 s |
| Editor's drawing thread | At most 2 ms a frame. All ground is calculated in tasks |
| Tile memory of the preview | 512 tiles, about 55 MB, freed with the tab |
| Hidden or still tab | No GPU work |
| File of a typical planet | Under 100 KB |

Fewer cores or a slower GPU give a coarser cut while dragging, not a slower one. The pixel error adapts to the time the
last build took.

## Borrowed from other tools

This comes from public pages and documentation. None of these tools was tried for this spec.

| Tool | What it does | Taken | Left |
| --- | --- | --- | --- |
| [Star Citizen's planet tools](https://starcitizen.tools/Planet_Tech_v4) | Temperature and humidity maps choose biomes; artists paint | Painting climate, not only biomes | Painting as the main way to work |
| [Minecraft world generation](https://minecraft.wiki/w/World_generation) | Picks the closest biome in six climate values | The closest biome wins, so there are no gaps | Six dimensions, which nobody can see at once |
| Whittaker's [biome diagram](https://en.wikipedia.org/wiki/Biome) | Plots biomes by temperature and rainfall | The chart itself | Its fixed borders |
| [Gaia Sky](https://gaia.ari.uni-heidelberg.de/gaiasky/docs/master/Procedural-planets.html) | Height, humidity and temperature maps, presets, a dice button | Presets and dice in reach | Many noise sliders at the top level |
| [SpaceEngine](https://spaceengine.org/manual/making-addons/creating-a-planet/) | Tropic and ice cap latitudes, temperature falling with height; edits are exported by hand | The physical climate values | A separate update button and export step |
| [Unreal PCG Biome Core](https://dev.epicgames.com/documentation/en-us/unreal-engine/procedural-content-generation-pcg-biome-core-and-sample-plugins-overview-guide-in-unreal-engine) | Biomes from volumes, splines and textures, with priority and blending | Ordered special biomes over the base | Biomes as objects placed in a level |
| [World Creator](https://digitalproduction.com/2025/09/24/world-creator-2025-1-paints-biomes-and-scatters-rocks/) | Layers and objects limited by height and slope, painted biomes | Ground layers by slope and height | Baked maps as the result |
| [PlanetGen for Unreal](https://www.fab.com/listings/96c36654-f244-4c75-a527-cfaaab2d5ac4) | Temperature and humidity grid, *Randomize* | One-click variation | A fixed set of four biomes |
| Orrery | Pictures first, locks, checks with fixes, one inspector table | All of it | |

## Phases

Phases 1 and 2 need terrain's phase 2 (ground). Landing needs nothing more, because the editor's own camera stays above the
ground. Walking on it needs terrain's phase 3.

| Phase | Contents | Done when |
| --- | --- | --- |
| **1. Recipe** | Terrain changes 1 to 7, `.planet` reading and writing, steps 1 to 5, cooking | Digit tests pass on Windows and Linux. A level and a packaged game show the same three-biome planet. Cost per vertex is recorded |
| **2. See** | The tab: globe, flat map, biome list, views, probe, landing, starting points, save, undo. Unsaved planets in levels, which came forward from phase 4 | Every starting point opens and can be flown from orbit to 2 m. In 100 random places the probe names the biome that is drawn |
| **3. Make** | Chart, inspector, special biomes, presets, checks, problems | The 5-minute test passes. The dragging and release budgets are met |
| **4. Vary and connect** | Randomise with locks, Orrery's part | The same seed and locks give the same file twice. Workflow 6 takes under a minute. Old `.starsystem` files open |
| **5. Paint** | Brushes, stroke list, simplifying strokes | A 10-minute painted planet looks the same after reopening and in a packaged game. 1,000 strokes stay within the brush budget |
| **6. Depth** | Materials in layers, plants by biome, assistant tools | One planet with materials and plants keeps its frame time within the budget the terrain plugin sets by then |

Phase 3 is the first one worth giving to designers. Its 5-minute test needs three of them, and has not been done.

**Phase 1 so far.** A flight over `temperate.planet` at a radius of 1,200 km, from 3,000 km down to 2 m, straight down and
across, over a meadow and a mountain top, found no holes. Straight down from 200 m and 2 m, the drawn ground was within 4 mm
of the height that `Ground` gives. Each view was complete within 1 s, and the ground took at most 1.3 ms of GPU time at 320 × 320 pixels.
Saved colours showed without building a tile, and another seed replaced the ground without a hole. A packaged game has not
been tried.

**Phase 2 so far.** This is what the code does. The tests named here run without the engine's renderer.

Built:

- The tab for `.planet` files, with the page of eight starting points, the globe, the flat map, the biome list with shares, the
  six views with legends, the probe, landing, and *Go there* on a biome.
- Undo and redo through the editor's own Edit menu, where a dragged value is one step. Saving writes the file whole. A file
  that could not be read is never written over. If somebody else changed the file, the designer chooses *Keep mine* or *Load
  theirs*, and loading theirs can be undone.
- Unsaved planets in open levels, pictures of planets in the content browser, and a cook handler that names the materials.
- A test asks the probe about 100 random places on tiles of each of four levels, from the coarsest to the finest. Each time it
  names the biome that is strongest in the tile. This compares it with the tiles and not with the picture on the screen.

Not built:

| What | Waits for |
| --- | --- |
| Painting | Phase 5 |
| A saved arrangement of the panels, and a recovery copy of unsaved work | Question 5 |
| Walking on the ground | Terrain's phase 3 |
| The check of where a planet is used | Nothing |

The globe has room for 1,024 tiles, about 110 MB, as every view of a level has. That is twice the budget of the preview.

**Seen running** on 2026-12-26 in the editor, on a Ryzen 7 5700X while other builds kept the computer busy. Clicks and keys were
simulated. Tried: the start page, the six views, the probe, *Go there*, landing, turning, zooming, the sun, undo, redo, save and
opening again. A file saved without a change, and one opened again and saved, kept every byte. That try found four faults, now
fixed: the sun shone from the opposite side, the flat map was cut off, a temperature could read "-0 °C", and for about half a
second another view showed the old ground in the new view's colours.

| What | Measured | Target |
| --- | --- | --- |
| Tab open to the flat map | 0.1 s | 0.3 s |
| Tab open to the globe, complete | 2.2 s | 2 s |
| The same for the first planet after the editor starts, while shaders compile | 7 to 18 s | none |
| Another view until the globe changes, from orbit and on the ground | 0.1 to 0.2 s | next frame |
| Terrain's GPU time | 0.35 ms from orbit, 2.1 ms on the ground | none |

Not measured: another starting point until it is complete, the editor's drawing thread while a planet is dragged, and the flat
map alone on a quiet computer. More numbers are under [Budgets](#budgets).

**Phase 3 so far.** The climate chart, the inspector, the biome list with search and +, 24 built-in presets, a project's own
presets, ten checks, seven of them with a fix, and the problem list. Everything that changes a planet is one step to undo,
however long a drag is.

It was tried in the editor on 2026-12-26 on the same busy computer, with simulated clicks. After each step the saved file was
read. Dragging a dot, a number's name and a preset, picking a colour, putting special biomes in another order,
adding with a double-click, Alt-drop, typing past a limit, duplicating,
removing, a fix, search and *Save as preset* did what this page says. Undoing brought back exactly the file from before. Four
faults were found and fixed: a hot planet had half its climates beyond the chart's side, a quick drag of a number could be lost,
a biome that was just added could be out of sight in the list, and the haze hid the colours below it.

| What | Measured | Target |
| --- | --- | --- |
| Globe while a dot is dragged, from orbit | A new picture every 0.13 to 0.15 s, but see below | 0.1 s |
| Flat map and shares while a dot is dragged | New every 0.1 to 0.2 s | none |
| Full detail after release, from orbit | 0.3 to 0.5 s | 0.5 s |
| Full detail after release, on the ground | On sand nothing changed any more. On ice, before the last fix, 1% of the picture changed for 2.2 s | 1 s |
| Flat map in full after release | 0.1 s | none |
| The chart's colours, and its haze, in a task | 2 to 3 ms each | none |

The window of the test was in the background, where the engine draws at most 8 pictures a second. So the first number is that
limit, and the target for dragging still has to be measured in a window in front.

A review of the code then found eight faults, which are fixed. The worst: two biomes with the same slot, as git makes them when
two people each add one, could not be told apart, and removing one removed the other. The others: a temperature or a radius
beyond all sense in a file could stop the editor, a drag that ended still had the planet of a moment before built in full, the
flat map stood still during a drag, a typed number was lost when its name was then dragged, and text that was half typed was
written over a file that had changed. Each was tried again in the editor or has a test.

A preset saved from one planet was added to another. Not tried by hand: a planet with many strokes.

**Phase 4 so far.** Randomise with locks is built. [Orrery's part](#orrery) is too: Orrery asks Gaea by name, so
both work without the other.
Workflow 6, from a click in Orrery to the saved planet, took 12 s with simulated clicks.

It was tried in the editor on 2026-12-26 with simulated clicks, and the saved file was read after each step. The three amounts,
a locked section, a locked biome, undo, redo and another try after undoing did what this page says. One try took 33 to 268 ms on
a quiet computer. The file was there 2 s after the key, with saving and reading it. Of 40 seeds for a whole new planet, none
gave one with an error or a warning.

A review of the code found ten faults, which are fixed. The worst: two locks that lean on each other did not always hold, such
as the height of hills when the new look of the biome was flat. A test now tries every two locks of four biomes.

### Risks

| Risk | Response |
| --- | --- |
| Climate and biomes make tiles too slow to build | Measured in phase 1. Climate changes slowly, so it can be calculated on a coarser grid and interpolated, if the grid is fixed for each generator |
| Planets look alike, since noise is noise | Ground shapes for each biome, then erosion as a later generator |
| The chart is too abstract for some | Starting points, dropping on the globe and simple choices never need it. The 5-minute test shows whether that is enough |
| Bases move when a planet is changed | The list in Orrery, also before saving, with a fix |
| Two editors with half-shared code drift apart | Move the shared parts first (question 5) |

### Not included

Sculpting, caves, rivers and erosion, clouds and weather, gas giants, animals, cities, and seasons.

## Questions for you

1. **Owner.** Should the editor and its file be part of the terrain plugin, with Orrery linking to them, or part of
   Orrery? *Answered 2026-12-26: the terrain plugin, Gaea.*
2. **Shared biomes.** Should planets copy a biome, or share one so that a change reaches all of them? *Recommended: copy,
   with an "update from preset" button.*
3. **Land brush.** A brush for land and sea ("I want a continent here") would be very useful, but it changes heights, which
   the terrain design leaves out. Should phase 5 include it? *Recommended: yes, at continent size only.*
4. **Terrain's second phase.** May changes 1 to 4 go to the session that builds terrain now? *Answered 2026-12-26: yes.*
5. **Shared editor code.** May Orrery's file, layout and inspector code move to a shared crate in the engine first?
   *Recommended: yes. Otherwise it has to be written twice.*
6. **Slowest machine.** Which computer must the budgets hold on? They assume 8 worker threads.
7. **Name.** *Planet Editor* and `.planet`, or something in Orrery's style?
