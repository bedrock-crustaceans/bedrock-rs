//! The probe over legacy documents: no upgrade step and no legacy reader rewrites or drops an
//! author's value in silence (the module `newest` is the probe over documents of the newest
//! format).
//!
//! One test per family with an upgrade chain or a legacy reader. Its inputs are LEGACY
//! documents of every version a step of the family starts from:
//!
//! * the documents of the family's own tests and fixtures that carry a `format_version` below
//!   the newest, or none: every JSON literal of the family crate's tests, of its stack tests
//!   and of the link tests of its rules here, and every small `.json` file of the family
//!   crate's fixtures (`documents::test_documents`);
//! * the documents of `documents_of_the_probe`, written for the members a step reads with no
//!   op that carries a value (the `callback` ops);
//! * and the inputs the probe MAKES of these, each probed at the one member it was
//!   made for: for every document, the document with each
//!   member already there that its own step, run alone, or the whole chain ADDS to it (once
//!   with another value of the member's type, once with a value of another type); the
//!   document with an unknown member `"zz": 3` in each of its objects; and the document with
//!   one more element in each of its lists.
//!
//! A document is probed when the family loads and writes it. Every value of it below the root
//! is replaced in turn by each of `probe::REPLACEMENTS` that is of another class than the value
//! (an integer is not replaced by `7`, a string not by `"x"`), once per version and place
//! (indices as `*`) of the family. With `T` the document and `T'` the document with the
//! replacement, `W` and `W'` what the family writes for them, the outcome must be one of:
//!
//! * **refused**: the load of `T'` yields no document;
//! * **said**: a finding the load of `T` does not have is at an enclosing member; or at the
//!   replaced place or below it, and `W'` loses nothing the author wrote BESIDE the member
//!   that `W` holds (an element of a list is told of as its list is);
//! * **said elsewhere**: a finding the load of `T` does not have is at another place (the
//!   member an upgrade step moved the value to, or what the loss of the value leaves wrong);
//! * **told as not read**: `W'` is `W` and a finding of both loads is at the place or at an
//!   enclosing member (a member the load says it drops or does not know, whatever it holds);
//! * **held**: `W'` holds the replacement where `W` did not (a number as the number it
//!   spells, a float member as the nearest `f32`); or `W'` is `W`, which holds the
//!   replacement, and the load of `T` was told at the place that its value is not read while
//!   this load is not (the replacement is what the member was read as);
//! * **carried**: `W'` depends on the replacement's value and not on its class alone: a second
//!   replacement of the same class (`8` for `7`, `"y"` for `"x"`) is written as another
//!   text, in values of the replacement's own type (a step that converts seconds to ticks, a
//!   name that gains its namespace);
//! * **absent**: the replacement is `null`, `[]` or `{}` and `W'` is what the document without
//!   the member writes (a `null` member is an absent member);
//! * **empty**: the replacement is `[]` or `{}` and `W'` is another text than `W`;
//! * **written as read**: the family writes its typed value as the client reads it, without
//!   a word on a member of another type (`places::WRITES_ITS_READING`), and `W'` holds the
//!   client's reading of the replacement: a reading of the non-strict reader at the place, the
//!   member's fallback for a value it does not take, or the document without the member for a
//!   value the client reads as no value.
//!
//! Anything else is a FAULT, of one of six kinds:
//!
//! * `no-effect`: `W'` is `W` (the replacement was ignored or defaulted in silence);
//! * `not-written`: the load yields a document and `to_json` refuses it, untold; or the load
//!   or the write panics;
//! * `collateral`: a member of `W` that is not owed to the replaced member is absent from
//!   `W'` (the author's sibling data went with the replaced value), also where a finding is
//!   at the replaced member alone;
//! * `not-reread`: the text a document (as it is, or a generated input) is written as does
//!   not load again to a document that is written as the same text;
//! * `displaced`: the document WITHOUT a member is written with a scalar the author wrote
//!   elsewhere that the document itself is written with fewer of, and no finding the document
//!   without the member lacks is at an enclosing member or at the member that holds the lost
//!   scalar (what a member's presence costs: a step that writes over a sibling);
//! * `changed`: `W'` neither holds nor carries the replacement (read as a constant, clamped,
//!   truncated or converted to another type in silence).
//!
//! Each member and element is also taken OUT of the document once (`(removed)`): the load
//! may refuse the document, say what is missing, or write the rest; a `collateral` fault is a
//! scalar the author wrote elsewhere that the written text loses with no new finding (a
//! component dropped whole for a member it lacks).
//!
//! `legacy:` lines (shown with `--show-output`) give the counts per family, `legacy-at:` lines
//! the faults: `family | version | path | replacement | kind | detail`, `legacy-elsewhere:`
//! lines every "said elsewhere": `family | path | replacement | finding`.

