//! Molang: the Molang members of `experience_reward`, `anger_level` and the block descriptors,
//! read, versioned by the pack and compiled.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{Molang, MolangSource};
#[cfg(feature = "molang")]
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    AngerLevel, BlockMovementSlowdownImmunity, EntityComponent, ExperienceReward,
};

use crate::common::component::*;

#[test]
fn a_number_experience_reward_is_a_constant_without_a_finding() {
    // A 1.26.0 `experience_reward {on_death: 5}`.
    let (mut reward, d) = strict::<ExperienceReward>(&fixture("experience_reward_number.json"));
    assert!(d.is_empty());
    assert_eq!(reward.on_death, Some(Molang::Const(5.0)));
    let d = passes(&mut reward, &pack([1, 21, 100]));
    assert!(d.is_empty(), "not compiled: {d:?}");
}

#[test]
fn an_experience_reward_string_compiles_at_the_pack_s_molang_version() {
    // `on_death: "'a' + 1"`: Molang 0 in a [1, 16, 0] pack, 13 in [1, 21, 100].
    let text = fixture("experience_reward_string.json");
    let (mut old_pack, _) = strict::<ExperienceReward>(&text);
    assert!(passes(&mut old_pack, &pack([1, 16, 0])).is_empty());
    let (mut new_pack, _) = strict::<ExperienceReward>(&text);
    let d = passes(&mut new_pack, &pack([1, 21, 100]));
    #[cfg(feature = "molang")]
    {
        assert!(has(
            &d,
            |c| matches!(c.id(), "core/invalid_molang"),
            Severity::Error,
            "on_death"
        ));
        assert_eq!(
            molang_codes(&d),
            vec![(
                Severity::Error,
                bedrock_addon_core::molang::DiagCode::StringMisuse
            )]
        );
    }
    #[cfg(not(feature = "molang"))]
    assert!(d.is_empty());
    let kept = new_pack
        .on_death
        .as_ref()
        .and_then(Molang::source)
        .map(MolangSource::as_str);
    assert_eq!(kept, Some("'a' + 1"), "the value is kept");
}

#[test]
fn an_experience_reward_object_compiles_at_its_own_version() {
    // `{"expression": "'a' + 1", "version": 2}` compiles at 2 in a
    // [1, 21, 100] pack.
    let text = fixture("experience_reward_object_with_version.json");
    let (mut reward, _) = strict::<ExperienceReward>(&text);
    let d = passes(&mut reward, &pack([1, 21, 100]));
    assert!(d.is_empty(), "{d:?}");
}

#[test]
fn an_experience_reward_object_is_an_invalid_type_information_in_the_lenient_conversion() {
    // The same object in a 1.21.100 document (lenient conversion, `SchemaValidated`):
    // an `InvalidType` information and the field default.
    let (reward, d) =
        lenient::<ExperienceReward>(&fixture("experience_reward_object_with_version.json"));
    assert_eq!(reward.on_death, None);
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/invalid_type"),
        Severity::Info,
        "on_death"
    ));
}

#[cfg(feature = "molang")]
#[test]
fn an_experience_reward_object_version_outside_the_range_is_an_invalid_version() {
    use bedrock_addon_core::molang::DiagCode;
    let cases: [(&str, &[(Severity, DiagCode)]); 3] = [
        (
            r#"{"on_death": {"expression": "query.is_baby ? 2 : 1", "version": -1}}"#,
            &[
                (Severity::Info, DiagCode::InvalidVersion),
                (Severity::Info, DiagCode::QueryDeprecated),
                (Severity::Error, DiagCode::UnknownQuery),
                (Severity::Error, DiagCode::Syntax),
            ],
        ),
        (
            r#"{"on_death": {"expression": "query.is_baby ? 2 : 1", "version": 14}}"#,
            &[
                (Severity::Info, DiagCode::InvalidVersion),
                (Severity::Info, DiagCode::QueryDeprecated),
                (Severity::Error, DiagCode::UnknownQuery),
                (Severity::Error, DiagCode::Syntax),
            ],
        ),
        (
            r#"{"on_death": {"expression": "1 + 1", "version": 14}}"#,
            &[(Severity::Info, DiagCode::InvalidVersion)],
        ),
    ];
    for (text, expected) in cases {
        let (mut reward, _) = strict::<ExperienceReward>(text);
        let d = passes(&mut reward, &pack([1, 21, 100]));
        let mut found = molang_codes(&d);
        let mut expected = expected.to_vec();
        found.sort_by_key(|(s, c)| (format!("{s:?}"), format!("{c:?}")));
        expected.sort_by_key(|(s, c)| (format!("{s:?}"), format!("{c:?}")));
        assert_eq!(found, expected, "{text}");
        assert!(reward.on_death.is_some(), "the value is kept");
    }
}

