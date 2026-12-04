//! The findings of material reduction recipes.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

#[test]
fn ten_outputs_are_too_many_for_a_material_reduction() {
    let rejected = rejected("material_reduction_10_outputs.json", &cx());
    let finding = one(
        &rejected.diagnostics,
        "Material Reduction Recipe: {} has too many outputs, the max is {}.",
        Severity::Error,
    );
    assert_eq!(args(finding), ["demo:ten_outputs", "9"]);
}

#[test]
fn a_material_reduction_input_with_a_count_is_an_invalid_input_item() {
    let diagnostics = rejects(
        &payload(
            "material_reduction",
            r#""tags": "material_reducer", "input": {"item": "minecraft:stone", "count": 2}, "output": []"#,
        ),
        &cx(),
    );
    one(
        &diagnostics,
        "Material Reduction Recipe: {} has an invalid input item",
        Severity::Error,
    );
}

#[test]
fn a_material_reduction_output_that_is_a_tag_is_an_invalid_output_item() {
    let diagnostics = rejects(
        &payload(
            "material_reduction",
            r#""tags": "material_reducer", "input": "minecraft:stone", "output": [{"tag": "x"}]"#,
        ),
        &cx(),
    );
    one(
        &diagnostics,
        "Material Reduction Recipe: {} has an invalid output item",
        Severity::Error,
    );
}