use bedrock_addon::load::LoadContext;
use bedrock_addon::pack::PackType;

use crate::common::document_types::{client, pack};
use crate::writable::places::outcome;

use probe::{Family, Reader, allow_listed, audit};

/// One test per row: `name: [family crates], [payload keys],
/// [(reader name, type, pack path, context), …], steps run alone;`. A row `test = "family" in
/// (from, below): …` probes the documents of the family in that band of versions.
macro_rules! legacy_families {
    ($( $test:ident $(= $name:literal in ($from:expr, $below:expr))? :
        [$($folder:literal),*], [$($key:literal),*],
        [$(($reader:literal, $type:ty, $path:literal, $cx:expr)),* $(,)?], $runs:expr; )*) => {
        $(
            #[test]
            fn $test() {
                crate::writable::legacy::probe::audit(&crate::writable::legacy::probe::Family {
                    name: legacy_families!(@name $test $($name)?),
                    folders: &[$($folder),*],
                    keys: &[$($key),*],
                    readers: vec![$(crate::writable::legacy::probe::reader::<$type>($reader, $path, $cx)),*],
                    runs: $runs,
                    band: legacy_families!(@band $($from, $below)?),
                });
            }
        )*
    };
    (@name $test:ident) => { stringify!($test) };
    (@name $test:ident $name:literal) => { $name };
    (@band) => { None };
    (@band $from:expr, $below:expr) => { Some(($from, $below)) };
}

/// The steps of `types`, each run alone in the context `load` gives.
macro_rules! steps {
    ($load:expr; $($type:ty),* $(,)?) => {
        vec![$(crate::writable::legacy::probe::step::<$type>($load)),*]
    };
}

mod documents;
mod documents_of_the_probe;
mod entity;
mod probe;

