//! The members an item format deprecates, told with the game's text from the version they go
//! at: `foil`, `render_offsets`, `mining_speed`, `creative_category`, the `tag:` keys and the
//! seed.

use bedrock_addon_core::diagnostic::{Severity, codes};

use crate::item::common::*;

/// A foil beside a stack size of one, the item's one other component.
const FOIL: &str = r#""minecraft:foil": true, "minecraft:max_stack_size": 1"#;

#[test]
fn the_foil_is_deprecated_from_1_20_20() {
    let at_20 = loads(&item("1.20.20", "demo:x", FOIL), &third_party());
    finding(
        at_20.diagnostics(),
        "item/foil_deprecated",
        "minecraft:item/components/minecraft:foil",
        "minecraft:foil has been deprecated in format versions 1.20.20 and above. Use minecraft:glint instead.",
    );
    assert_eq!(at_20.legacy.is_glint, None);
}

/// A third-party pack's foil below 1.20.20, without the legacy creator features, is no glint.
/// The game gives no text: the text is ours, told once, an information.
#[test]
fn a_third_party_foil_below_1_20_20_is_ignored_and_told_once_as_an_information() {
    let third = loads(&item("1.20.10", "demo:x", FOIL), &third_party());
    assert_eq!(third.legacy.is_glint, None);
    assert_eq!(with_code(third.diagnostics(), "item/foil_ignored").len(), 1);
    finding(
        third.diagnostics(),
        "item/foil_ignored",
        "minecraft:item/components/minecraft:foil",
        "minecraft:foil is ignored for this pack; use minecraft:glint",
    );
    assert!(
        third
            .diagnostics()
            .iter()
            .filter(|f| f.code.id() == "item/foil_ignored")
            .all(|f| f.severity == Severity::Info)
    );
}

#[test]
fn a_foil_beside_a_glint_is_the_same_component_twice() {
    let both = loads(
        &item(
            "1.20.20",
            "demo:x",
            r#""minecraft:foil": true, "minecraft:glint": true"#,
        ),
        &third_party(),
    );
    assert!(has(both.diagnostics(), |c| c
        .args_of(&codes::DUPLICATE_COMPONENT_VERSION)
        .is_some_and(
            |args| args[0] == "minecraft:foil" && args[1] == "minecraft:glint"
        )));
}

#[test]
fn render_offsets_is_deprecated_at_1_20_10() {
    let offsets = loads(
        &item(
            "1.20.10",
            "demo:x",
            r#""minecraft:render_offsets": "tools""#,
        ),
        &third_party(),
    );
    finding(
        offsets.diagnostics(),
        "core/deprecated_in_format",
        "minecraft:item/components/minecraft:render_offsets",
        "minecraft:render_offsets has been deprecated and is not available in json format 1.20.10",
    );
}

/// From 1.20.30 the mining speed is told as deprecated and not read.
#[test]
fn the_mining_speed_is_deprecated_from_1_20_30() {
    let speed = r#""minecraft:mining_speed": 1.5, "minecraft:max_stack_size": 1"#;
    let gone = loads(&item("1.20.30", "demo:x", speed), &third_party());
    assert_eq!(gone.legacy.mining_speed, None);
    finding(
        gone.diagnostics(),
        "item/mining_speed_deprecated",
        "minecraft:item/components/minecraft:mining_speed",
        "minecraft:mining_speed has been deprecated in format versions 1.20.30",
    );
}

#[test]
fn the_creative_category_is_deprecated_at_1_20_20() {
    let category = loads(
        &item(
            "1.20.20",
            "demo:x",
            r#""minecraft:creative_category": {"parent": "x"}, "minecraft:max_stack_size": 1"#,
        ),
        &third_party(),
    );
    finding(
        category.diagnostics(),
        "item/creative_category_deprecated",
        "minecraft:item/components/minecraft:creative_category",
        "minecraft:creative_category has been deprecated and is not available in json format 1.20.20",
    );
}

#[test]
fn a_tag_key_is_deprecated_from_1_20_50() {
    let late = loads(
        &item("1.20.50", "demo:x", r#""tag:demo:old": {}"#),
        &third_party(),
    );
    finding(
        late.diagnostics(),
        "item/tag_deprecated",
        "minecraft:item/components/tag:demo:old",
        "tag: has been deprecated in format versions 1.20.50",
    );
}

/// The seed warning (`minecraft:seed has been deprecated…`) in `d`.
fn seed_warned(d: &bedrock_addon_core::diagnostic::Diagnostics) -> bool {
    d.iter().any(|f| {
        f.code.id() == "item/seed_deprecated"
            && f.severity == Severity::Warning
            && f.location.json_path.to_string() == "minecraft:item/components/minecraft:seed"
            && f.code
                .to_string()
                .contains("minecraft:seed has been deprecated")
    })
}

/// The seed is told as deprecated above 1.16.100, in the legacy format and in a component
/// document.
#[test]
fn the_seed_warning_is_above_1_16_100() {
    let seed = r#""minecraft:seed": {"crop_result": "wheat"}"#;
    let at_100 = loads(&item("1.16.100", "demo:x", seed), &third_party());
    assert!(!seed_warned(at_100.diagnostics()));
    let at_101 = loads(&item("1.16.101", "demo:x", seed), &third_party());
    assert!(seed_warned(at_101.diagnostics()));
    let components = format!(r#"{seed}, "minecraft:max_stack_size": 16"#);
    let modern = loads(&item("1.21.0", "demo:x", &components), &third_party());
    assert!(seed_warned(modern.diagnostics()));
}
