//! The probe over documents of the newest format.
//!
//! The invariant, for every document type with a writer: for any text `T`, if the load of `T`
//! yields a document, then `to_json` of it is `Ok(W)`, the load of `W` yields a document
//! without an error (but one the load of `T` gave at the same place: an entry `blocks.json`
//! refuses and keeps as written), and `to_json` of that is `W` again; and every difference between `T` and
//! `W` that changes a value (a number clamped, a member dropped, a type changed) has a finding
//! at that place in the load of `T`.
//!
//! One test per document type (the list of `common/document_types.rs`, which `non_finite`
//! walks with unknown members; this probe walks the members the documents HAVE). Each test
//! takes the type's small document and, when `BEDROCK_ADDON_CORPUS` is set, a sample of the
//! vanilla files of the family, and replaces one value at a time:
//!
//! * every **number** by each of `probe::NUMBERS` (`0.5` only where an integer stood);
//! * every **string** and **bool** by the number `7`, and every **object** or **array** below
//!   the root by `7` (the wrong-shape probes): at every place of a small document, once per
//!   distinct member name of the family in the corpus files.
//!
//! For each text one of these must hold, or the type's test fails:
//!
//! * **refused**: the load yields no document;
//! * **held**: the written text holds the replacement at the replaced place, as the value it
//!   spells (a number as its number, whatever the token; a float member holds it as the
//!   nearest `f32`);
//! * **absent**: for the families of `probe::NULL_IS_ABSENT` alone, the replacement is `null` in
//!   an object, and the written object has no such member (a JSON `null` spells absence: `Option` members read it so by the rule of the
//!   strict wrappers);
//! * **said**: a finding the unchanged document does not have (the same code, text and path)
//!   is at the replaced place, or one it does not have (by code and path) is at an enclosing
//!   member (which it drops or rejects) or below
//!   the place (the member of the long form that a short form stands for), or a finding is
//!   at an enclosing member the written text does not have (dropped whole, as it says). A
//!   finding at the place or below it alone is "said" only where the written text loses
//!   nothing BESIDE the member that the unchanged document's written text holds (a
//!   component that goes whole for one member is told at the component; an element of a list
//!   is told of as its list is);
//! * **held elsewhere**: the written text holds the replacement at a place the unchanged
//!   document's written text has no such value (an upgrade step moved the member);
//! * **not written, as the load says**: for the families of `probe::TOLD_NOT_WRITTEN` alone, each
//!   with its reason in the table (a component-based item whose every component the load
//!   dropped); and **exempt**, the places of `probe::EXEMPT`, each with its reason.
//!
//! # The sizes
//!
//! The small documents are probed in full. Of the corpus, each family takes at most
//! `vanilla_files::FILES` files (evenly spaced over the sorted list), at most
//! `probe::NUMBERS_PER_FILE` numbers of a file, at most `probe::PER_SIGNATURE` places of one
//! signature (the last two member names of the path) and at most `probe::BUDGET` bytes of probe
//! text over the family, so that a family's test stays within about two minutes in the dev
//! profile. `writable:` lines (shown with `--show-output`) give the counts, with the places the
//! caps left out.

use bedrock_addon::load::LoadContext;
use bedrock_addon::pack::PackType;
use bedrock_addon::storage::PackPath;

use crate::common::document_types::{beta, client, ddui, pack, poi};
use crate::writable::places::{Outcome, content_in, outcome};

mod documents_of_the_probe;
mod probe;
mod vanilla_files;

use probe::audit;

/// One test per document type read through `Content::parse` (the hand-written places of the
/// list are `non_finite`'s).
macro_rules! families {
    ($( $test:ident: $type:ty, $path:literal $(in $cx:expr)?, $document:expr $(, [$($more:expr),* $(,)?])?; )*) => {
        $(
            #[test]
            fn $test() {
                #[allow(unused_variables, reason = "most families read in a detached context")]
                let cx = LoadContext::detached();
                $(let cx = $cx;)?
                let mut vanilla = cx.clone();
                vanilla.is_base_game_pack = true;
                vanilla.is_trusted_pack = true;
                audit(
                    stringify!($test),
                    $path,
                    &|path, text| content_in::<$type>(path, text, &cx),
                    &|path, text| content_in::<$type>(path, text, &vanilla),
                    $document,
                );
            }
        )*
    };
}

document_types!(families);

/// The saved pack settings have an entry of their own (`SavedSettings::parse`).
#[test]
fn pack_settings() {
    use bedrock_addon::pack::settings::SavedSettings;
    let read = |_: &PackPath, text: &str| -> Outcome {
        outcome(SavedSettings::parse(text.as_bytes()), |value| {
            value.to_json().map_err(|error| format!("{error:?}"))
        })
    };
    audit(
        "pack_settings",
        "pack_settings.json",
        &read,
        &read,
        r#"{"format_version": "1.21.100", "minecraft:pack_settings": {"settings": [{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "values": {"banana:slider": 2.5}}]}}"#,
    );
}