legacy_families! {
    block_culling: ["block_culling"], ["minecraft:block_culling_rules"], [
        ("a pack", bedrock_addon::families::block_culling::CullingRules, "block_culling/test.json", LoadContext::detached()),
    ], Vec::new();
    attachable: ["attachable"], ["minecraft:attachable"], [
        ("a pack", bedrock_addon::families::attachable::Attachable, "attachables/x.json", client((1, 21, 0))),
    ], Vec::new();
    entity_client: ["entity_client"], ["minecraft:client_entity"], [
        ("a pack", bedrock_addon::families::entity_client::EntityClient, "entity/x.entity.json", client((1, 21, 0))),
    ], Vec::new();
    spawn_rules: ["spawn_rules"], ["minecraft:spawn_rules"], [
        ("a pack", bedrock_addon::families::spawn_rules::SpawnRules, "spawn_rules/x.json", LoadContext::detached()),
    ], Vec::new();
    spawn_group: ["spawn_groups"], ["minecraft:spawn_groups"], [
        ("a pack", bedrock_addon::families::spawn_groups::SpawnGroup, "spawn_groups/x.json", LoadContext::detached()),
    ], Vec::new();
    biome: ["biome_server"], ["minecraft:biome"], [
        ("a pack", bedrock_addon::families::biome_server::Biome, "biomes/x.json", LoadContext::detached()),
    ], steps![LoadContext::detached;
        bedrock_addon::families::biome_server::history::v1_21_110::Biome,
        bedrock_addon::families::biome_server::history::v1_21_120::Biome,
        bedrock_addon::families::biome_server::history::v1_26_0::Biome,
    ];
    biome_client: ["biome_client_legacy"], ["minecraft:client_biome"], [
        ("a pack", bedrock_addon::families::biome_client::BiomeClient, "biomes/demo.client_biome.json", pack(PackType::Resource, (1, 26, 30))),
        ("the legacy file", bedrock_addon::families::biome_client_legacy::BiomesClientLegacy, "biomes_client.json", pack(PackType::Resource, (1, 26, 30))),
    ], steps![LoadContext::detached;
        bedrock_addon::families::biome_client::history::v1_21_40::BiomeClient,
        bedrock_addon::families::biome_client::history::v1_21_70::BiomeClient,
        bedrock_addon::families::biome_client::history::v1_21_90::BiomeClient,
        bedrock_addon::families::biome_client::history::v1_21_100::BiomeClient,
        bedrock_addon::families::biome_client::history::v1_21_110::BiomeClient,
        bedrock_addon::families::biome_client::history::v1_21_120::BiomeClient,
    ];
    feature: ["feature"], [
        "minecraft:scatter_feature", "minecraft:single_block_feature", "minecraft:snap_to_surface_feature"
    ], [
        ("a pack", bedrock_addon::families::feature::Feature, "features/test.json", LoadContext::detached()),
    ], Vec::new();
    dimension: ["dimension"], ["minecraft:dimension"], [
        ("a pack", bedrock_addon::families::dimension::Dimension, "dimensions/overworld.json", LoadContext::detached()),
    ], Vec::new();
    jigsaw: ["jigsaw"], [
        "minecraft:jigsaw", "minecraft:template_pool", "minecraft:structure_set", "minecraft:processor_list"
    ], [
        ("a structure", bedrock_addon::families::jigsaw::JigsawStructure, "worldgen/structures/a.json", pack(PackType::Behavior, (1, 26, 20))),
        ("a pool", bedrock_addon::families::jigsaw::TemplatePool, "worldgen/template_pools/p.json", pack(PackType::Behavior, (1, 26, 20))),
        ("a set", bedrock_addon::families::jigsaw::StructureSet, "worldgen/structure_sets/s.json", pack(PackType::Behavior, (1, 26, 20))),
        ("a processor list", bedrock_addon::families::jigsaw::ProcessorList, "worldgen/processors/l.json", pack(PackType::Behavior, (1, 26, 20))),
    ], Vec::new();
    trade_table: ["trade"], ["tiers"], [
        ("a pack", bedrock_addon::families::trade::TradeTable, "trading/x.json", LoadContext::detached()),
    ], Vec::new();
    camera_preset: ["camera"], ["minecraft:camera_preset"], [
        ("a pack", bedrock_addon::families::camera::CameraPreset, "cameras/presets/x.json", LoadContext::detached()),
    ], Vec::new();
    aim_assist: ["aim_assist"], ["minecraft:aim_assist_preset", "minecraft:aim_assist_categories"], [
        ("a preset", bedrock_addon::families::aim_assist::AimAssistPreset, "aim_assist/presets/test.json", LoadContext::detached()),
        ("the categories", bedrock_addon::families::aim_assist::AimAssistCategories, "aim_assist/categories/test.json", LoadContext::detached()),
    ], Vec::new();
    poi_types: ["poi"], ["minecraft:poi_block", "minecraft:poi_tag"], [
        ("a type", bedrock_addon::families::poi::PoiType, "poi/types/x.json", crate::common::document_types::poi()),
        ("a tag", bedrock_addon::families::poi::PoiTag, "poi/document.json", crate::common::document_types::poi()),
    ], Vec::new();
    particle: ["particle"], ["particle_effect"], [
        ("a pack", bedrock_addon::families::particle::ParticleEffect, "particles/demo.particle.json", pack(PackType::Resource, (1, 21, 100))),
    ], steps![LoadContext::detached;
        bedrock_addon::families::particle::history::v1_10_0::ParticleEffect,
    ];
    animation_controller: ["animation_controller"], ["animation_controllers"], [
        ("a pack", bedrock_addon::families::animation_controller::AnimationControllerFile, "animation_controllers/x.json", client((1, 16, 0))),
    ], steps![LoadContext::detached;
        bedrock_addon::families::animation_controller::history::v1_8_0::AnimationControllerFile,
    ];
    geometry: ["geometry"], ["minecraft:geometry"], [
        ("a pack", bedrock_addon::families::geometry::GeometryFile, "models/entity/x.json", LoadContext::detached()),
    ], steps![LoadContext::detached;
        bedrock_addon::families::geometry::history::v0_0_0::GeometryFile,
        bedrock_addon::families::geometry::history::v1_8_0::GeometryFile,
        bedrock_addon::families::geometry::history::v1_12_0::GeometryFile,
        bedrock_addon::families::geometry::history::v1_14_0::GeometryFile,
        bedrock_addon::families::geometry::history::v1_16_0::GeometryFile,
        bedrock_addon::families::geometry::history::v1_19_30::GeometryFile,
        bedrock_addon::families::geometry::history::v1_21_0::GeometryFile,
    ];
    fog: ["fog"], ["minecraft:fog_settings"], [
        ("a pack", bedrock_addon::families::fog::FogSettings, "fogs/x.json", LoadContext::detached()),
    ], steps![LoadContext::detached;
        bedrock_addon::families::fog::history::v1_16_100::FogDocument,
        bedrock_addon::families::fog::history::v1_21_0::FogDocument,
        bedrock_addon::families::fog::history::v1_21_90::FogDocument,
    ];
    render_configs: ["deferred_settings"], [
        "minecraft:lighting_settings", "minecraft:atmosphere_settings", "minecraft:water_settings",
        "minecraft:color_grading_settings", "minecraft:cubemap_settings", "minecraft:shadow_settings",
        "minecraft:pbr_fallback_settings", "minecraft:local_light_settings"
    ], [
        ("lighting", bedrock_addon::families::deferred_settings::LightingSettings, "test.json", LoadContext::detached()),
        ("atmosphere", bedrock_addon::families::deferred_settings::AtmosphereSettings, "test.json", LoadContext::detached()),
        ("water", bedrock_addon::families::deferred_settings::WaterSettings, "test.json", LoadContext::detached()),
        ("color grading", bedrock_addon::families::deferred_settings::ColorGradingSettings, "test.json", LoadContext::detached()),
        ("cubemap", bedrock_addon::families::deferred_settings::CubemapSettings, "test.json", LoadContext::detached()),
        ("shadows", bedrock_addon::families::deferred_settings::ShadowSettings, "test.json", LoadContext::detached()),
        ("pbr fallback", bedrock_addon::families::deferred_settings::PbrFallbackSettings, "test.json", LoadContext::detached()),
        ("local light", bedrock_addon::families::deferred_settings::LocalLightSettings, "test.json", LoadContext::detached()),
    ], Vec::new();
    texture_set: ["texture_set"], ["minecraft:texture_set"], [
        ("a pack", bedrock_addon::families::texture_set::TextureSet, "textures/blocks/x.texture_set.json", LoadContext::detached()),
    ], Vec::new();
    sound_definitions: ["sound_definitions_client"], ["sound_definitions"], [
        ("a pack", bedrock_addon::families::sound_definitions_client::SoundDefinitions, "sounds/sound_definitions.json", LoadContext::detached()),
    ], steps![LoadContext::detached;
        bedrock_addon::families::sound_definitions_client::history::v1_0_0::SoundDefinitions,
        bedrock_addon::families::sound_definitions_client::history::v1_14_0::SoundDefinitions,
        bedrock_addon::families::sound_definitions_client::history::v1_20_20::SoundDefinitions,
    ];
}

