//! Discovery across the packs of a stack: one discovery serves every pack, the highest
//! first, and a script module whose UUID and version a higher pack's plugin has is skipped.

use crate::script_module::common::{JS, brief, legacy, listed, row, stack, twin};

#[test]
fn a_module_an_earlier_pack_brought_is_skipped() {
    let server = r#"{ "module_name": "@minecraft/server", "version": "2.0.0" }"#;
    let found = stack(&[twin("top", JS, server), twin("lower", JS, server)]);
    assert_eq!(brief(found[0].diagnostics()), []);
    assert!(found[0].plugin().is_some());
    assert!(found[1].plugin().is_none());
    assert_eq!(
        listed(found[1].diagnostics()),
        [(
            "script/plugin_module_exists".to_owned(),
            "warning",
            "modules/0".to_owned(),
            "Plugin [lower - 3.2.1] - module uuid [22222222-2222-2222-2222-222222222201] with version [3.2.1] already exists, skipping."
                .to_owned(),
        )]
    );
}

#[test]
fn of_three_packs_with_one_module_the_first_alone_runs() {
    let found = stack(&[twin("a", JS, ""), twin("bb", JS, ""), twin("ccc", JS, "")]);
    let runs: Vec<bool> = found.iter().map(|d| d.plugin().is_some()).collect();
    assert_eq!(runs, [true, false, false]);
    for later in &found[1..] {
        assert_eq!(
            brief(later.diagnostics()),
            [row("script/plugin_module_exists", "warning", "modules/0")]
        );
    }
}

#[test]
fn another_version_or_another_uuid_is_another_plugin() {
    let other_version = twin("bb", JS, "").replace("[3, 2, 1]", "[3, 2, 2]");
    let other_uuid = legacy("ccc", 2, JS, "");
    let found = stack(&[twin("a", JS, ""), other_version, other_uuid]);
    let runs: Vec<bool> = found.iter().map(|d| d.plugin().is_some()).collect();
    assert_eq!(runs, [true, true, true]);
}

#[test]
fn a_plugin_whose_context_failed_still_holds_its_module() {
    // The top pack's plugin is discovered and fails at context creation: the plugin
    // exists, so the lower pack's equal module is skipped, in two and in three packs.
    let unshipped = r#"{ "module_name": "@minecraft/server", "version": "9.0.0" }"#;
    let found = stack(&[
        twin("a", JS, unshipped),
        twin("bb", JS, ""),
        twin("ccc", JS, ""),
    ]);
    assert_eq!(
        brief(found[0].diagnostics()),
        [row(
            "core/script_module_version_unavailable",
            "error",
            "dependencies/0"
        )]
    );
    for later in &found[1..] {
        assert!(later.plugin().is_none());
        assert_eq!(
            brief(later.diagnostics()),
            [row("script/plugin_module_exists", "warning", "modules/0")]
        );
    }
}

#[test]
fn a_module_discovery_rejected_is_no_plugin_and_the_next_pack_runs() {
    // Vanilla's rule is "a plugin with this UUID and version already exists": a module that
    // discovery rejected made no plugin, so the next pack's equal module is discovered, and
    // the third is then skipped.
    let gated = r#"{ "module_name": "@minecraft/server", "version": "beta" }"#;
    let found = stack(&[
        twin("a", JS, gated),
        twin("bb", JS, ""),
        twin("ccc", JS, ""),
    ]);
    assert_eq!(
        brief(found[0].diagnostics()),
        [row("script/plugin_beta_apis", "error", "dependencies/0")]
    );
    assert!(found[0].plugin().is_none());
    assert!(found[1].plugin().is_some());
    assert_eq!(brief(found[1].diagnostics()), []);
    assert!(found[2].plugin().is_none());
    assert_eq!(
        brief(found[2].diagnostics()),
        [row("script/plugin_module_exists", "warning", "modules/0")]
    );
}

#[test]
fn a_module_whose_main_file_is_missing_still_holds_its_module() {
    // Vanilla builds the plugin before `ValidatePlugin` looks for the main file, and the
    // game has no fall-back for a missing main file: the module that won its UUID and version keeps it,
    // so the lower pack's equal module is skipped, in two packs and in three.
    let missing = r#", "entry": "scripts/missing.js""#;
    for lower in [
        vec![twin("bb", JS, "")],
        vec![twin("bb", JS, ""), twin("ccc", JS, "")],
    ] {
        let mut packs = vec![twin("a", missing, "")];
        packs.extend(lower);
        let found = stack(&packs);
        assert_eq!(
            listed(found[0].diagnostics()),
            [(
                "script/plugin_missing_main_file".to_owned(),
                "error",
                "modules/0/entry".to_owned(),
                "Plugin [a - 3.2.1] - does not contain main file [missing.js].".to_owned(),
            )]
        );
        assert!(found[0].plugin().is_none());
        for later in &found[1..] {
            assert!(later.plugin().is_none(), "no pack below runs the module");
            assert_eq!(
                brief(later.diagnostics()),
                [row("script/plugin_module_exists", "warning", "modules/0")]
            );
        }
    }
}

/// The manifest of `pack` as [`twin`] makes it, with a client script module.
fn client(pack: &str) -> String {
    twin(pack, JS, "").replace(r#""type": "script""#, r#""type": "client_script""#)
}

#[test]
fn a_script_and_a_client_script_twin_do_not_shadow_each_other() {
    // Vanilla discovers the plugins of one resource type at a time (the server's manager
    // asks for `script`, the client's for `client_script`), so "already exists" is per
    // target: one discovery that is handed both keeps them apart.
    for packs in [
        [twin("a", JS, ""), client("bb")],
        [client("a"), twin("bb", JS, "")],
    ] {
        let found = stack(&packs);
        for one in &found {
            assert_eq!(brief(one.diagnostics()), []);
            assert!(one.plugin().is_some(), "both targets run their module");
        }
    }
}

#[test]
fn within_one_target_the_later_twin_is_skipped_on_either_side() {
    let found = stack(&[
        twin("a", JS, ""),
        client("bb"),
        twin("ccc", JS, ""),
        client("dddd"),
    ]);
    let runs: Vec<bool> = found.iter().map(|d| d.plugin().is_some()).collect();
    assert_eq!(runs, [true, true, false, false]);
    for later in &found[2..] {
        assert_eq!(
            brief(later.diagnostics()),
            [row("script/plugin_module_exists", "warning", "modules/0")]
        );
    }
}