#[test]
fn a_bool_experience_reward_is_refused_by_pass_one() {
    // `StrictVersioned` in documents ≥ 1.21.110 (no bool).
    let (mut reward, _) = strict::<ExperienceReward>(r#"{"on_death": true}"#);
    let d = passes(&mut reward, &pack([1, 21, 100]));
    assert!(
        has(
            &d,
            |c| c.id() == "core/invalid_type",
            Severity::Error,
            "on_death"
        ),
        "{d:?}"
    );
}

#[test]
fn a_bool_experience_reward_is_kept_by_the_lenient_conversion() {
    let (reward, d) = lenient::<ExperienceReward>(r#"{"on_death": true}"#);
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(reward.on_death, Some(Molang::Bool(true)));
}

#[test]
fn anger_level_sound_conditions_compile() {
    let (mut anger, _) = strict::<AngerLevel>(ANGER_LEVEL);
    let d = passes(&mut anger, &pack([1, 21, 100]));
    assert!(!d.has_errors(), "{d:?}");
}

/// The component enum forwards the Molang walk to the component it holds.
#[test]
fn the_component_enum_forwards_the_molang_walk() {
    let (anger, _) = strict::<AngerLevel>(ANGER_LEVEL);
    let mut component = EntityComponent::from(anger);
    let d = passes(&mut component, &pack([1, 21, 100]));
    assert!(!d.has_errors(), "the enum forwards the walk: {d:?}");
}

#[test]
fn anger_level_sound_with_an_object_condition_is_dropped_by_the_lenient_conversion() {
    let (anger, d) = lenient::<AngerLevel>(
        r#"{"on_increase_sounds": [{"sound": "a", "condition": {"expression": "1", "version": 2}}, {"sound": "b", "condition": "1"}]}"#,
    );
    assert_eq!(anger.on_increase_sounds.len(), 1);
    assert_eq!(anger.on_increase_sounds[0].sound, "b");
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/invalid_type"),
        Severity::Info,
        "on_increase_sounds/0/condition"
    ));
}

#[test]
fn the_experience_reward_strings_of_the_1_13_0_step_compile() {
    // The 1.13.0 step inserts these strings into the baby and adult zombie's
    // `experience_reward`; they are compiled like authored ones.
    for on_death in [
        "query.last_hit_by_player ? 12 + (query.equipment_count * Math.Random(1,3)) : 0",
        "query.last_hit_by_player ? 5 + (query.equipment_count * Math.Random(1,3)) : 0",
        "query.last_hit_by_player ? (query.is_baby ? 12 : 5) + (Math.die_roll(query.equipment_count,1,3)) : 0",
        "!query.is_baby && query.last_hit_by_player ? Math.Random(1,3) : 0",
        "Math.Min(query.player_level * 7, 100)",
    ] {
        let mut reward = ExperienceReward {
            on_death: Some(Molang::Expr(MolangSource::string_without_context(on_death))),
            on_bred: Some(Molang::Expr(MolangSource::string_without_context(
                "Math.Random(1,7)",
            ))),
            ..ExperienceReward::default()
        };
        for version in [[1, 13, 0], [1, 21, 100]] {
            let d = passes(&mut reward, &pack(version));
            assert!(!d.has_errors(), "{on_death} at {version:?}: {d:?}");
        }
    }
}

