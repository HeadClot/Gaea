//! The G-buffer drawer.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use bytemuck::{Pod, Zeroable};
use glam::{DQuat, DVec3, DVec4};
use helio_core::graph::ports::{Contract, Io, Opt, Port, PortDecl, Ports, Texture, Value};
use helio_core::{
    PassContext, PassIo, PortReads, PrepareContext, RenderPass, Result as HelioResult,
};
use helio_feature_api::{Feature, FeatureRegistrar, pass_node};
use helio_frame_api::gbuffer::{self, GBufferTargets};
use helio_frame_api::{FrameNode, Phase};
use terrain_api::{PLANETS, Planet};
use terrain_world::{Selection, TileId, Tiles, VERTICES, View, indices, select};

use crate::cache::{Cache, Key, SLOT_BYTES, SLOTS};

/// A drawn tile as the GPU reads it.
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct GpuTile {
    centre: [f32; 3],
    slot: u32,
    turn: [f32; 4],
    prev_centre: [f32; 3],
    moving: u32,
    prev_turn: [f32; 4],
    level: u32,
    pad: [u32; 3],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct GpuFrame {
    screen: [f32; 2],
    vertices: u32,
    pad: u32,
}

/// What the pass did last frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct TerrainStats {
    /// Tiles drawn.
    pub drawn: u32,
    /// Tiles on the GPU.
    pub held: u32,
    /// Tiles being built.
    pub building: u32,
    /// Tiles built since the pass was made.
    pub builds: u64,
}

/// The handle to the pass's stats.
pub type SharedStats = Arc<Mutex<TerrainStats>>;

/// The pass's stats, for a host or a test (`Renderer::offered`).
pub const TERRAIN_STATS: Contract<Value<SharedStats>> =
    Contract::<Value<SharedStats>>::value("terrain_stats", "pulsar.terrain.stats");

/// The ports of [`TerrainPass`].
#[derive(Clone, Copy)]
pub struct TerrainPorts {
    targets: GBufferTargets,
    depth: Port<Texture>,
    planets: Opt<Value<Vec<Planet>>>,
    stats: Port<Value<SharedStats>>,
}

impl Ports for TerrainPorts {
    fn declare(io: &mut Io) -> Self {
        Self {
            targets: GBufferTargets::declare(io),
            depth: io.draw("depth", gbuffer::DEPTH),
            planets: io.payload(PLANETS),
            stats: io.offer("stats", TERRAIN_STATS),
        }
    }
}

struct Buffers {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    tiles: wgpu::Buffer,
    frame: wgpu::Buffer,
    index_count: u32,
}

/// Draws the planets the scene publishes ([`PLANETS`]).
pub struct TerrainPass {
    decls: Vec<PortDecl>,
    io: TerrainPorts,
    pipeline: wgpu::RenderPipeline,
    /// Made when there is first a planet.
    buffers: Option<Buffers>,
    group: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    cache: Cache,
    /// Where each planet was last frame.
    before: HashMap<u64, (DVec3, DQuat)>,
    selection: Selection,
    drawn: u32,
    stats: SharedStats,
}

/// The tiles of one planet in the cache.
struct PlanetTiles<'a> {
    cache: &'a mut Cache,
    radius: u64,
}

impl Tiles for PlanetTiles<'_> {
    fn ready(&mut self, tile: TileId) -> bool {
        let radius = self.radius;
        self.cache.get(Key { radius, tile }).is_some()
    }
}

