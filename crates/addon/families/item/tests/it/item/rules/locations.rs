//! Every finding of a loaded or a rejected item is in the item's pack and file, and the places
//! the upgrade records stay for the link pass.

use bedrock_addon_json::JsonPath;
use bedrock_addon_test_support::assert_located;

use crate::item::common::{allowlisted, item, loads, rejects};

const PATH: &str = "items/test.json";

/// A 1.16.100 item whose first repair entry is no entry: the step drops it.
fn first_repair_entry_dropped() -> String {
    item(
        "1.16.100",
        "minecraft:x",
        r#""minecraft:repairable": {"repair_items": [5, {"items": ["minecraft:stick"], "repair_amount": 5}]}"#,
    )
}

#[test]
fn item_findings_carry_the_file_and_pack() {
    let kept = item(
        "1.16.100",
        "minecraft:x",
        r#""minecraft:food": {"saturation_modifier": "weird"}"#,
    );
    assert_located(loads(&kept, &allowlisted()).diagnostics().iter(), PATH);
    assert_located(
        rejects(&first_repair_entry_dropped(), &allowlisted()).iter(),
        PATH,
    );
    assert_located(rejects("{", &allowlisted()).iter(), PATH);
}

#[test]
fn item_places_stay_after_the_findings_are_located() {
    let diagnostics = rejects(&first_repair_entry_dropped(), &allowlisted());
    let list = JsonPath::new().with(&[
        "minecraft:item",
        "components",
        "minecraft:repairable",
        "repair_items",
    ]);
    // The entry the item holds first is the file's second.
    assert_eq!(diagnostics.place_of(&list.index(0)), list.index(1));
}
