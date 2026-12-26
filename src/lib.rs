//! Planet Terrain (`pulsar.terrain`): the plugin's root crate, the one place
//! the plugin registers everything it contributes.
//!
//! `terrain_world` holds the cube sphere, the quadtree and the tile meshes,
//! `terrain_component` the planet component, `helio-pass-terrain` the drawer,
//! and `terrain_design` and `terrain_editor` the planet editor. The designs are
//! in `docs/terrain-design.md` and `docs/planet-editor-spec.md`.

pulsar_plugins::installed!("pulsar-plugin.toml", build);

/// Everything the plugin registers.
pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    runtime::build(p);
    #[cfg(feature = "editor")]
    editor::build(p);
}

pub use terrain_component;

#[cfg(feature = "editor")]
mod editor;
#[cfg(feature = "gpu")]
mod rendering;
pub mod runtime;

#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();
