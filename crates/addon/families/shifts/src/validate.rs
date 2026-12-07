//! The rules on a loaded shifts file.

use super::ShiftsFile;
use super::codes;
use bedrock_addon_core::diagnostic::{Code, Diagnostic, Phase};
use bedrock_addon_core::id::syntax::{has_namespace, split_namespace};
use bedrock_addon_core::versioning::ValidateCx;

/// The namespace only the base game's packs declare collections in, compared without case.
const BASE_GAME_NAMESPACE: &str = "minecraft";

/// The namespace rule on a collection name: `None` when `name` passes, else the constraint's
/// code. The game's `NamespaceConstraint` asks for a namespace, a `:` and a name, the namespace
/// ending at the first `:`; a user pack's collection (`disallowMinecraft`, context area 1) may
/// not be in the `minecraft` namespace in any case, a base-game pack's (area 2) may.
pub(crate) fn namespace_code(name: &str, base_game: bool) -> Option<Code> {
    if !has_namespace(name) {
        return Some(Code::from(&codes::NEEDS_NAMESPACE));
    }
    let disallowed = !base_game
        && split_namespace(name)
            .is_some_and(|(namespace, _)| namespace.eq_ignore_ascii_case(BASE_GAME_NAMESPACE));
    // The game formats the namespace as written.
    disallowed.then(|| {
        let written = split_namespace(name).map_or("", |(namespace, _)| namespace);
        codes::INVALID_NAMESPACE.with([written])
    })
}

/// The rules on the loaded file. An error rejects it.
pub(crate) fn validate(file: &ShiftsFile, cx: &mut ValidateCx<'_>) {
    let base_game = cx.load.is_base_game_pack;
    for (index, entry) in file.collections.iter().enumerate() {
        if let Some(code) = namespace_code(&entry.collection, base_game) {
            let at = cx.at.child("collections").index(index).child("collection");
            cx.diagnostics
                .push(Diagnostic::error(code).at(at).phase(Phase::Validate));
        }
    }
}
