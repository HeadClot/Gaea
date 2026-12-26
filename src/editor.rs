//! What the plugin adds to the editor (the `editor` feature).

use ui_common::asset_thumbnails::ThumbnailRendererRegistration;

pub(crate) fn build(p: &mut pulsar_plugins::PluginBuilder) {
    // The tab that opens planet files.
    p.add(plugin_manager::PluginEditorProvider {
        origin: p.origin(),
        id: terrain_editor::PROVIDER_ID,
        create: terrain_editor::PlanetEditorProvider::create,
    });
    // What other plugins and assistants can ask for by name.
    for tool in terrain_editor::tools::all(p.origin()) {
        p.add(tool);
    }
    // The picture of a planet in the content browser.
    p.add(ThumbnailRendererRegistration {
        origin: p.origin(),
        extension: terrain_component::terrain_world::EXTENSION,
        render: terrain_editor::thumbnail::of_file,
    });
}
