//! Planet Terrain (`pulsar.terrain`): the plugin's root crate, the one place
//! the plugin registers everything it contributes.
//!
//! `terrain_world` holds the cube sphere, the quadtree and the tile meshes,
//! `terrain_component` the planet component, and `helio-pass-terrain` the
//! drawer. The design is Orrery's `docs/terrain-design.md`.

pulsar_plugins::installed!("pulsar-plugin.toml", build);

/// Everything the plugin registers.
pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    runtime::build(p);
}

pub use terrain_component;

#[cfg(feature = "gpu")]
mod rendering;
pub mod runtime;

#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();
