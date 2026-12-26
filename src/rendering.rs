//! What the terrain plugin registers for a game that draws.

use engine_backend::subsystems::render::RenderFeatureRegistration;
use pulsar_world_registry::scene_payloads::ScenePayloadRegistration;

fn render_features() -> helio_feature_api::FeatureSet {
    helio_feature_api::FeatureSet::new().with(helio_pass_terrain::TerrainFeature)
}

pub(crate) fn build(p: &mut pulsar_plugins::PluginBuilder) {
    // The scene's planets, handed to the terrain pass every frame.
    p.add(ScenePayloadRegistration {
        origin: p.origin(),
        key: terrain_component::PLANETS_KEY,
        publish: terrain_component::publish_planets,
        settling: terrain_component::settling,
    });
    p.add(RenderFeatureRegistration {
        origin: p.origin(),
        features: render_features,
        configure: |config| config,
    });
}
