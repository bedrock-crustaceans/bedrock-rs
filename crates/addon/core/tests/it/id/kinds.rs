//! The keyed registries: one kind and alias each, with the syntax the family's folder uses.

use bedrock_addon_core::id::{
    AnimationRef, BiomeId, BlockId, EntityId, GeometryId, Id, ItemId, Kind, LootTablePath,
    MaterialId, RenderControllerId, SoundEventName, SpawnRulesId, StructureId, Syntax, TexturePath,
    kind,
};

use bedrock_addon_core::id::*;

const VANILLA: Syntax = Syntax::Namespaced {
    default_vanilla: true,
};
const NAMESPACED: Syntax = Syntax::Namespaced {
    default_vanilla: false,
};

fn syntax<K: Kind>(_: Option<Id<K>>) -> (Syntax, &'static str) {
    (K::SYNTAX, K::NAME)
}

#[test]
fn every_kind_has_its_syntax() {
    let table: &[((Syntax, &str), Syntax)] = &[
        (syntax::<kind::Block>(None::<BlockId>), VANILLA),
        (syntax(None::<ItemId>), VANILLA),
        (syntax(None::<EntityId>), VANILLA),
        (syntax(None::<SpawnRulesId>), VANILLA),
        (syntax(None::<BiomeId>), VANILLA),
        (
            syntax(None::<GeometryId>),
            Syntax::Prefixed {
                prefix: "geometry.",
                fold_case: true,
            },
        ),
        (syntax(None::<TexturePath>), Syntax::Path),
        (syntax(None::<MaterialId>), Syntax::Free),
        (syntax(None::<LootTablePath>), Syntax::Path),
        (syntax(None::<StructureId>), NAMESPACED),
        (syntax(None::<AnimationRef>), Syntax::Free),
        (syntax(None::<FeatureId>), NAMESPACED),
        (syntax(None::<FeatureRuleId>), NAMESPACED),
        (syntax(None::<TemplatePoolId>), NAMESPACED),
        (syntax(None::<ProcessorListId>), NAMESPACED),
        (syntax(None::<JigsawStructureId>), NAMESPACED),
        (syntax(None::<StructureSetId>), NAMESPACED),
        (syntax(None::<DimensionId>), NAMESPACED),
        (syntax(None::<TradeTablePath>), Syntax::Path),
        (syntax(None::<CameraPresetId>), NAMESPACED),
        (syntax(None::<CameraListId>), NAMESPACED),
        (syntax(None::<AimAssistPresetId>), NAMESPACED),
        (syntax(None::<AimAssistCategoryId>), NAMESPACED),
        (syntax(None::<ParticleId>), Syntax::Free),
        (syntax(None::<SoundEventName>), Syntax::Free),
        (syntax(None::<MusicDefinitionId>), Syntax::Free),
        (syntax(None::<FogId>), Syntax::Free),
        (syntax(None::<LightingSettingsId>), Syntax::Free),
        (syntax(None::<WaterSettingsId>), Syntax::Free),
        (syntax(None::<AtmosphereSettingsId>), Syntax::Free),
        (syntax(None::<ColorGradingSettingsId>), Syntax::Free),
        (syntax(None::<CubemapSettingsId>), Syntax::Free),
        (
            syntax(None::<RenderControllerId>),
            Syntax::Prefixed {
                prefix: "controller.render.",
                fold_case: true,
            },
        ),
        (syntax(None::<AtlasKey>), Syntax::Free),
        (syntax(None::<DialogueSceneTag>), Syntax::Free),
        (syntax(None::<FunctionPath>), Syntax::Path),
        (syntax(None::<LangKey>), Syntax::Free),
        (syntax(None::<ScriptModuleName>), Syntax::Free),
        (syntax(None::<ExtensionPointName>), Syntax::Free),
        (syntax(None::<VoxelShapeId>), Syntax::Free),
        (syntax(None::<RecipeId>), Syntax::Free),
        (syntax(None::<BehaviorTreeId>), Syntax::Free),
        (syntax(None::<PoiTypeId>), NAMESPACED),
        (syntax(None::<PoiTagId>), NAMESPACED),
        (syntax(None::<CullingRulesId>), NAMESPACED),
        (syntax(None::<AttachableId>), Syntax::Free),
        (syntax(None::<EntityClientAtomicId>), NAMESPACED),
        (syntax(None::<SpawnGroupId>), Syntax::Free),
        (syntax(None::<UiRootId>), NAMESPACED),
        (syntax(None::<UiCompositionId>), NAMESPACED),
        (syntax(None::<UiStyleId>), NAMESPACED),
        (syntax(None::<TrimPatternId>), Syntax::Free),
        (syntax(None::<TrimMaterialId>), Syntax::Free),
    ];
    let mut names = std::collections::HashSet::new();
    for ((actual, name), expected) in table {
        assert_eq!(actual, expected, "the syntax of {name}");
        assert!(names.insert(*name), "{name} names one kind");
    }
    assert_eq!(names.len(), 53);
}

/// A kind's name is the word a finding uses for its identifiers.
#[test]
fn a_kind_is_named_in_words() {
    assert_eq!(kind::Block::NAME, "block");
    assert_eq!(kind::TrimPattern::NAME, "trim pattern");
    assert_eq!(kind::TrimMaterial::NAME, "trim material");
}

#[test]
fn only_the_entity_space_and_items_carry_a_suffix() {
    assert_eq!(kind::Entity::SUFFIX, Suffix::Event);
    assert_eq!(kind::SpawnRules::SUFFIX, Suffix::Event);
    assert_eq!(kind::Item::SUFFIX, Suffix::Aux);
    assert_eq!(kind::Block::SUFFIX, Suffix::None);
}

#[test]
fn a_script_module_name_is_byte_exact() {
    let server = ScriptModuleName::new("@minecraft/server").unwrap();
    assert_ne!(server, ScriptModuleName::new("@Minecraft/server").unwrap());
}

#[test]
fn a_function_path_follows_the_pack_path_rules() {
    assert!(FunctionPath::new("folder/name").is_ok());
    assert!(FunctionPath::new("../name").is_err());
}
