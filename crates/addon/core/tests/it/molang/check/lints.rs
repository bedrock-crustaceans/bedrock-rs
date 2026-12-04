//! The lints of an expression that compiles: what molang cannot evaluate, client-only queries
//! on the server, the pack-setting queries, and the argument counts the crate corrects.

use bedrock_addon_core::diagnostic::{Code, DiagnosticDetail, Severity, codes};
use bedrock_addon_core::molang::{DiagCode, MolangOutcome, Side};

use super::common::*;

/// A behaviour-pack expression molang cannot evaluate parses, and gets one `MolangLint`
/// information (the game logs nothing for it).
#[test]
fn an_unevaluable_expression_in_a_behaviour_pack_is_linted() {
    let checked = check("geometry.default", &CEREAL, Side::Server, &pack(1, 21, 100));
    assert_eq!(checked.outcome, MolangOutcome::Ok);
    let found: Vec<(&Code, Severity)> = checked
        .diagnostics
        .iter()
        .map(|d| (&d.code, d.severity))
        .collect();
    assert_eq!(
        found,
        [(
            &codes::MOLANG_LINT.with(["geometry.default"]),
            Severity::Info
        )]
    );
}

/// A client-only query compiled for the server resolves, with an info lint.
#[test]
fn a_client_only_query_on_the_server_is_an_info_lint() {
    let checked = check("q.anim_time", &CEREAL, Side::Server, &pack(1, 21, 100));
    assert_eq!(checked.outcome, MolangOutcome::Ok);
    let lints: Vec<(DiagCode, Severity)> = checked
        .diagnostics
        .iter()
        .filter(|d| d.code.id() == "core/molang_lint")
        .filter_map(|d| match d.detail.as_deref() {
            Some(DiagnosticDetail::Molang(m)) => Some((m.code(), d.severity)),
            _ => None,
        })
        .collect();
    assert_eq!(lints, [(DiagCode::QueryClientOnly, Severity::Info)]);
}

/// Expressions that use the three pack-setting queries, once or more.
const PACK_SETTING_EXPRESSIONS: [&str; 5] = [
    "query.get_pack_setting('ns:slider')",
    "q.is_pack_setting_enabled('ns:toggle')",
    "query.is_pack_setting_selected('ns:dropdown', 'banana')",
    "query.get_pack_setting('ns:a') + query.get_pack_setting('ns:b')",
    "q.is_pack_setting_enabled('ns:a') ? query.get_pack_setting('ns:b') : 0",
];

/// The three pack-setting queries do not work in a behaviour pack at all, so on the server each
/// expression that uses one is told once. The crate reports an information: the game's line
/// comes from the query itself, at run time.
#[test]
fn a_pack_setting_query_on_the_server_is_one_information_per_expression() {
    let information = [(DiagCode::QueryClientOnly, Severity::Info)];
    for text in PACK_SETTING_EXPRESSIONS {
        assert_eq!(lints_of(text, Side::Server), information, "{text}");
    }
}

#[test]
fn a_pack_setting_query_on_the_client_is_no_lint() {
    for text in PACK_SETTING_EXPRESSIONS {
        assert_eq!(lints_of(text, Side::Client), [], "{text}");
    }
}

/// By name: a query that merely starts like one, and every other client-only query, keeps
/// molang's info, one per use.
#[test]
fn every_other_client_only_query_is_one_information_per_use() {
    assert_eq!(
        lints_of(
            "q.anim_time + q.get_pack_setting('ns:a') + q.anim_time",
            Side::Server
        ),
        [
            (DiagCode::QueryClientOnly, Severity::Info),
            (DiagCode::QueryClientOnly, Severity::Info),
            (DiagCode::QueryClientOnly, Severity::Info)
        ]
    );
}

/// Vanilla's own files call the two equipped-item tag queries with a slot and a tag; molang's
/// table registers them with at most one argument.
#[test]
fn the_equipped_item_tag_queries_take_a_slot_and_a_tag() {
    for side in [Side::Server, Side::Client] {
        for text in [
            "query.equipped_item_any_tag('slot.weapon.mainhand', 'minecraft:is_tool')",
            "q.equipped_item_all_tags('slot.weapon.offhand', 'a')",
            "query.equipped_item_any_tag('slot.weapon.mainhand')",
            "query.equipped_item_any_tag('slot.weapon.mainhand', 'a') && \
             query.equipped_item_all_tags('slot.weapon.mainhand', 'b')",
        ] {
            let arity: Vec<_> = lints_of(text, side)
                .into_iter()
                .filter(|(code, _)| *code == DiagCode::QueryArity)
                .collect();
            assert!(arity.is_empty(), "{text}: {arity:?}");
        }
    }
}

/// The count molang's table has stays its lint for every other query, and for the two
/// equipped-item tag queries beyond a slot and a tag.
#[test]
fn the_argument_count_lint_stays_beyond_a_slot_and_a_tag() {
    for side in [Side::Server, Side::Client] {
        for text in [
            "query.is_item_equipped('main_hand', 'x')",
            "query.equipped_item_any_tag('slot.weapon.mainhand', 'a', 'b')",
            "query.equipped_item_any_tag('slot.weapon.mainhand', 'a') && \
             query.is_item_equipped('main_hand', 'x')",
        ] {
            let arity = lints_of(text, side)
                .into_iter()
                .filter(|(code, _)| *code == DiagCode::QueryArity)
                .count();
            assert_eq!(arity, 1, "{text}");
        }
    }
}

/// `query.anger_level` is registered with no argument, and the game's implementation never reads
/// the argument list, so vanilla's warden (`query.anger_level(this) >= 5`) runs with no log: the
/// one-argument call raises no lint.
#[test]
fn query_anger_level_takes_the_warden_s_one_argument() {
    for side in [Side::Server, Side::Client] {
        for text in ["query.anger_level(this) >= 5", "q.anger_level(this) >= 2"] {
            let arity: Vec<_> = lints_of(text, side)
                .into_iter()
                .filter(|(code, _)| *code == DiagCode::QueryArity)
                .collect();
            assert!(arity.is_empty(), "{text}: {arity:?}");
        }
    }
}

/// Every other argument count of `query.anger_level` stays molang's lint.
#[test]
fn query_anger_level_with_two_arguments_keeps_the_argument_count_lint() {
    for side in [Side::Server, Side::Client] {
        let arity = lints_of("query.anger_level(this, 1)", side)
            .into_iter()
            .filter(|(code, _)| *code == DiagCode::QueryArity)
            .count();
        assert_eq!(arity, 1);
    }
}
