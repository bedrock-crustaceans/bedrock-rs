//! `minecraft:item` bodies through the item family's reader.

/// The items the game bakes after 1.26.30: each decodes, loads from a base-game pack as an MCB
/// source, and is written back with its payload unchanged. The ones baked at 1.26.70 are parsed by
/// the newest struct and not upgraded; the two at 1.26.50 and the two at 1.26.40 run the steps,
/// an identity on them; the 1.26.30 `trial_key` runs them too. `ice_ball` at 1.26.50 is apart: its
/// step writes the 0 the 1.26.50 format read where the member was left out.
mod baked_items_load {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::load::{DocumentSource, LoadContext};
    use bedrock_addon_core::pack_identity::PackPath;
    use bedrock_addon_core::version::FormatVersion;

    use crate::families::item::Item;
    use crate::json::Value;
    use crate::storage::mcb::to_json_text;

    /// The JSON text of the MCB fixture `name` (`crates/addon/storage/tests/fixtures/mcb/`).
    fn decoded(name: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../storage/tests/fixtures/mcb")
            .join(format!("{name}.json"));
        let bytes = std::fs::read(&path).unwrap();
        to_json_text(&bytes).unwrap()
    }

    fn base_game_mcb() -> LoadContext {
        let mut cx = LoadContext::detached();
        cx.is_base_game_pack = true;
        cx.source = DocumentSource::Mcb;
        cx
    }

    fn payload(text: &str) -> Value {
        let value: Value = crate::json::from_str_jsonc(text).unwrap();
        value.as_object().unwrap()["minecraft:item"].clone()
    }

    #[test]
    fn the_baked_vanilla_items_load_and_write_back_their_payload() {
        for (name, parsed_as) in [
            ("red_shrub_1_26_50", FormatVersion::new(1, 26, 50)),
            ("shelf_mushroom_1_26_50", FormatVersion::new(1, 26, 50)),
            ("ice_crystal_1_26_40", FormatVersion::new(1, 26, 30)),
            ("icicle_1_26_40", FormatVersion::new(1, 26, 30)),
            ("trial_key", FormatVersion::new(1, 26, 30)),
            ("ice_ball_1_26_70", FormatVersion::new(1, 26, 70)),
            ("ice_crystal_1_26_70", FormatVersion::new(1, 26, 70)),
        ] {
            let text = decoded(name);
            let document = Item::parse(
                &PackPath::from_static("items/x.json"),
                text.as_bytes(),
                &base_game_mcb(),
            )
            .unwrap_or_else(|rejected| panic!("{name}: {:#?}", rejected.diagnostics));
            assert!(
                document.diagnostics().is_empty(),
                "{name}: {:#?}",
                document.diagnostics()
            );
            assert_eq!(document.version().parsed_as, parsed_as, "{name}");
            assert_eq!(
                document.version().upgraded,
                parsed_as != FormatVersion::new(1, 26, 70),
                "{name}"
            );
            let written = document.to_json().unwrap();
            assert_eq!(payload(&written), payload(&text), "{name}: {written}");
            assert!(
                written.contains("\"format_version\": \"1.26.70\""),
                "{name}: {written}"
            );
        }
    }

    /// The projectile of the item `name`, written, and whether it was upgraded.
    fn written_projectile(name: &str) -> (Value, bool) {
        let text = decoded(name);
        let document = Item::parse(
            &PackPath::from_static("items/x.json"),
            text.as_bytes(),
            &base_game_mcb(),
        )
        .unwrap_or_else(|rejected| panic!("{name}: {:#?}", rejected.diagnostics));
        let written = document.to_json().unwrap();
        (
            payload(&written)["components"]["minecraft:projectile"].clone(),
            document.version().upgraded,
        )
    }

    /// `ice_ball` baked at 1.26.50 has no `minimum_critical_power` (the 1.26.50 format reads that
    /// as 0, every shot can be critical); written at 1.26.70, where the member left out means -1,
    /// the item states the 0.
    #[test]
    fn a_1_26_50_ice_ball_is_written_with_the_0_it_was_read_with() {
        let (projectile, upgraded) = written_projectile("ice_ball_1_26_50");
        assert!(upgraded);
        assert_eq!(projectile["minimum_critical_power"], Value::from(0.0));
    }

    /// `wind_charge` baked at 1.26.70 states the 0 its 1.26.30 twin left out: it keeps its
    /// critical hits, and is read as it is. It is not a row of the loop above because that loop
    /// requires the written payload to equal the baked one, and the baked `minecraft:cooldown`
    /// leaves out its `type`, which the writer states as its default `use`: the item is written
    /// the way every typed default is, so the two payloads differ by that member alone.
    #[test]
    fn a_1_26_70_wind_charge_keeps_its_stated_0() {
        let (projectile, upgraded) = written_projectile("wind_charge_1_26_70");
        assert!(!upgraded);
        assert_eq!(projectile["minimum_critical_power"], Value::from(0.0));
    }
}
