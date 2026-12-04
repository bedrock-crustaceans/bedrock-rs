//! The definitions of one pack: their namespaces, the references to their bases, and what each
//! inherits.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_json_ui::ROOT_NAMESPACE;
use bedrock_addon_json::Value;

use crate::common::*;

#[test]
fn a_file_without_a_namespace_defines_in_root() {
    let stack = check("default_namespace");
    assert_eq!(ROOT_NAMESPACE, "_root");
    assert_eq!(control(&stack, "_root", "k").namespace, "_root");
}

#[test]
fn no_definition_has_an_empty_namespace() {
    // the game asserts "Namespace should not be empty at this point."; an empty
    // `namespace` is `_root` here
    let stack = one_file(r#"{ "namespace": "", "k": { "type": "panel" } }"#);
    assert!(stack.ui().get("_root", "k").is_some());
    assert!(
        stack
            .ui()
            .controls()
            .all(|control| !control.namespace.is_empty())
    );
    assert!(
        stack
            .ui()
            .namespaces
            .keys()
            .all(|namespace| !namespace.is_empty())
    );
}

/// The game keeps an inert definition named `namespace`; we leave it out.
#[test]
fn the_namespace_member_is_no_definition() {
    let stack = one_file(r#"{ "namespace": "a", "k": { "type": "panel" } }"#);
    assert!(stack.ui().get("a", "namespace").is_none());
    assert_eq!(stack.ui().controls().count(), 1);
}

#[test]
fn a_namespace_that_is_no_string_leaves_the_file_in_root() {
    let stack = one_file(r#"{ "namespace": 5, "k": { "type": "panel" } }"#);
    assert!(stack.ui().get("_root", "k").is_some());
    assert_eq!(
        findings(&stack),
        vec![(
            "core/invalid_type",
            Severity::Info,
            "wrong JSON type".to_owned()
        )]
    );
}

#[test]
fn a_reference_without_namespace_is_in_the_file_s_own() {
    check("reference_in_own_namespace");
}

#[test]
fn a_definition_inherits_its_base_s_members() {
    let stack = check("inheritance");
    let derived = control(&stack, "a", "d");
    // `raw` is the definition before flattening
    assert!(derived.raw.as_object().unwrap().get("size").is_none());
    assert!(derived.get("size").is_some());
    assert_eq!(derived.source_file, "ui/a.json");
    assert_eq!(derived.key.to_string(), "d@a.b");
}

#[test]
fn a_definition_inherits_along_a_chain() {
    check("chain");
}

#[test]
fn a_reference_may_name_its_base_through_a_variable() {
    check("variable_in_reference");
}

#[test]
fn a_reference_variable_comes_from_the_definition_then_the_globals() {
    let files = |globals: &'static str, body: &'static str| {
        let file = format!(
            r#"{{ "namespace": "a", "one": {{ "type": "panel" }}, "two": {{ "type": "label", "text": "t" }}, "k@a.$which": {body} }}"#
        );
        let stack = pack_with(&[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            ("ui/_global_variables.json", globals),
            ("ui/a.json", &file),
        ]);
        let k = control(&stack, "a", "k");
        (
            k.get("type").map(|t| t.as_str().unwrap().to_owned()),
            findings(&stack).len(),
        )
    };
    assert_eq!(
        files(r#"{ "$which": "one" }"#, "{}"),
        (Some("panel".to_owned()), 0)
    );
    assert_eq!(
        files(r#"{ "$which": "one" }"#, r#"{ "$which": "two" }"#),
        (Some("label".to_owned()), 0)
    );
    assert_eq!(
        files("{}", r#"{ "$which|default": "two" }"#),
        (Some("label".to_owned()), 0)
    );
    // a variable nothing here defines is the game's to resolve: no finding
    assert_eq!(files("{}", "{}"), (None, 0));
}

#[test]
fn a_reference_names_another_namespace_or_its_own() {
    let stack = pack_with(&[
        (
            "ui/_ui_defs.json",
            r#"{ "ui_defs": ["ui/a.json", "ui/b.json"] }"#,
        ),
        (
            "ui/a.json",
            r#"{ "namespace": "a", "base": { "type": "panel" }, "k@b.base": {}, "own@.base": {}, "plain@base": {} }"#,
        ),
        (
            "ui/b.json",
            r#"{ "namespace": "b", "base": { "type": "label", "text": "t" } }"#,
        ),
    ]);
    let type_of = |name: &str| {
        control(&stack, "a", name)
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    assert_eq!(type_of("k").as_deref(), Some("label"));
    assert_eq!(type_of("plain").as_deref(), Some("panel"));
    // an empty namespace before the dot is the file's own
    assert_eq!(type_of("own").as_deref(), Some("panel"));
    assert!(findings(&stack).is_empty(), "{:?}", findings(&stack));
}

#[test]
fn definitions_written_alike_with_different_bases_are_not_equal() {
    let files = |base: &'static str| {
        pack_with(&[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            ("ui/_global_variables.json", base),
            (
                "ui/a.json",
                r#"{ "namespace": "a", "x": { "layer": 1 }, "y": { "layer": 2 }, "k@$base": {} }"#,
            ),
        ])
    };
    let (on_x, again, on_y) = (
        files(r#"{ "$base": "x" }"#),
        files(r#"{ "$base": "x" }"#),
        files(r#"{ "$base": "y" }"#),
    );
    let k = |stack| control(stack, "a", "k");
    assert_eq!(k(&on_x).get("layer"), Some(&json("1")));
    assert_eq!(k(&on_y).get("layer"), Some(&json("2")));
    assert_eq!(k(&on_x).raw, k(&on_y).raw);
    assert_eq!(k(&on_x), k(&again));
    assert_ne!(k(&on_x), k(&on_y));
}

#[test]
fn one_member_read_through_the_chain_is_the_flattened_definitions_member() {
    // chains, a cycle, a definition leading into it and nulls at every distance
    let stack = one_file(
        r#"{ "namespace": "a",
            "far": { "type": "panel", "a": 1, "b": 2, "c": 3, "gone": null },
            "near@far": { "a": null, "c": 30, "n": [1] },
            "k@near": { "b": null, "own": true },
            "d@p": { "own": 1, "x": null },
            "p@q": { "x": "p", "only_p": 1, "hole": null },
            "q@p": { "x": "q", "only_q": 2, "hole": 5 },
            "text": "no object",
            "t@text": { "z": 1 } }"#,
    );
    let keys = [
        "type", "a", "b", "c", "gone", "n", "own", "x", "only_p", "only_q", "hole", "z", "none",
    ];
    for control in stack.ui().controls() {
        let body = control.body();
        for key in keys {
            let flattened = body
                .as_object()
                .and_then(|body| body.get(key))
                .filter(|member| !member.is_null());
            assert_eq!(control.get(key), flattened, "{}: {key}", control.key);
        }
    }
    assert_eq!(control(&stack, "a", "text").body(), json(r#""no object""#));
    assert_eq!(control(&stack, "a", "t").body(), json(r#"{ "z": 1 }"#));
    assert_eq!(
        control(&stack, "a", "d").body(),
        json(r#"{ "own": 1, "x": null, "only_p": 1, "only_q": 2, "hole": 5 }"#)
    );
}

#[test]
fn a_definition_leading_into_a_cycle_inherits_around_it_once() {
    // `d` inherits from `p`; `p` and `q` name each other. Each takes the nearest definition's
    // value of a member, a null member of a base is not inherited, and all three are reported.
    let stack = one_file(
        r#"{ "namespace": "a",
            "d@p": { "own": 1 },
            "p@q": { "x": "p", "only_p": 1, "hole": null },
            "q@p": { "x": "q", "only_q": 2, "hole": 5 } }"#,
    );
    assert_eq!(
        control(&stack, "a", "d").body(),
        json(r#"{ "own": 1, "x": "p", "only_p": 1, "only_q": 2, "hole": 5 }"#)
    );
    assert_eq!(
        control(&stack, "a", "p").body(),
        json(r#"{ "x": "p", "only_p": 1, "hole": null, "only_q": 2 }"#)
    );
    assert_eq!(
        control(&stack, "a", "q").body(),
        json(r#"{ "x": "q", "only_q": 2, "hole": 5, "only_p": 1 }"#)
    );
    assert_eq!(texts(&stack, "core/reference_cycle").len(), 3);
}

#[test]
fn around_a_cycle_the_nearest_definition_after_one_wins() {
    // a -> b -> c -> a. `x` is written by `a` and `c`, `y` by `a` and `b`: each definition
    // takes the first value on its way around, and `o` takes what `b` hands on
    let stack = one_file(
        r#"{ "namespace": "n",
            "a@b": { "x": "a", "y": "a" },
            "b@c": { "y": "b" },
            "c@a": { "x": "c" },
            "o@b": {} }"#,
    );
    let value = |name: &str, key: &str| control(&stack, "n", name).get(key).cloned();
    assert_eq!(value("b", "x"), Some(json(r#""c""#)));
    assert_eq!(value("c", "y"), Some(json(r#""a""#)));
    assert_eq!(value("a", "y"), Some(json(r#""a""#)));
    assert_eq!(value("o", "x"), Some(json(r#""c""#)));
    assert_eq!(value("o", "y"), Some(json(r#""b""#)));
    assert_eq!(
        control(&stack, "n", "o").body(),
        json(r#"{ "x": "c", "y": "b" }"#)
    );
    assert_eq!(
        control(&stack, "n", "b").body(),
        json(r#"{ "y": "b", "x": "c" }"#)
    );
}

#[test]
fn the_flattened_definition_lists_its_members_by_key() {
    // the game's flattened definition is a jsoncpp object, which iterates by key: neither the
    // order a file writes its members in nor where in a chain or a cycle a member comes from
    // shows in `body()`
    let stack = one_file(
        r#"{ "namespace": "n",
            "far": { "type": "panel", "m": 1, "b": 2 },
            "k@far": { "z": 1, "a": null, "c": 3 },
            "p@q": { "y": 1, "d": 1 },
            "q@r": { "x": 1, "e": 1 },
            "r@p": { "w": 1, "a": 1 },
            "o@q": { "f": 1 } }"#,
    );
    let keys = |name: &str| -> Vec<String> {
        let body = control(&stack, "n", name).body();
        let body = body.as_object().unwrap();
        body.keys().map(|key| key.as_str().to_owned()).collect()
    };
    assert_eq!(keys("k"), ["a", "b", "c", "m", "type", "z"]);
    for name in ["p", "q", "r"] {
        assert_eq!(keys(name), ["a", "d", "e", "w", "x", "y"], "{name}");
    }
    assert_eq!(keys("o"), ["a", "d", "e", "f", "w", "x", "y"]);
}

#[test]
fn a_null_member_of_a_base_is_not_inherited() {
    // "every member of a base that is non-null and absent": the null of the nearer base is
    // skipped and the farther base's value is taken; an own null stays
    let stack = one_file(
        r#"{ "namespace": "a",
            "far": { "type": "panel", "a": 1, "b": 2, "c": 3 },
            "near@far": { "a": null, "c": 30 },
            "k@near": { "b": null } }"#,
    );
    assert_eq!(
        control(&stack, "a", "k").body(),
        json(r#"{ "b": null, "c": 30, "a": 1, "type": "panel" }"#)
    );
    assert_eq!(
        control(&stack, "a", "near").body(),
        json(r#"{ "a": null, "c": 30, "b": 2, "type": "panel" }"#)
    );
    assert!(findings(&stack).is_empty());
}

#[test]
fn a_namespace_member_that_is_no_string_defines_nothing() {
    let stack = one_file(r#"{ "namespace": { "type": "panel" }, "k": { "type": "panel" } }"#);
    assert!(stack.ui().get("_root", "namespace").is_none());
    assert_eq!(stack.ui().controls().count(), 1);
    // it is still a member of the file, for write-back
    assert_eq!(stack.ui().files["ui/a.json"].defs.len(), 2);
}

/// Of two definitions with one namespace and name, the one of the first file wins.
#[test]
fn of_two_definitions_with_one_name_the_first_file_s_wins() {
    let stack = check("duplicate_across_files");
    assert_eq!(control(&stack, "a", "leaf").source_file, "ui/a.json");
}

/// A definition still inherits along its chain up to a base that does not resolve.
#[test]
fn a_chain_inherits_up_to_its_missing_base() {
    let stack =
        one_file(r#"{ "namespace": "a", "k@j": { "type": "panel" }, "j@gone": { "layer": 1 } }"#);
    assert_eq!(control(&stack, "a", "k").get("layer"), Some(&json("1")));
}
