//! The client network form of a block: what the server sends in the start-game block
//! properties.

#![cfg(feature = "nbt")]

use crate::common::{context, loads, modern, molang, newest};

/// The block: base components only.
const RUBY: &str = r#"{
  "format_version": "1.26.70",
  "minecraft:block": {
    "description": {
      "identifier": "demo:ruby_block",
      "menu_category": { "category": "construction", "group": "minecraft:itemGroup.name.ore" }
    },
    "components": {
      "minecraft:destructible_by_mining": { "base_time_to_destroy": 3 },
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
                    compound(vec![("value", Value::Float(3.0))]),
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

/// The mining time is sent as `value`, and each item-specific speed as `{item, destroy_speed}`
/// with the item as the game saves its descriptor: a name as `{Name, Aux}`, a tag query as
/// `{Tags, MolangVersion}`, an item tag as `{ItemTag}`.
#[test]
fn the_mining_time_and_its_item_speeds_are_sent_as_the_client_reads_them() {
    use nbtx::{Compound, Value, ValueList};

    let text = newest(
        r#""minecraft:destructible_by_mining": {"base_time_to_destroy": 3, "item_specific_speeds": [
            {"item": "minecraft:diamond_pickaxe", "destroy_speed": 0.5},
            {"item": {"tags": "q.any_tag('minecraft:is_pickaxe')"}, "destroy_speed": 1.5},
            {"item": {"item_tag": "demo:hammers"}, "destroy_speed": 2}
        ]}"#,
    );
    let block = loads(&text, &molang(context()));
    let compound = |entries: Vec<(&str, Value)>| {
        let mut c = Compound::default();
        for (key, value) in entries {
            c.insert(key.into(), value);
        }
        c
    };
    let speed = |item: Vec<(&str, Value)>, speed: f32| {
        compound(vec![
            ("item", Value::Compound(compound(item))),
            ("destroy_speed", Value::Float(speed)),
        ])
    };
    let expected = Value::Compound(compound(vec![
        ("value", Value::Float(3.0)),
        (
            "item_specific_speeds",
            Value::List(ValueList::Compound(vec![
                speed(
                    vec![
                        ("Name", Value::String("minecraft:diamond_pickaxe".into())),
                        ("Aux", Value::Short(0)),
                    ],
                    0.5,
                ),
                speed(
                    vec![
                        (
                            "Tags",
                            Value::String("q.any_tag('minecraft:is_pickaxe')".into()),
                        ),
                        ("MolangVersion", Value::Short(13)),
                    ],
                    1.5,
                ),
                speed(vec![("ItemTag", Value::String("demo:hammers".into()))], 2.0),
            ])),
        ),
    ]));
    let get = |compound: &Compound, key: &str| {
        compound
            .iter()
            .find(|(name, _)| name.as_slice() == key.as_bytes())
            .map(|(_, value)| value.clone())
    };
    let Value::Compound(root) = block.to_network_nbt() else {
        panic!("the network form is a compound")
    };
    let Some(Value::Compound(components)) = get(&root, "components") else {
        panic!("no components: {root:?}")
    };
    assert_eq!(
        get(&components, "minecraft:destructible_by_mining"),
        Some(expected)
    );
}