legacy_families! {
    block: ["block_server"], ["minecraft:block"], [
        ("a pack", bedrock_addon::families::block_server::Block, "blocks/x.json", LoadContext::detached()),
        ("an allow-listed pack", bedrock_addon::families::block_server::Block, "blocks/x.json", allow_listed()),
    ], steps![allow_listed;
        bedrock_addon::families::block_server::history::v1_16_0::Block,
        bedrock_addon::families::block_server::history::v1_16_100::Block,
        bedrock_addon::families::block_server::history::v1_18_0::Block,
        bedrock_addon::families::block_server::history::v1_19_10::Block,
        bedrock_addon::families::block_server::history::v1_19_20::Block,
        bedrock_addon::families::block_server::history::v1_19_30::Block,
        bedrock_addon::families::block_server::history::v1_19_40::Block,
        bedrock_addon::families::block_server::history::v1_19_80::Block,
        bedrock_addon::families::block_server::history::v1_20_10::Block,
        bedrock_addon::families::block_server::history::v1_20_60::Block,
        bedrock_addon::families::block_server::history::v1_21_30::Block,
        bedrock_addon::families::block_server::history::v1_21_60::Block,
        bedrock_addon::families::block_server::history::v1_21_90::Block,
        bedrock_addon::families::block_server::history::v1_26_0::Block,
    ];
    item: ["item"], ["minecraft:item"], [
        ("a pack", bedrock_addon::families::item::Item, "items/x.json", LoadContext::detached()),
        ("an allow-listed pack", bedrock_addon::families::item::Item, "items/x.json", allow_listed()),
        // The 1.20.80 list of custom components needs the Beta APIs below 1.21.10; its step's
        // documents loaded only as versionless legacy items, which 1.26.60 refuses.
        ("an allow-listed pack with the Beta APIs", bedrock_addon::families::item::Item, "items/x.json", {
            let mut cx = allow_listed();
            cx.beta_apis = true;
            cx
        }),
    ], steps![allow_listed;
        bedrock_addon::families::item::history::v1_10_0::Item,
        bedrock_addon::families::item::history::v1_16_100::Item,
        bedrock_addon::families::item::history::v1_19_83::Item,
        bedrock_addon::families::item::history::v1_20_0::Item,
        bedrock_addon::families::item::history::v1_20_20::Item,
        bedrock_addon::families::item::history::v1_20_30::Item,
        bedrock_addon::families::item::history::v1_20_40::Item,
        bedrock_addon::families::item::history::v1_20_50::Item,
        bedrock_addon::families::item::history::v1_20_60::Item,
        bedrock_addon::families::item::history::v1_20_80::Item,
        bedrock_addon::families::item::history::v1_21_10::Item,
        bedrock_addon::families::item::history::v1_21_30::Item,
        bedrock_addon::families::item::history::v1_21_40::Item,
        bedrock_addon::families::item::history::v1_21_50::Item,
        bedrock_addon::families::item::history::v1_21_60::Item,
        bedrock_addon::families::item::history::v1_21_80::Item,
        bedrock_addon::families::item::history::v1_21_90::Item,
        bedrock_addon::families::item::history::v1_21_110::Item,
        bedrock_addon::families::item::history::v1_26_0::Item,
        bedrock_addon::families::item::history::v1_26_30::Item,
        bedrock_addon::families::item::Item,
    ];
}

/// The saved pack settings have an entry of their own (`SavedSettings::parse`).
#[test]
fn pack_settings() {
    use bedrock_addon::pack::settings::SavedSettings;
    let read: Reader = (
        "the file",
        Box::new(|text: &str| {
            outcome(SavedSettings::parse(text.as_bytes()), |value| {
                value.to_json().map_err(|error| format!("{error:?}"))
            })
        }),
    );
    audit(&Family {
        name: "pack_settings",
        folders: &["pack/settings"],
        keys: &["minecraft:pack_settings"],
        readers: vec![read],
        runs: Vec::new(),
        band: None,
    });
}
