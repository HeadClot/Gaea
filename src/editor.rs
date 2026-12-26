//! What the plugin adds to the editor (the `editor` feature).

use ui_common::asset_thumbnails::ThumbnailRendererRegistration;

pub(crate) fn build(p: &mut pulsar_plugins::PluginBuilder) {
    // The tab that opens planet files and presets.
    p.add(plugin_manager::PluginEditorProvider {
        origin: p.origin(),
        id: terrain_editor::PROVIDER_ID,
        create: terrain_editor::PlanetEditorProvider::create,
    });
    // What other plugins and assistants can ask for by name.
    for tool in terrain_editor::tools::all(p.origin()) {
        p.add(tool);
    }
    // The pictures of planets and presets in the content browser.
    for extension in terrain_editor::EXTENSIONS {
        p.add(ThumbnailRendererRegistration {
            origin: p.origin(),
            extension,
            render: terrain_editor::thumbnail::of_file,
        });
    }
}
