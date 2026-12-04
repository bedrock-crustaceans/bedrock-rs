//! The structure a `structure_template_feature` places, and its ground level against the
//! structure's height.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::StackSet;

use super::super::common::hosted;
use super::common::{finding, said, said_of, unresolved_info};
use super::feature::{all_loaded, feature};

fn template(name: &str, more: &str) -> String {
    feature(
        "1.13.0",
        "structure_template_feature",
        "demo:template",
        &format!(r#", "structure_name": "{name}", "constraints": {{}}{more}"#),
    )
}

/// A world with a structure three blocks high at `structures/demo/tower.mcstructure`, one at
/// `structures/hut.mcstructure`, and the feature `text`.
fn world_with_structures(text: &str, options: LoadOptions) -> StackSet {
    use bedrock_addon::families::structure::Structure;

    use super::super::common::{behavior_pack_of, leak, stacks_of};
    let bytes = |size: [i32; 3]| -> &'static [u8] {
        Box::leak(
            Structure::new(size)
                .to_bytes()
                .expect("a structure encodes")
                .into_boxed_slice(),
        )
    };
    let pack = behavior_pack_of(
        1,
        &[
            ("structures/demo/tower.mcstructure", bytes([1, 3, 1])),
            ("structures/hut.mcstructure", bytes([1, 1, 1])),
            ("features/template.json", leak(text)),
        ],
    );
    let set = stacks_of(vec![pack], Vec::new(), options);
    all_loaded(&set, 1);
    set
}

#[test]
fn the_structure_of_a_template_feature_resolves_by_the_name_structure_load_takes() {
    for name in ["demo:tower", "mystructure:hut"] {
        let set = world_with_structures(&template(name, ""), LoadOptions::default());
        assert_eq!(said(&set.link(), &["structure"]), [], "{name}");
    }
}

#[test]
fn a_host_answers_for_a_structure_of_the_game() {
    let set = world_with_structures(
        &template("minecraft:igloo", ""),
        hosted(&[("structure", "minecraft:igloo")]),
    );
    assert_eq!(said(&set.link(), &["structure"]), []);
}

#[test]
fn a_structure_nothing_has_is_an_information() {
    // A file directly in `structures/` is `mystructure:<name>`, not `<name>` alone.
    for name in ["demo:gone", "hut", "minecraft:igloo"] {
        let set = world_with_structures(&template(name, ""), LoadOptions::default());
        assert_eq!(
            said(&set.link(), &["structure"]),
            [unresolved_info(
                "features/template.json",
                "minecraft:structure_template_feature/structure_name",
                "structure",
                name
            )],
            "{name}"
        );
    }
}

/// A `ground_level` above the height of the structure is clamped to it, with vanilla's warning.
/// Both sides of the bound.
#[test]
fn a_ground_level_above_the_height_of_the_structure_is_a_warning() {
    let found = |level: i32| {
        let text = template("demo:tower", &format!(r#", "ground_level": {level}"#));
        let set = world_with_structures(&text, LoadOptions::default());
        set.link()
            .iter()
            .filter(|finding| finding.code.id() == "core/invalid_value_worded")
            .map(|finding| (said_of(finding), finding.code.to_string()))
            .collect::<Vec<_>>()
    };
    assert_eq!(found(3), []);
    assert_eq!(
        found(4),
        [(
            finding(
                "core/invalid_value_worded",
                Severity::Warning,
                "features/template.json",
                "minecraft:structure_template_feature/ground_level",
                "",
                ""
            ),
            "minecraft:structure_template_feature: ground_level (4) exceeds structure height (3). Clamped to 3."
                .to_owned()
        )]
    );
}
