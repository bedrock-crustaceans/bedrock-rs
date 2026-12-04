//! The upgrade from 1.18.0 to 1.26.50 (the game's `customizeDimensionUpgrade`): bounds become a
//! height, on the JSON step and on the struct, and what the step drops is noted.

use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::testing::{Checks, Run, step_output};
use bedrock_addon_family_dimension::Dimension;
use bedrock_addon_family_dimension::history;
use bedrock_addon_json::Value;

use crate::common::*;

/// The JSON at `path` (`/`-separated) of `value`.
fn at<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('/')
        .try_fold(value, |v, key| v.as_object().and_then(|o| o.get(key)))
}

/// `base` with `minecraft:dimension_bounds` `{min, max}`.
fn with_bounds(base: &Value, min: i32, max: i32) -> Value {
    let text = bedrock_addon_json::compact_text(base).unwrap().replace(
        r#""components":{"#,
        &format!(r#""components":{{"minecraft:dimension_bounds":{{"min":{min},"max":{max}}},"#),
    );
    bedrock_addon_json::from_str_jsonc(&text).unwrap()
}

/// The whole document the step reads: the dimension of `bounds`, if any.
fn overworld_input(bounds: Option<(i32, i32)>) -> Value {
    let base: Value = bedrock_addon_json::from_str_jsonc(
        r#"{"format_version": "1.21.60", "minecraft:dimension": {"description": {"identifier": "minecraft:overworld"}, "components": {"minecraft:generation": {"generator_type": "void"}}}}"#,
    )
    .unwrap();
    match bounds {
        Some((min, max)) => with_bounds(&base, min, max),
        None => base,
    }
}

/// The `(min_y, height_range)` the step makes of `bounds`, or `None` when it writes no height.
fn height_of(bounds: Option<(i32, i32)>) -> Option<(i64, i64)> {
    let checks = Checks {
        identifier: "minecraft:overworld",
        ..Checks::default()
    };
    let out = step_output::<history::v1_18_0::Dimension>(
        &overworld_input(bounds),
        Run::default(),
        &checks,
    )
    .expect("the step runs");
    let height = at(
        &out.payload,
        "minecraft:dimension/components/minecraft:dimension_height",
    )?;
    let member = |key| at(height, key).and_then(|v| v.as_number()?.as_i64());
    Some((member("min_y")?, member("height_range")?))
}

/// The height the struct upgrade makes of `bounds` (`None`: no bounds written).
fn upgraded_height(identifier: &str, bounds: Option<(i32, i32)>) -> Option<(i16, i16)> {
    use bedrock_addon_core::versioning::{Upgrade, UpgradeCx};
    use bedrock_addon_family_dimension::history::v1_18_0::{Components, Dimension};
    use bedrock_addon_family_dimension::{DimensionBounds, DimensionDescription, Generation};

    let old = Dimension {
        description: DimensionDescription {
            identifier: bedrock_addon_core::id::DimensionId::parse(identifier.to_owned()),
        },
        components: Components {
            dimension_bounds: bounds.map(|(min, max)| DimensionBounds::new(min, max)),
            generation: Generation {
                generator_type: "void".to_owned(),
            },
        },
        source_format_version: FormatVersion::new(1, 21, 60),
    };
    let mut diagnostics = bedrock_addon_core::diagnostic::Diagnostics::default();
    let new = old.upgrade(&mut UpgradeCx {
        load: &LoadContext::detached(),
        original_version: FormatVersion::new(1, 21, 60),
        identifier,
        actor_type: bedrock_addon_core::vanilla::ActorType::Mob,
        skip_section_a: false,
        reading: bedrock_addon_core::versioning::Reading::OWN,
        diagnostics: &mut diagnostics,
    });
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    new.components
        .dimension_height
        .map(|h| (h.min_y, h.height_range))
}

/// The `core/dropped_field` findings of the overworld, nether or end `identifier` at `version`
/// with the components `bounds` puts before its generator, as `"<severity> <path>"`.
fn dropped(identifier: &str, version: &str, bounds: &str) -> Vec<String> {
    let text = format!(
        r#"{{"format_version": "{version}", "minecraft:dimension": {{"description": {{"identifier": "{identifier}"}}, "components": {{{bounds}"minecraft:generation": {{"generator_type": "void"}}}}}}}}"#
    );
    loads(&text)
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/dropped_field")
        .map(|f| format!("{:?} {}", f.severity, f.location.json_path))
        .collect()
}

#[test]
fn the_vanilla_1_18_0_overworld_is_marked_upgraded() {
    let document = loads(&fixture("overworld_1_18_0.json"));
    assert!(document.version().upgraded);
}

#[test]
fn a_1_26_50_document_is_not_marked_upgraded() {
    let height = r#""minecraft:dimension_height": {"min_y": -64, "height_range": 384}, "minecraft:default_biome": {"biome": "minecraft:plains"}, "minecraft:generation": {"generator_type": "void"}"#;
    let document = loads(&dimension("1.26.50", "demo:sky", height));
    assert!(!document.version().upgraded);
}

#[test]
fn the_bounds_of_the_file_become_a_height_of_min_and_the_distance_to_max() {
    assert_eq!(height_of(Some((-64, 320))), Some((-64, 384)));
    assert_eq!(height_of(Some((-512, 512))), Some((-512, 1024)));
    // Every pair makes a height; `{0, 0}` is the one the newest format cannot spell,
    // and is written as nothing.
    assert_eq!(height_of(Some((16, 0))), Some((16, -16)));
    assert_eq!(height_of(Some((0, 0))), None);
    assert_eq!(height_of(None), None);
}

#[test]
fn the_upgrade_always_makes_a_height_min_and_max_minus_min() {
    // `min_y = (i16)min`, `height_range = (i16)(max − min)`, and the presence flag set even for
    // absent bounds (the presence flag of the height).
    let overworld = "minecraft:overworld";
    assert_eq!(
        upgraded_height(overworld, Some((-64, 320))),
        Some((-64, 384))
    );
    assert_eq!(upgraded_height(overworld, Some((16, 0))), Some((16, -16)));
    assert_eq!(upgraded_height(overworld, Some((64, 64))), Some((64, 0)));
    assert_eq!(upgraded_height(overworld, None), Some((0, 0)));
    assert_eq!(upgraded_height("minecraft:nether", None), Some((0, 0)));
}

#[test]
fn the_upgrade_keeps_sixteen_bits_of_each_height_member() {
    // Sixteen bits of each, as `bfi` stores them. No parsed file reaches a cut: the bind
    // constraints keep both bounds in [−512, 512], so `min` and `max − min`
    // (at most 1024 apart) always fit an i16; only a hand-built value shows the wrap.
    assert_eq!(
        upgraded_height("minecraft:overworld", Some((-512, 40_000))),
        Some((-512, i16::try_from(40_512_i32 - 65_536).unwrap()))
    );
}

#[test]
fn the_nether_and_the_end_without_bounds_upgrade_to_the_height_0_0_and_load() {
    // The step makes a height {0, 0} of absent bounds, which passes.
    for version in ["1.18.0", "1.21.60"] {
        for identifier in ["minecraft:nether", "minecraft:the_end"] {
            let document = loads(&dimension(version, identifier, VOID));
            let height = document.components.dimension_height.as_ref().unwrap();
            assert_eq!((height.min_y, height.height_range), (0, 0));
            assert!(above_info(document.diagnostics()).is_empty());
        }
    }
}

#[test]
fn the_upgrade_of_1_21_60_bounds_makes_a_height_and_no_default_biome() {
    let document = loads(&dimension(
        "1.21.60",
        "minecraft:overworld",
        &bounds(-64, 320),
    ));
    let height = document.components.dimension_height.as_ref().unwrap();
    assert_eq!((height.min_y, height.height_range), (-64, 384));
    assert!(document.components.default_biome.is_none());
    let document = loads(&dimension("1.21.60", "minecraft:nether", VOID));
    let height = document.components.dimension_height.as_ref().unwrap();
    assert_eq!((height.min_y, height.height_range), (0, 0));
    assert!(document.components.default_biome.is_none());
}

#[test]
fn the_loader_performance_dimension_upgrades_to_the_height_0_16_without_a_finding() {
    // The game's loader performance input for dimensions of 1.26.60, verbatim: the overworld
    // of its unit tests' `main` case, bounds {0, 16}.
    let document = loads(&fixture("loader_perf/LoaderPerfTests-2.json"));
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let height = document.components.dimension_height.as_ref().unwrap();
    assert_eq!((height.min_y, height.height_range), (0, 16));
}

#[test]
fn the_upgraded_as_written_document_equals_the_direct_parse() {
    let text = dimension("1.21.60", "minecraft:overworld", &bounds(-64, 320));
    let path = PackPath::from_static("dimensions/overworld.json");
    let cx = LoadContext::detached();
    let written = Dimension::parse_as_written(&path, text.as_bytes(), &cx).unwrap();
    let upgraded = history::upgrade(written, &cx).unwrap();
    let direct = <Dimension as Content>::parse(&path, text.as_bytes(), &cx).unwrap();
    assert_eq!(upgraded.value(), direct.value());
}

/// A `minecraft:dimension_height` of a document below 1.26.50 is no member of its format (the
/// game reads `minecraft:dimension_bounds` there); the step makes the height of the bounds,
/// and what the file has under the name is noted as dropped, whatever it holds.
#[test]
fn a_dimension_height_below_1_26_50_is_noted_as_dropped() {
    for height in [
        r#"{"min_y": -48, "height_range": 320}"#,
        r#"{"min_y": [7], "height_range": 320}"#,
        "[7]",
    ] {
        let components = format!(
            r#""minecraft:dimension_bounds": {{"min": -64, "max": 320}}, "minecraft:dimension_height": {height}, "#
        );
        assert_eq!(
            dropped("minecraft:overworld", "1.21.60", &components),
            ["Info minecraft:dimension/components/minecraft:dimension_height"],
            "{height}"
        );
    }
}

/// The height `{0, 0}` the step makes of zero bounds is written as nothing (the newest format
/// cannot spell it); where the file has the member that is noted at it (the nether and the
/// end load with it).
#[test]
fn bounds_that_become_no_height_are_noted_as_dropped() {
    for (identifier, version) in [
        ("minecraft:nether", "1.18.0"),
        ("minecraft:the_end", "1.21.60"),
    ] {
        assert_eq!(
            dropped(
                identifier,
                version,
                r#""minecraft:dimension_bounds": {"min": 0, "max": 0}, "#
            ),
            ["Info minecraft:dimension/components/minecraft:dimension_bounds"],
            "{identifier} {version}"
        );
    }
}

/// Bounds that become another height, and no bounds, say nothing.
#[test]
fn bounds_that_become_a_height_and_absent_bounds_are_not_noted() {
    let none: [&str; 0] = [];
    assert_eq!(
        dropped(
            "minecraft:overworld",
            "1.18.0",
            r#""minecraft:dimension_bounds": {"min": -64, "max": 320}, "#
        ),
        none
    );
    assert_eq!(dropped("minecraft:nether", "1.18.0", ""), none);
}
