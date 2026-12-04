//! The client network form of a block: what the server sends in the start-game block
//! properties.

#![cfg(feature = "nbt")]

use crate::common::{context, loads, modern, molang};

/// The block: base components only.
const RUBY: &str = r#"{
  "format_version": "1.26.20",
  "minecraft:block": {
    "description": {
      "identifier": "demo:ruby_block",
      "menu_category": { "category": "construction", "group": "minecraft:itemGroup.name.ore" }
    },
    "components": {
      "minecraft:destructible_by_mining": { "seconds_to_destroy": 3 },
      "minecraft:friction": 0.4,
      "minecraft:light_emission": 4
    }
  }
}"#;

#[test]
fn the_network_nbt_has_the_client_s_shape() {
    use nbtx::{Compound, Value, ValueList};

    let block = loads(RUBY, &context());
    let compound = |entries: Vec<(&str, Value)>| {
        let mut c = Compound::default();
        for (key, value) in entries {
            c.insert(key.into(), value);
        }
        Value::Compound(c)
    };
    let expected = compound(vec![
        (
            "components",
            compound(vec![
                (
                    "minecraft:destructible_by_mining",
                    compound(vec![("seconds_to_destroy", Value::Float(3.0))]),
                ),
                (
                    "minecraft:friction",
                    compound(vec![("value", Value::Float(0.4))]),
                ),
                (
                    "minecraft:light_emission",
                    compound(vec![("value", Value::Int(4))]),
                ),
            ]),
        ),
        (
            "menu_category",
            compound(vec![
                ("category", Value::String("construction".into())),
                (
                    "group",
                    Value::String("minecraft:itemGroup.name.ore".into()),
                ),
                ("is_hidden_in_commands", Value::Byte(0)),
            ]),
        ),
        ("permutations", Value::List(ValueList::Compound(Vec::new()))),
        ("properties", Value::List(ValueList::Compound(Vec::new()))),
        ("molangVersion", Value::Int(13)),
        (
            "vanillaBlockData",
            compound(vec![("block_id", Value::Int(0))]),
        ),
    ]);
    assert_eq!(block.to_network_nbt(), expected);
}

/// The network form's `molangVersion` is the version of the first permutation condition.
#[test]
fn the_network_molang_version_is_the_condition_s() {
    let text = modern(
        r#"{"description": {"identifier": "demo:x", "states": {"demo:lit": [false, true]}}, "components": {},
        "permutations": [{"condition": {"expression": "q.block_state('demo:lit') && 1 || 0", "version": 5}, "components": {}}]}"#,
    );
    let block = loads(&text, &molang(context()));
    {
        let nbt = block.to_network_nbt();
        let nbtx::Value::Compound(root) = nbt else {
            panic!()
        };
        let version = root
            .iter()
            .find(|(key, _)| key.as_slice() == b"molangVersion")
            .map(|(_, v)| v);
        assert_eq!(version, Some(&nbtx::Value::Int(5)));
    }
}
