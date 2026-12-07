//! Vanilla's catalogues as the game ships them, MCB-encoded, on a vanilla stack. The decoded
//! twin of the 1.26.50 one is read alone in the family's tests.

use bedrock_addon::load::LoadOptions;
use bedrock_addon::version::FormatVersion;

use super::super::common::*;
use bedrock_addon::pack::PackOrigin;

use super::super::stacks::{Spec, addon, stack_of, vanilla};

/// The decoded twin of the MCB original.
fn decoded() -> String {
    fixture("vanilla_1_26_50/crafting_item_catalog.decoded.json")
}

/// The MCB originals, the files the game ships (1.21.60, 1.26.40, 1.26.50, the drop 4 pack's
/// 1.26.40 and the 1.26.70 pair, whose headers are 1.26.50), each load on a vanilla stack
/// without a finding; the 1.26.50 one is the decoded fixture.
#[test]
fn the_mcb_originals_load_on_a_vanilla_stack_without_a_finding() {
    for (name, version) in [
        ("vanilla", FormatVersion::new(1, 21, 60)),
        ("vanilla_1.26.40", FormatVersion::new(1, 26, 40)),
        ("vanilla_1.26.50", FormatVersion::new(1, 26, 50)),
        ("experimental_y_2026_drop_4", FormatVersion::new(1, 26, 40)),
        ("vanilla_1.26.70", FormatVersion::new(1, 26, 50)),
        ("music_features", FormatVersion::new(1, 26, 50)),
    ] {
        let bytes = std::fs::read(format!(
            "{}/mcb/{name}_crafting_item_catalog.mcb",
            fixtures().display()
        ))
        .unwrap();
        assert_eq!(&bytes[..4], b"\x7fMCB", "{name}");
        // The pack's name seeds its UUID: a short one (the vanilla slice keeps the vanilla UUID).
        // The drop 4 pack and `music_features` add to vanilla's catalogue: each is stacked on the
        // vanilla one of its time, as in the game.
        let mut packs = Vec::new();
        if matches!(name, "experimental_y_2026_drop_4" | "music_features") {
            let base_name = if name == "music_features" {
                "vanilla_1.26.70"
            } else {
                "vanilla_1.26.50"
            };
            let base = std::fs::read(format!(
                "{}/mcb/{base_name}_crafting_item_catalog.mcb",
                fixtures().display()
            ))
            .unwrap();
            packs.push(vanilla("vanilla").file(PATH, base));
            // The pack is a game pack of its own UUID.
            packs.push(
                Spec {
                    origin: PackOrigin::Package,
                    ..addon("drop4")
                }
                .file(PATH, bytes),
            );
        } else {
            packs.push(vanilla("vanilla").file(PATH, bytes));
        }
        let stack = stack_of(&packs, LoadOptions::default());
        let merged = stack.crafting_catalog();
        let layers = merged.layers();
        assert_eq!(layers.len(), packs.len(), "{name}");
        for layer in layers {
            assert!(
                layer.diagnostics().is_empty(),
                "{name}: {:#?}",
                layer.diagnostics()
            );
        }
        // The pack's own layer (the other one is the 1.26.50 base under the drop 4 pack).
        let layer = layers
            .iter()
            .find(|layer| layer.version().written == Some(version))
            .unwrap_or_else(|| panic!("{name}: no layer at {version}"));
        // The link pass: the drop 4 catalogue places the experiment's own items (that pack's
        // `items/` defines them; it has no `blocks/`), which the game registers in 1.26.60,
        // so nothing is told.
        let referenced: Vec<String> = stack
            .report()
            .iter()
            .map(|d| match d.detail.as_deref() {
                Some(bedrock_addon::diagnostic::DiagnosticDetail::Reference { id, .. })
                    if d.code.id() == "crafting_catalog/missing_item" =>
                {
                    id.clone()
                }
                _ => format!("{} {}", d.code.id(), d.code),
            })
            .collect();
        assert_eq!(referenced, Vec::<String>::new(), "{name}");
        if name == "vanilla_1.26.50" {
            assert_eq!(layer.value(), loads(&decoded()).value());
        }
    }
}
