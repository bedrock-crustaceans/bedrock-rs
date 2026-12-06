//! The automatic content-upgrade pass ([`Chunk::upgrade_content`], driven by [`Level::chunk`]
//! and [`Level::chunks`] whenever a provider is attached) against a real fixture. The in-crate
//! unit tests in `level_chunk.rs` run the same pass on synthetic data (legacy and numeric
//! resolution, `NoEntry` and `Malformed` handling, the neighbour pass); what only a real
//! fixture can pin is that the no-provider path leaves a chunk untouched, that an attached
//! provider's pass touches only the entries it claims, that its result persists through
//! `Level::put_chunk`, and that the neighbour pass runs through a real `Level`.

use crate::common as support;

use bedrock_level::level::Level;
use bedrock_level::level_chunk::{Chunk, Terrain};
use bedrock_level::provider::{
    ContentProvider, ContextResolution, RelativeOffset, StateUpgrade, VersionedBlockDef,
};
use bedrock_level::subchunk::{BlockDef, PaletteEntry};
use bedrock_level::types::ChunkPosition;
use bedrock_shared::world::dimension::Dimension;

/// A fixture with paletted subchunks (so its entries are `PaletteEntry::Modern`, not the
/// pre-flattening forms the unit tests already cover) -- any such fixture does, this just
/// picks the first one `support::fixtures()` lists.
fn paletted_fixture() -> support::Fixture {
    support::fixtures()
        .into_iter()
        .find(|f| f.capabilities.paletted)
        .expect("at least one fixture has paletted subchunks")
}

/// Claims exactly one block name (`minecraft:air`), bumping it straight to whatever
/// `target` it is asked for with no rule applied -- the same degenerate "confirm and
/// restamp" shape `bedrock_vanilla_data::VanillaContent` uses for `source == target`,
/// stated here as a fixed rule instead so the test does not depend on that crate. Every
/// other name is `NoEntry`, unchanged.
///
/// Also resolves a pre-flattening air entry to the modern name (`{name, val}`'s `name` is
/// already `"minecraft:air"` on every era this format has ever used it under, and the
/// classic numeric id for air is `0`), so this provider gives the same outcome for air no
/// matter which era wrote the fixture chunk under test -- a fixture's palette entries can
/// be `PaletteEntry::Legacy`/`PaletteEntry::Numeric` even under the "paletted" capability
/// flag, since that flag describes the subchunk's on-disk *layout*, not whether flattening
/// had happened yet.
struct AirBumpProvider;

fn air_stub() -> BlockDef {
    BlockDef {
        name: "minecraft:air".to_string(),
        version: None,
        states: indexmap::IndexMap::default(),
    }
}

impl ContentProvider for AirBumpProvider {
    fn legacy_block_state(&self, name: &str, _val: i16) -> Option<VersionedBlockDef> {
        (name == "minecraft:air").then(|| VersionedBlockDef {
            block: air_stub(),
            version: 1,
        })
    }

    fn numeric_block_state(&self, id: u8, _data: u8) -> Option<VersionedBlockDef> {
        (id == 0).then(|| VersionedBlockDef {
            block: air_stub(),
            version: 1,
        })
    }

    fn upgrade_block_state(&self, state: BlockDef, _source: i32, target: i32) -> StateUpgrade {
        if state.name == "minecraft:air" {
            StateUpgrade::Upgraded(VersionedBlockDef {
                block: state,
                version: target,
            })
        } else {
            StateUpgrade::NoEntry(state)
        }
    }

    fn biome_name(&self, _id: i32) -> Option<&str> {
        None
    }
}

/// Every layer-0/layer-1 palette entry across every subchunk of `chunk`, as
/// `(subchunk index, layer index, entry)` triples -- the same granularity
/// `EntryLocation` reports at, used here to line two decodes of the same chunk up
/// entry-for-entry.
fn palette_entries(chunk: &Chunk) -> Vec<(i8, usize, PaletteEntry)> {
    let mut out = Vec::new();
    let Terrain::SubChunks(subchunks) = chunk.terrain() else {
        return out;
    };
    for (&index, subchunk) in subchunks {
        let mut layer_index = 0usize;
        while let Some(layer) = subchunk.get_layer(layer_index) {
            for entry in layer.palette() {
                out.push((index, layer_index, entry.clone()));
            }
            layer_index += 1;
        }
    }
    out
}

