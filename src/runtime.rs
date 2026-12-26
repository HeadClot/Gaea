//! What the terrain plugin registers for a game (and the editor).

use engine_backend::scene::game_hooks::AssetChangedRegistration;
use engine_backend::scene::{ClassSpec, ComponentsBuilder};
use engine_fs::watchers::AssetChangeKind;
use terrain_component::{PlanetTerrainComponent, library};
use ui_types_common::AssetKind;

/// The kind of asset a planet file is.
const PLANET_FILES: &str = "terrain.planet";

pub(crate) fn build(p: &mut pulsar_plugins::PluginBuilder) {
    p.components()
        .class::<PlanetTerrainComponent>(ClassSpec::default());

    // A saved file reaches every open level that shows it.
    p.add(AssetChangeKind {
        origin: p.origin(),
        id: "terrain.planet_files",
        kind_of: |path| {
            library::is_planet_file(path).then(|| AssetKind::Custom(PLANET_FILES.into()))
        },
    });
    p.add(AssetChangedRegistration {
        origin: p.origin(),
        name: "terrain.planets.reload",
        on_changed: |_, path| {
            if library::is_planet_file(path) {
                library::changed(path)
            } else {
                0
            }
        },
    });

    // Only views have to draw again. Whoever asks for a planet's ground always
    // gets the newest.
    #[cfg(feature = "gpu")]
    {
        use pulsar_world_registry::SceneSubsystemRegistration;
        use terrain_component::PlanetVersions;

        p.add(SceneSubsystemRegistration {
            origin: p.origin(),
            name: PlanetVersions::NAME,
            install: |scene| scene.register_subsystem(PlanetVersions),
        });
        crate::rendering::build(p);
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "gpu")]
    #[test]
    fn registers_its_feature() {
        let features =
            engine_backend::subsystems::render::helio_renderer::render_features::plugin_features();
        assert!(
            features.ids().contains(&"pulsar.terrain"),
            "features: {:?}",
            features.ids()
        );
    }

    /// Every registration of the plugin names this root, so it resolves to
    /// the plugin's id.
    #[test]
    fn every_registration_resolves_to_the_plugin() {
        let ours: Vec<_> = pulsar_plugins::contributions()
            .into_iter()
            .filter(|summary| summary.origin == pulsar_plugins::origin!())
            .collect();
        assert!(
            ours.iter()
                .any(|summary| summary.category == "component.class")
        );
        for summary in &ours {
            assert_eq!(
                pulsar_plugins::plugin_of(summary.origin).map(|plugin| plugin.id.as_str()),
                Some("pulsar.terrain"),
                "{summary:?}"
            );
        }
    }
}
