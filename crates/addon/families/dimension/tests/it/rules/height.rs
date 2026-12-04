//! Part A of the validator: the height, written as a 1.26.50 height or made by the upgrade of
//! 1.18.0 bounds.

use bedrock_addon_core::diagnostic::Severity;

use super::{ABOVE_512, MIN_Y_GRID, NETHER_END, NOT_POSITIVE};
use crate::common::*;

/// The one finding of a part-A failure, which must be at `at` and reject the file.
#[track_caller]
fn rejected_for_height(text: &str, content_log: &str, at: &str) {
    let d = rejects(text);
    assert_eq!(errors(&d), [height_failure(content_log)], "{text}");
    let found = with_code(&d, "dimension/validation_failed");
    assert_eq!(found[0].location.json_path.to_string(), at);
}

const HEIGHT_AT: &str = "minecraft:dimension/components/minecraft:dimension_height";
const BOUNDS_AT: &str = "minecraft:dimension/components/minecraft:dimension_bounds";

#[test]
fn part_a_judges_a_1_26_50_height_with_the_engine_s_texts() {
    // case-16 (invalid bounds in the min_y and height format),
    // and case-2, the same document with another indentation: judged alike.
    for template in ["case-16", "case-2"] {
        let at = |id: &str, min_y: &str, range: &str| render(template, &[id, min_y, range]);
        rejected_for_height(
            &at("minecraft:overworld", "-60", "384"),
            MIN_Y_GRID,
            HEIGHT_AT,
        );
        rejected_for_height(
            &at("minecraft:overworld", "256", "512"),
            ABOVE_512,
            HEIGHT_AT,
        );
        for (identifier, min_y, range) in [
            ("minecraft:nether", "0", "128"),
            ("minecraft:the_end", "0", "128"),
            ("minecraft:the_end", "-64", "384"),
        ] {
            rejected_for_height(&at(identifier, min_y, range), NETHER_END, HEIGHT_AT);
        }
    }
}

#[test]
fn an_off_grid_height_range_fails_its_bind_constraint_before_part_a() {
    // `height_range` off the grid fails its bind constraint first; part A, whose text would
    // be "height_range must be divisible by 16", is not reached.
    for template in ["case-16", "case-2"] {
        let d = rejects(&render(template, &["minecraft:overworld", "-64", "390"]));
        assert_eq!(errors(&d), ["390 is not multiple of 16"], "{template}");
        assert_eq!(with_code(&d, "core/not_multiple_of").len(), 1, "{template}");
    }
}

#[test]
fn the_default_height_and_the_edges_of_a_valid_1_26_50_height_load() {
    for template in ["case-16", "case-2"] {
        for (min_y, range) in [
            ("-64", "384"),
            ("-512", "1024"),
            ("496", "16"),
            ("0", "512"),
        ] {
            let document = loads(&render(template, &["minecraft:overworld", min_y, range]));
            assert!(
                above_info(document.diagnostics()).is_empty(),
                "{template} {min_y} {range}"
            );
        }
    }
}

#[test]
fn part_a_judges_the_height_the_upgrade_makes_of_1_21_60_bounds() {
    // case-1: incorrect height values, or none for a custom dimension.
    let at =
        |version: &str, id: &str, min: &str, max: &str| render("case-1", &[version, id, min, max]);
    for version in ["1.18.0", "1.21.60"] {
        // Bounds without a positive range: equal bounds, zero or not, and a top below the
        // bottom.
        let overworld = "minecraft:overworld";
        for (min, max) in [("16", "0"), ("0", "0"), ("64", "64")] {
            rejected_for_height(&at(version, overworld, min, max), NOT_POSITIVE, BOUNDS_AT);
        }
        // Any bounds but zero are a custom height for the nether and the end, a non-zero
        // minimum alone included.
        for identifier in ["minecraft:nether", "minecraft:the_end"] {
            for (min, max) in [("0", "16"), ("-64", "0")] {
                rejected_for_height(&at(version, identifier, min, max), NETHER_END, BOUNDS_AT);
            }
        }
        // An overworld without bounds is the height {0, 0}: rejected (`height_range` ≤ 0).
        rejected_for_height(
            &render("case-9", &[version, overworld]),
            NOT_POSITIVE,
            BOUNDS_AT,
        );
    }
}

#[test]
fn bounds_that_make_a_valid_height_load() {
    let at =
        |version: &str, id: &str, min: &str, max: &str| render("case-1", &[version, id, min, max]);
    for version in ["1.18.0", "1.21.60"] {
        // A nether's zero bounds are the height {0, 0}, which passes.
        assert!(
            loads(&at(version, "minecraft:nether", "0", "0"))
                .diagnostics()
                .iter()
                .all(|f| f.severity <= Severity::Info)
        );
        let document = loads(&at(version, "minecraft:overworld", "-64", "320"));
        assert!(above_info(document.diagnostics()).is_empty());
    }
}

#[test]
fn part_a_takes_the_default_height_when_there_is_none() {
    // case-9 (the overworld without a height component takes the default height)
    // and case-15 (the nether without a height component).
    let document = loads(&render("case-9", &["1.26.50", "minecraft:overworld"]));
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert!(document.components.dimension_height.is_none());
    let document = loads(&engine("case-15.json"));
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}