impl TerrainPass {
    pub fn new(device: &wgpu::Device) -> Self {
        let (decls, io) = TerrainPorts::declared(Vec::new());
        let shader = helio_core::shader::module_with(
            device,
            "terrain",
            helio_core::include_wgsl!("../shaders/terrain.wgsl"),
            &[
                gbuffer::SURFACE_SNIPPET,
                gbuffer::OUTPUT_SNIPPET,
                gbuffer::MOTION_SNIPPET,
            ],
        );
        let targets = gbuffer::TARGET_FORMATS.map(|format| Some(format.into()));
        let pipeline = helio_core::shader::create_render_pipeline(
            device,
            wgpu::RenderPipelineDescriptor {
                label: Some("terrain"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("terrain_vertex"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("terrain_fragment"),
                    targets: &targets,
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(helio_core::depth::NEARER),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            },
        );
        Self {
            decls,
            io,
            pipeline,
            buffers: None,
            group: None,
            cache: Cache::new(),
            before: HashMap::new(),
            selection: Selection::default(),
            drawn: 0,
            stats: Arc::default(),
        }
    }

    fn make_buffers(device: &wgpu::Device, queue: &wgpu::Queue) -> Buffers {
        let buffer = |label, size, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let list = indices();
        let indices = buffer(
            "terrain indices",
            size_of_val(list.as_slice()) as u64,
            wgpu::BufferUsages::INDEX,
        );
        queue.write_buffer(&indices, 0, bytemuck::cast_slice(&list));
        Buffers {
            vertices: buffer(
                "terrain vertices",
                SLOTS as u64 * SLOT_BYTES,
                wgpu::BufferUsages::STORAGE,
            ),
            indices,
            tiles: buffer(
                "terrain tiles",
                (SLOTS * size_of::<GpuTile>()) as u64,
                wgpu::BufferUsages::STORAGE,
            ),
            frame: buffer(
                "terrain frame",
                size_of::<GpuFrame>() as u64,
                wgpu::BufferUsages::UNIFORM,
            ),
            index_count: list.len() as u32,
        }
    }
}

impl RenderPass for TerrainPass {
    fn name(&self) -> &'static str {
        "Terrain"
    }

    fn ports(&self) -> &[PortDecl] {
        &self.decls
    }

    fn offer(&self, ports: &mut PassIo<'_>) {
        ports.publish(self.io.stats, self.stats.clone());
    }

    fn settling_frames(&self) -> u32 {
        // Tiles arrive over the frames after what needs them is first seen.
        32
    }

    fn prepare(&mut self, ctx: &PrepareContext) -> HelioResult<()> {
        self.drawn = 0;
        let planets = ctx.try_value(self.io.planets).filter(|p| !p.is_empty());
        let Some(planets) = planets else {
            // Nothing to draw: the buffers go with the last planet.
            (self.buffers, self.group) = (None, None);
            self.cache = Cache::new();
            self.before.clear();
            return Ok(());
        };
        let buffers = self
            .buffers
            .get_or_insert_with(|| Self::make_buffers(ctx.device, ctx.queue));
        self.cache.frame += 1;
        self.cache.upload(ctx.queue, &buffers.vertices);

        let camera = ctx.camera_data;
        let [x, y, z, _] = camera.position_near;
        let origin = ctx.world_origin;
        let eye = origin + glam::Vec3::new(x, y, z).as_dvec3();
        // In the frame, that is, from the origin.
        let frustum = helio_core::depth::frustum_planes(camera.view_proj)
            .map(|plane| DVec4::from(glam::Vec4::from(plane)));

        let mut tiles: Vec<GpuTile> = Vec::new();
        let mut wanted: Vec<(Key, f64)> = Vec::new();
        let mut before = HashMap::with_capacity(planets.len());
        for planet in planets.iter() {
            let turn = planet.rotation;
            let back = turn.inverse();
            let place = planet.centre - origin;
            let view = View {
                eye: back * (eye - planet.centre),
                frustum: frustum.map(|plane| {
                    let normal = plane.truncate();
                    let length = normal.length();
                    if length <= f64::EPSILON {
                        return DVec4::ZERO;
                    }
                    ((back * normal) / length).extend((plane.w + normal.dot(place)) / length)
                }),
            };
            let radius = planet.radius.to_bits();
            select(
                planet.radius,
                &view,
                &mut PlanetTiles {
                    cache: &mut self.cache,
                    radius,
                },
                &mut self.selection,
            );
            wanted.extend(
                self.selection
                    .wanted
                    .iter()
                    .map(|&(tile, need)| (Key { radius, tile }, need)),
            );
            let (was_centre, was_turn) = self
                .before
                .get(&planet.id)
                .copied()
                .unwrap_or((planet.centre, turn));
            let moving = u32::from(was_centre != planet.centre || was_turn != turn);
            before.insert(planet.id, (planet.centre, turn));
            for &tile in &self.selection.draw {
                if tiles.len() == SLOTS {
                    break;
                }
                let Some(held) = self.cache.get(Key { radius, tile }) else {
                    continue;
                };
                tiles.push(GpuTile {
                    centre: (turn * held.centre + place).as_vec3().to_array(),
                    slot: held.slot,
                    turn: turn.as_quat().to_array(),
                    prev_centre: (was_turn * held.centre + (was_centre - origin))
                        .as_vec3()
                        .to_array(),
                    moving,
                    prev_turn: was_turn.as_quat().to_array(),
                    level: u32::from(tile.level),
                    pad: [0; 3],
                });
            }
        }
        self.before = before;
        self.cache.request(&mut wanted);
        self.drawn = tiles.len() as u32;
        if !tiles.is_empty() {
            ctx.queue
                .write_buffer(&buffers.tiles, 0, bytemuck::cast_slice(&tiles));
        }
        ctx.queue.write_buffer(
            &buffers.frame,
            0,
            bytemuck::bytes_of(&GpuFrame {
                screen: [ctx.width as f32, ctx.height as f32],
                vertices: VERTICES,
                pad: 0,
            }),
        );
        if self.group.as_ref().is_none_or(|(c, _)| c != ctx.camera) {
            let entries = [
                ctx.camera,
                &buffers.frame,
                &buffers.vertices,
                &buffers.tiles,
            ];
            let entries: [wgpu::BindGroupEntry<'_>; 4] =
                std::array::from_fn(|i| wgpu::BindGroupEntry {
                    binding: i as u32,
                    resource: entries[i].as_entire_binding(),
                });
            let group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("terrain"),
                layout: &self.pipeline.get_bind_group_layout(0),
                entries: &entries,
            });
            self.group = Some((ctx.camera.clone(), group));
        }
        if let Ok(mut stats) = self.stats.lock() {
            *stats = TerrainStats {
                drawn: self.drawn,
                held: self.cache.held() as u32,
                building: self.cache.building() as u32,
                builds: self.cache.builds,
            };
        }
        Ok(())
    }

