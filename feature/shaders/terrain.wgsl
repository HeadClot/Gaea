//!use helio_prelude
//!use frame_surface
//!use gbuffer_output
//!use frame_motion

// Planet tiles. A vertex is its tile's offset from the tile's centre, turned
// with the planet and moved to where the centre is in the frame, which the
// CPU worked out in 64 bits.

struct Vertex {
    x: f32,
    y: f32,
    z: f32,
    normal: u32,
}

struct Tile {
    // The tile's centre in the frame, now and last frame.
    centre: vec3<f32>,
    slot: u32,
    turn: vec4<f32>,
    prev_centre: vec3<f32>,
    moving: u32,
    prev_turn: vec4<f32>,
    level: u32,
}

struct Frame {
    screen: vec2<f32>,
    vertices: u32,
}

@group(0) @binding(0) var<storage, read> cameras: array<Camera, 2>;
@group(0) @binding(1) var<uniform> frame: Frame;
@group(0) @binding(2) var<storage, read> vertices: array<Vertex>;
@group(0) @binding(3) var<storage, read> tiles: array<Tile>;

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) prev_clip: vec4<f32>,
    @location(3) @interpolate(flat) moving: u32,
    @location(4) @interpolate(flat) level: u32,
}

fn turned(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

@vertex
fn terrain_vertex(@builtin(vertex_index) index: u32, @builtin(instance_index) instance: u32) -> Out {
    let tile = tiles[instance];
    let vertex = vertices[tile.slot * frame.vertices + index];
    let offset = vec3<f32>(vertex.x, vertex.y, vertex.z);
    let world = tile.centre + turned(tile.turn, offset);
    let before = tile.prev_centre + turned(tile.prev_turn, offset);
    let normal = turned(tile.turn, unpack4x8snorm(vertex.normal).xyz);
    let clip = cameras[0].proj * (cameras[0].view * vec4<f32>(world, 1.0));
    let prev_clip = cameras[0].prev_view_proj * vec4<f32>(before, 1.0);
    return Out(clip, world, normal, prev_clip, tile.moving, tile.level);
}

@fragment
fn terrain_fragment(in: Out) -> GBufferOutput {
    // Plain ground, one shade for odd levels and one for even: enough to see
    // the tiles until there are looks.
    let shade = select(0.18, 0.2, (in.level & 1u) == 0u);
    let albedo = vec3<f32>(shade, shade * 0.95, shade * 0.85);
    let surface = surface_data(albedo, normalize(in.normal), 0.9, 0.0, vec3<f32>(0.0));
    let motion = gbuffer_motion(cameras[0].proj, cameras[0].view, in.clip.xy, in.clip.z, in.world, in.prev_clip, frame.screen, in.moving);
    return gbuffer_output(surface, GBUFFER_TAG_PLAIN, motion);
}
