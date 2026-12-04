//! Write: a negative zero. A real `-0.0` keeps its sign through the reader, the upgrade and the
//! conversion that types an older entity's components; an integer `-0` is zero.

use crate::common::{doc, parse};

/// An entity at `version` with the `components`: what its load says (`code Severity at path`,
/// the Molang note aside), and the text it is written as, on one line. The written text has
/// to load.
#[track_caller]
fn loaded_and_written(version: &str, components: &str) -> (Vec<String>, String) {
    let text = doc(
        version,
        &format!(
            r#"{{"description":{{"identifier":"demo:x","is_spawnable":true,"is_summonable":true}},"components":{{{components}}}}}"#
        ),
    );
    let document =
        parse(&text).unwrap_or_else(|rejected| panic!("rejected: {:?}", rejected.diagnostics));
    let told = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() != "core/molang_not_checked")
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    let written = document.to_json().expect("written");
    parse(&written)
        .unwrap_or_else(|rejected| panic!("the written text: {:?}", rejected.diagnostics));
    (
        told,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// A float written `-0.0` is held with its sign, and written with it: the text of a written
/// entity has the number the file had.
#[test]
fn a_negative_zero_is_written_with_its_sign() {
    let (_, written) = loaded_and_written(
        "1.26.50",
        r#""minecraft:collision_box":{"width":-0.0,"height":-0.0},"minecraft:rideable":{"seat_count":1,"seats":{"position":[-0.0,1,-0.0]}}"#,
    );
    assert!(written.matches("-0.0").count() >= 2, "{written}");
}

/// The same for an entity read at an older version, whose components go through the
/// conversion that types them as the game writes them back: a negative zero keeps its sign
/// there, in a typed component and in one kept as JSON.
#[test]
fn a_negative_zero_of_an_older_entity_is_written_with_its_sign() {
    let (found, written) = loaded_and_written(
        "1.26.30",
        r#""minecraft:collision_box":{"width":-0.0,"height":-0.0},"minecraft:scale":{"value":-0.0},"minecraft:rideable":{"seat_count":1,"seats":{"position":[-0.0,1,-0.0]}}"#,
    );
    assert_eq!(found, [] as [&str; 0]);
    assert_eq!(written.matches("-0.0").count(), 5, "{written}");
}

/// A negative zero where the member of an older entity is an integer is read as the integer
/// zero, without a word.
#[test]
fn a_negative_zero_in_an_integer_member_of_an_older_entity_is_the_integer_zero() {
    let (found, written) = loaded_and_written(
        "1.26.30",
        r#""minecraft:boss":{"hud_range":-0.0,"should_darken_sky":true},"minecraft:collision_box":{"width":1.0,"height":2.5}"#,
    );
    assert!(
        !found.iter().any(|f| f.contains("minecraft:boss")),
        "{found:?}"
    );
    assert!(
        written.contains(r#""hud_range": 0"#) && !written.contains("-0.0"),
        "{written}"
    );
}

/// A goal of an older entity, which a conversion types by writing and reading it, keeps the
/// sign of a negative zero.
#[test]
fn a_negative_zero_in_a_goal_of_an_older_entity_keeps_its_sign() {
    let (_, written) = loaded_and_written(
        "1.16.0",
        r#""minecraft:behavior.random_stroll":{"priority":1,"speed_multiplier":-0.0,"xz_dist":-0.0}"#,
    );
    assert!(written.contains(r#""speed_multiplier": -0.0"#), "{written}");
}