    fn execute(&mut self, ctx: &mut PassContext) -> HelioResult<()> {
        let (Some(buffers), Some((_, group))) = (&self.buffers, &self.group) else {
            return Ok(());
        };
        if self.drawn == 0 {
            return Ok(());
        }
        let views = self.io.targets.ports().map(|port| ctx.view(port));
        let store = wgpu::StoreOp::Store;
        let load = wgpu::LoadOp::Load;
        let attachments = views.each_ref().map(|view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations { load, store },
            })
        });
        let depth = ctx.view(self.io.depth);
        let mut cmds = ctx.graphics_cmds();
        let mut pass = cmds.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("terrain"),
            color_attachments: &attachments,
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.set_index_buffer(buffers.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..buffers.index_count, 0, 0..self.drawn);
        Ok(())
    }
}

/// Planet terrain in the G-buffer.
pub struct TerrainFeature;

impl Feature for TerrainFeature {
    fn id(&self) -> &'static str {
        "pulsar.terrain"
    }

    fn register(&self, registrar: &mut FeatureRegistrar<'_>) {
        registrar.node(
            pass_node(
                "terrain_gbuffer",
                "Geometry: Terrain",
                "Passes: Geometry",
                "Draws the planets' ground into the G-buffer.",
                |build| {
                    build
                        .graph
                        .add_pass(Box::new(TerrainPass::new(build.env.device)));
                    Ok(())
                },
            )
            .with_ports::<TerrainPorts>()
            .drawer(Phase::GBuffer, 35)
            .main_only(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_as_the_gpu_gets_it_is_valid() {
        let source = helio_core::shader::resolve_with(
            include_str!("../shaders/terrain.wgsl"),
            &[
                gbuffer::SURFACE_SNIPPET,
                gbuffer::OUTPUT_SNIPPET,
                gbuffer::MOTION_SNIPPET,
            ],
        );
        let module = naga::front::wgsl::parse_str(&source)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{e:?}"));
    }
}
