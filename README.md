# Planet Terrain (`pulsar.terrain`)

Planets drawn as a cube sphere of heightfield tiles, one quadtree per face, from orbit to the ground. The design is
Orrery's `docs/terrain-design.md`.

This is its first phase: a bare planet. `PlanetTerrainComponent` has a radius; the object's place and turn are the
planet's. There are no hills, collision, shadows from tiles or looks yet.

| Crate | Owns |
| --- | --- |
| `terrain_plugin` (`.`) | The registrations |
| `terrain_api` (`api/`) | The planet the renderer is handed |
| `terrain_world` (`world/`) | Faces, tiles, meshes and selection; no engine or renderer |
| `terrain_component` (`component/`) | The component and what it publishes |
| `helio-pass-terrain` (`feature/`) | Tiles on the GPU and the G-buffer drawer |

## License

[Mozilla Public License 2.0](LICENSE).