/// The first chunk position in `dimension` whose decoded terrain carries at least one
/// `minecraft:air` palette entry -- not just the first position the level's scan happens
/// to list, which can as easily be an administrative stub (a `digp`/finalized-state-only
/// chunk with no terrain at all) as a real one. Every test in this file needs a chunk with
/// actual paletted content to say anything about the pass at all.
fn chunk_position_with_air(level: &Level, dimension: Dimension) -> ChunkPosition {
    for position in level.chunk_positions(dimension) {
        let Some(chunk) = level.chunk(dimension, position).expect("chunk read") else {
            continue;
        };
        if palette_entries(&chunk)
            .iter()
            .any(|(_, _, entry)| entry.name() == Some("minecraft:air"))
        {
            return position;
        }
    }
    panic!("no chunk in {dimension:?} has a minecraft:air palette entry");
}

/// The first dimension `level` lists.
fn first_dimension(level: &Level) -> Dimension {
    level
        .dimensions()
        .first()
        .copied()
        .expect("fixture has at least one dimension")
}

/// The same chunk of the paletted fixture read through a `Level` with no provider and through
/// one with `AirBumpProvider`, and the version the second one writes.
struct PlainAndUpgraded {
    plain: Chunk,
    upgraded: Chunk,
    target: i32,
}

fn plain_and_upgraded_air_chunk() -> PlainAndUpgraded {
    let fixture = paletted_fixture();
    let (_plain_tmp, plain_level) = support::open_fixture_level(&fixture);
    let (_upgraded_tmp, upgraded_level) = support::open_fixture_level(&fixture);
    let upgraded_level = upgraded_level.with_provider(AirBumpProvider);

    let dimension = first_dimension(&plain_level);
    let position = chunk_position_with_air(&plain_level, dimension);
    let read = |level: &Level| {
        level
            .chunk(dimension, position)
            .expect("chunk read")
            .expect("chunk present")
    };
    PlainAndUpgraded {
        plain: read(&plain_level),
        upgraded: read(&upgraded_level),
        target: upgraded_level.block_state_write_target(),
    }
}

/// A chunk read through a `Level` with no provider attached decodes as it always did, and
/// carries no upgrade report at all.
#[test]
fn no_provider_leaves_a_chunk_untouched() {
    let (_tmp, level) = support::open_fixture_level(&paletted_fixture());
    let dimension = first_dimension(&level);
    let position = chunk_position_with_air(&level, dimension);

    let chunk = level
        .chunk(dimension, position)
        .expect("chunk read")
        .expect("chunk present");

    assert!(chunk.content_upgrade().is_none());
    assert_eq!(chunk.achieved_block_state_version(), None);
}

/// A provider attached via `Level::with_provider` runs automatically on every `Level::chunk`
/// read, and every `minecraft:air` entry it claims is restamped to the pass's target.
#[test]
fn a_provider_restamps_every_air_entry_to_the_write_target() {
    let PlainAndUpgraded {
        plain,
        upgraded,
        target,
    } = plain_and_upgraded_air_chunk();

    let mut saw_air = false;
    for ((_, _, plain_entry), (_, _, upgraded_entry)) in palette_entries(&plain)
        .iter()
        .zip(&palette_entries(&upgraded))
    {
        if plain_entry.name() == Some("minecraft:air") {
            saw_air = true;
            let block = upgraded_entry
                .as_block()
                .expect("an air entry stays Modern after the pass");
            assert_eq!(block.version, Some(target));
            assert_eq!(block.name, "minecraft:air");
        }
    }
    assert!(
        saw_air,
        "fixture chunk is expected to contain at least one minecraft:air palette entry"
    );
}

/// The pass adds and removes no palette entries, and every entry the provider does not claim
/// is identical to the same chunk decoded with no provider at all.
#[test]
fn a_provider_leaves_the_entries_it_does_not_claim_unchanged() {
    let PlainAndUpgraded {
        plain, upgraded, ..
    } = plain_and_upgraded_air_chunk();

    let plain_entries = palette_entries(&plain);
    let upgraded_entries = palette_entries(&upgraded);
    assert_eq!(
        plain_entries.len(),
        upgraded_entries.len(),
        "the pass must not add or remove palette entries, only convert their content"
    );
    for ((subchunk, layer, plain_entry), (_, _, upgraded_entry)) in
        plain_entries.iter().zip(&upgraded_entries)
    {
        if plain_entry.name() != Some("minecraft:air") {
            assert_eq!(
                plain_entry, upgraded_entry,
                "subchunk {subchunk} layer {layer}: an entry the provider does not claim \
                 must be unchanged"
            );
        }
    }
}

/// The chunk-wide achieved version is the minimum over every visited entry, so it cannot
/// exceed the target the (mostly unclaimed) entries were even asked to reach.
#[test]
fn the_achieved_block_state_version_never_exceeds_the_write_target() {
    let PlainAndUpgraded {
        upgraded, target, ..
    } = plain_and_upgraded_air_chunk();

    let report = upgraded
        .content_upgrade()
        .expect("a provider is attached, so the pass ran");
    let achieved = report
        .achieved_block_state_version()
        .expect("at least one entry was visited");
    assert!(achieved <= target);
}

