//! The finding builders of the fixed-path files (the menu texts, the fonts and the UI images'
//! side files): a finding about a file as a whole, and the codes their readers raise.

use super::{Code, CodeDef, Diagnostic, Phase, Severity, codes};
use crate::pack_identity::{PackPath, PackRef};

/// A finding about the file `path` of `pack` as a whole.
pub fn file_finding(code: Code, severity: Severity, pack: &PackRef, path: &PackPath) -> Diagnostic {
    let mut finding = Diagnostic::error(code)
        .severity(severity)
        .phase(Phase::Validate);
    finding.location.pack = Some(pack.clone());
    finding.location.path = Some(path.clone());
    finding
}

/// `InvalidValue` without a vanilla text (a finding of the crate's own).
pub fn invalid() -> Code {
    Code::from(&codes::INVALID_VALUE)
}

/// The code of a syntax finding whose line is the reader's message: [`codes::SYNTAX`] with the
/// message, or [`codes::MALFORMED_INPUT`] ("malformed input") when the message is empty, as
/// the legacy `MalformedInput` without a text renders them.
pub fn syntax(message: impl Into<String>) -> Code {
    let message = message.into();
    if message.is_empty() {
        Code::from(&codes::MALFORMED_INPUT)
    } else {
        codes::SYNTAX.with([message])
    }
}

/// The code of a finding of a syntax `fault`: [`codes::EMPTY_DOCUMENT`] where a `blank` text
/// (empty or white space only) ended, else [`syntax`] with the fault's words.
#[must_use]
pub fn fault_code(fault: &bedrock_addon_json::parse::Fault, blank: bool) -> Code {
    if blank && fault.is_end_of_input() {
        Code::from(&codes::EMPTY_DOCUMENT)
    } else {
        syntax(fault.kind.to_string())
    }
}

/// The code of a site that holds the game's sentence as a text (a rule's place that may or
/// may not carry one): `worded` with the sentence, `plain` without one.
// a bridge until the sites hold their own definitions
pub fn worded(plain: &'static CodeDef<0>, worded: &'static CodeDef<1>, text: Option<&str>) -> Code {
    match text {
        Some(text) => worded.with([text.to_owned()]),
        None => Code::from(plain),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::{Location, sentence};
    use bedrock_addon_json::JsonPath;

    /// A pin of `file_finding`, built by hand the long way (`Diagnostic::new`): the helper is
    /// written over the builder, and must give exactly this.
    #[test]
    fn the_fixed_path_file_findings() {
        let pack = PackRef::app_data();
        let path = PackPath::from_static("font/glyph_E0.json");
        let code = || Code::from(&codes::INVALID_VALUE);
        for severity in [Severity::Info, Severity::Warning, Severity::Error] {
            let found = file_finding(code(), severity, &pack, &path);
            let long = Diagnostic::new(
                code(),
                severity,
                Phase::Validate,
                Location::new(
                    Some(pack.clone()),
                    Some(path.clone()),
                    JsonPath::new(),
                    None,
                ),
            );
            assert_eq!(found, long);
            assert_eq!(found.kept, long.kept, "kept");
            assert_eq!(found.detail, long.detail, "detail");
        }
    }

    /// A site holding the game's sentence as a text gives the worded definition with
    /// the sentence, and the plain one without a sentence.
    #[test]
    fn a_held_text_picks_the_worded_definition() {
        let text = sentence("no block named {}", &["a:b".to_owned()]);
        let held = worded(
            &codes::INVALID_VALUE,
            &codes::INVALID_VALUE_WORDED,
            Some(&text),
        );
        assert!(held.is(&codes::INVALID_VALUE_WORDED));
        assert_eq!(held.args(), ["no block named a:b"]);
        let plain = worded(&codes::INVALID_VALUE, &codes::INVALID_VALUE_WORDED, None);
        assert!(plain.is(&codes::INVALID_VALUE));
    }
}