/// A block descriptor `{"tags": "query.any_tag('stone')"}` in a component typed at the
/// document's version compiles at 13 in a [1, 16, 0] pack, with no finding.
#[test]
fn a_block_descriptor_tag_query_compiles_at_13() {
    let (mut good, _) = strict::<BlockMovementSlowdownImmunity>(
        r#"{"blocks": [{"tags": "query.any_tag('stone')"}]}"#,
    );
    let d = passes(&mut good, &pack([1, 16, 0]));
    assert!(d.is_empty(), "{d:?}");
}

/// `{"tags": "query.is_baby"}` is `UnknownQuery` and `Syntax`, the descriptor kept: the findings
/// do not reject (the game loads the entity).
#[test]
fn a_block_descriptor_tag_of_another_query_is_invalid_molang_and_kept() {
    let (mut bad, _) =
        strict::<BlockMovementSlowdownImmunity>(r#"{"blocks": [{"tags": "query.is_baby"}]}"#);
    let d = passes(&mut bad, &pack([1, 16, 0]));
    assert_eq!(bad.blocks.len(), 1, "the descriptor is kept");
    #[cfg(feature = "molang")]
    {
        use bedrock_addon_core::molang::DiagCode;
        let codes: Vec<DiagCode> = molang_codes(&d)
            .into_iter()
            .filter(|(s, _)| *s == Severity::Error)
            .map(|(_, c)| c)
            .collect();
        assert_eq!(
            codes,
            vec![DiagCode::UnknownQuery, DiagCode::Syntax],
            "{d:?}"
        );
        assert!(!d.has_errors(), "{d:?}");
        assert!(has(
            &d,
            |c| matches!(c.id(), "core/invalid_molang"),
            Severity::Error,
            "blocks/0/tags"
        ));
    }
    #[cfg(not(feature = "molang"))]
    assert!(d.is_empty());
}

/// The lenient conversion of `experience_reward` takes the field default for a string that does
/// not compile, with an `InvalidMolang` finding that does not reject; a compiling string is kept.
#[cfg(feature = "molang")]
#[test]
fn a_lenient_experience_reward_string_that_does_not_compile_is_the_default() {
    let cx = checking();
    let (value, d) = read_with(
        "minecraft:experience_reward",
        r#"{"on_death": "1 +", "on_bred": "Math.Random(1,7)"}"#,
        ConvertMode::Lenient,
        &cx,
    );
    let Some(EntityComponent::ExperienceReward(reward)) = value else {
        panic!("kept: {d:?}")
    };
    assert_eq!(reward.on_death, None, "the field default");
    assert!(reward.on_bred.is_some(), "a compiling string is kept");
    assert!(!d.has_errors(), "{d:?}");
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/invalid_molang"),
        Severity::Error,
        "on_death"
    ));
}

/// A strict read keeps a string that does not compile; pass 2 reports the error there.
#[cfg(feature = "molang")]
#[test]
fn a_strict_experience_reward_string_that_does_not_compile_is_kept() {
    let (value, d) = read_with(
        "minecraft:experience_reward",
        r#"{"on_death": "1 +"}"#,
        ConvertMode::Strict,
        &checking(),
    );
    assert!(d.is_empty() && value.is_some(), "{d:?}");
}

#[cfg(feature = "molang")]
#[test]
fn a_lenient_anger_sound_whose_condition_does_not_compile_is_dropped() {
    let cx = checking();
    let (value, d) = read_with(
        "minecraft:anger_level",
        r#"{"on_increase_sounds": [{"sound": "a", "condition": "1 +"}, {"sound": "b", "condition": "1"}]}"#,
        ConvertMode::Lenient,
        &cx,
    );
    let Some(EntityComponent::AngerLevel(anger)) = value else {
        panic!("kept: {d:?}")
    };
    assert_eq!(anger.on_increase_sounds.len(), 1);
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/invalid_molang"),
        Severity::Error,
        "on_increase_sounds/0/condition"
    ));
}