/// Editing nothing and writing an upgraded chunk back through `Level::put_chunk` persists
/// the upgraded palette: reopening without a provider sees the restamped `minecraft:air`
/// entries the first `Level::chunk` call produced.
#[test]
fn put_chunk_after_upgrade_persists_the_upgraded_palette() {
    let tmp = support::unpack_fixture(&paletted_fixture());

    let dimension;
    let position;
    let target;
    {
        let mut level = Level::open_rw(support::world_dir(&tmp))
            .expect("Level::open_rw")
            .with_provider(AirBumpProvider);

        dimension = first_dimension(&level);
        position = chunk_position_with_air(&level, dimension);
        target = level.block_state_write_target();

        let chunk = level
            .chunk(dimension, position)
            .expect("chunk read")
            .expect("chunk present");
        assert!(chunk.content_upgrade().is_some());

        let _report = level
            .put_chunk(dimension, position, &chunk)
            .expect("put_chunk");
    }

    // Reopen with no provider at all -- what comes back must be what was actually
    // written, not another live run of the pass.
    let level = Level::open(support::world_dir(&tmp)).expect("reopen");
    let chunk = level
        .chunk(dimension, position)
        .expect("chunk read")
        .expect("chunk present");
    assert!(chunk.content_upgrade().is_none());

    let entries = palette_entries(&chunk);
    let air_entries: Vec<_> = entries
        .iter()
        .filter(|(_, _, entry)| entry.name() == Some("minecraft:air"))
        .collect();
    assert!(
        !air_entries.is_empty(),
        "fixture chunk is expected to contain at least one minecraft:air palette entry"
    );
    for (_, _, entry) in air_entries {
        let block = entry.as_block().expect("air entry stays Modern");
        assert_eq!(block.version, Some(target));
    }
}

/// A provider that flags one block and resolves it from a same-chunk neighbour, for the full
/// `Level`-driven pass rather than the unit-level `Chunk::upgrade_content` call; which
/// position gets which outcome is pinned against synthetic data by the unit tests in
/// `level_chunk.rs`, which can set up a controlled neighbour arrangement.
struct NeighbourFlaggingProvider;

impl ContentProvider for NeighbourFlaggingProvider {
    /// A generic pass-through rather than an air-specific rule: a real legacy `{name,
    /// val}` entry's `name` is already the modern identifier (true across the whole
    /// corpus), so carrying it straight into `Modern` with empty `states` is enough to let
    /// `needs_neighbours`'s name check below see `"minecraft:air"` regardless of which era
    /// wrote this fixture chunk.
    fn legacy_block_state(&self, name: &str, _val: i16) -> Option<VersionedBlockDef> {
        Some(VersionedBlockDef {
            block: BlockDef {
                name: name.to_string(),
                version: None,
                states: indexmap::IndexMap::default(),
            },
            version: 1,
        })
    }

    fn numeric_block_state(&self, _id: u8, _data: u8) -> Option<VersionedBlockDef> {
        None
    }

    fn upgrade_block_state(&self, state: BlockDef, _source: i32, target: i32) -> StateUpgrade {
        StateUpgrade::Upgraded(VersionedBlockDef {
            block: state,
            version: target,
        })
    }

    fn needs_neighbours(&self, state: &BlockDef) -> bool {
        state.name == "minecraft:air"
    }

    fn resolve_with_neighbours<'n>(
        &self,
        state: BlockDef,
        neighbour: &mut dyn FnMut(RelativeOffset) -> Option<&'n BlockDef>,
    ) -> ContextResolution {
        match neighbour(RelativeOffset::new(0, 1, 0)) {
            Some(_) => ContextResolution::Resolved(state),
            None => ContextResolution::NoEntry(state),
        }
    }

    fn biome_name(&self, _id: i32) -> Option<&str> {
        None
    }
}

/// Every `minecraft:air` position is flagged and revisited, so the neighbour pass reports
/// something for it; air is common enough that at least one has a same-chunk block above it.
#[test]
fn neighbour_pass_reports_resolutions_through_a_real_level() {
    let (_tmp, level) = support::open_fixture_level(&paletted_fixture());
    let level = level.with_provider(NeighbourFlaggingProvider);
    let dimension = first_dimension(&level);
    let position = chunk_position_with_air(&level, dimension);

    let chunk = level
        .chunk(dimension, position)
        .expect("chunk read")
        .expect("chunk present");
    let report = chunk
        .content_upgrade()
        .expect("a provider is attached, so the pass ran");

    assert!(report.neighbour_resolutions().next().is_some());
}
