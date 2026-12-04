//! A finding's content-log line: its shape (segment order and separators), the severity, the
//! pack and file before the JSON path, and what a detail or a note adds to it.

use bedrock_addon_core::diagnostic::{
    Code, Diagnostic, DiagnosticDetail, ReferenceHint, Severity, codes,
};
use bedrock_addon_core::pack_identity::{PackIdVersion, PackPath, PackRef, PackType};
use bedrock_addon_core::version::SemVersion;
use uuid::Uuid;

use super::common::{finding, friction_path};

#[test]
fn a_finding_is_written_in_the_content_log_shape() {
    let mut diagnostic = finding(Code::from(&codes::UNKNOWN_SOUND), Severity::Warning);
    diagnostic.location.json_path = friction_path();
    let message = Code::from(&codes::UNKNOWN_SOUND).to_string();
    assert_eq!(
        diagnostic.to_string(),
        format!("[warning] minecraft:block/components/minecraft:friction | {message}")
    );
}

#[test]
fn a_finding_without_a_location_is_its_severity_and_message() {
    let diagnostic = finding(Code::from(&codes::MISSING_REQUIRED_FIELD), Severity::Error);
    let message = Code::from(&codes::MISSING_REQUIRED_FIELD).to_string();
    assert_eq!(diagnostic.to_string(), format!("[error] {message}"));
}

#[test]
fn each_severity_is_written_in_lower_case() {
    for (severity, word) in [
        (Severity::Debug, "[debug] "),
        (Severity::Info, "[info] "),
        (Severity::Warning, "[warning] "),
        (Severity::Error, "[error] "),
    ] {
        let text = finding(Code::from(&codes::NO_SPLASHES), severity).to_string();
        assert!(text.starts_with(word), "{text}");
    }
}

#[test]
fn a_reference_detail_follows_the_message() {
    let mut diagnostic = finding(Code::from(&codes::UNRESOLVED_REFERENCE), Severity::Warning);
    diagnostic.detail = Some(Box::new(DiagnosticDetail::Reference {
        kind: "geometry",
        id: "geometry.Ruby".into(),
        hint: Some(ReferenceHint::CaseMismatch("geometry.ruby".into())),
    }));
    let message = Code::from(&codes::UNRESOLVED_REFERENCE).to_string();
    let text = diagnostic.to_string();
    assert!(
        text.starts_with(&format!("[warning] {message}: geometry 'geometry.Ruby'")),
        "{text}"
    );
    assert!(text.contains("geometry.ruby"), "{text}");
}

/// The tried paths of a file lookup are a list, and print as one joined reference.
#[test]
fn the_tried_paths_detail_follows_the_message_as_one_reference() {
    let code = Code::from(&codes::FONT_FILE_MISSING);
    let mut diagnostic = finding(code.clone(), Severity::Warning);
    let detail = DiagnosticDetail::TriedPaths {
        kind: "font file",
        paths: vec!["font/a.ttf".into(), "font/a.otf".into()],
    };
    assert_eq!(detail.to_string(), ": font file 'font/a.ttf, font/a.otf'");
    diagnostic.detail = Some(Box::new(detail));
    assert_eq!(
        diagnostic.to_string(),
        format!("[warning] {code}: font file 'font/a.ttf, font/a.otf'")
    );
}

/// The file segment sits between the pack and the JSON path.
#[test]
fn the_file_comes_before_the_json_path() {
    let mut diagnostic = finding(Code::from(&codes::UNKNOWN_SOUND), Severity::Warning);
    diagnostic.location.path = Some(PackPath::from_static("blocks/ruby.json"));
    diagnostic.location.json_path = friction_path();
    let message = Code::from(&codes::UNKNOWN_SOUND).to_string();
    assert_eq!(
        diagnostic.to_string(),
        format!(
            "[warning] blocks/ruby.json | minecraft:block/components/minecraft:friction | {message}"
        )
    );
}

/// A pack on a stack, as the stack builders hand it out.
fn ruby_pack() -> PackRef {
    PackRef::new(
        0,
        PackIdVersion::new(
            Uuid::from_u128(0x5eed),
            SemVersion::new(1, 0, 0),
            PackType::Behavior,
        ),
        "Ruby Pack",
    )
}

/// The pack's display name is the first segment of the content-log line.
#[test]
fn the_pack_comes_first() {
    let pack = ruby_pack();
    let name = pack.name().to_owned();
    let mut diagnostic = finding(Code::from(&codes::UNKNOWN_SOUND), Severity::Warning);
    diagnostic.location.pack = Some(pack);
    diagnostic.location.path = Some(PackPath::from_static("blocks/ruby.json"));
    diagnostic.location.json_path = friction_path();
    let message = Code::from(&codes::UNKNOWN_SOUND).to_string();
    assert_eq!(
        diagnostic.to_string(),
        format!(
            "[warning] {name} | blocks/ruby.json | minecraft:block/components/minecraft:friction | {message}"
        )
    );
}

#[test]
fn a_note_follows_the_message() {
    let mut diagnostic = finding(Code::from(&codes::VALUE_REWRITTEN), Severity::Info);
    let message = Code::from(&codes::VALUE_REWRITTEN).to_string();
    assert_eq!(diagnostic.to_string(), format!("[info] {message}"));
    diagnostic.detail = Some(Box::new(DiagnosticDetail::Note("written as `x`")));
    assert_eq!(
        diagnostic.to_string(),
        format!("[info] {message}: written as `x`")
    );
    // A note is the detail's whole text, and two notes compare by their words.
    assert_eq!(DiagnosticDetail::Note("a").to_string(), ": a");
    assert_ne!(DiagnosticDetail::Note("a"), DiagnosticDetail::Note("b"));
}

/// The reader's message behind a game-worded syntax finding rides on it as data: the line is
/// the game's sentence alone, as `MalformedInput` prints it when its `text` is given.
#[test]
fn a_syntax_detail_is_data_and_not_in_the_line() {
    let bare = Diagnostic::error(codes::MALFORMED_INPUT_WORDED.with(["parse error"]));
    let with = bare
        .clone()
        .detail(DiagnosticDetail::Syntax("unexpected '}'".into()));
    assert_eq!(
        with.detail.as_deref(),
        Some(&DiagnosticDetail::Syntax("unexpected '}'".into()))
    );
    assert_eq!(with.to_string(), bare.to_string());
    assert_eq!(with.to_string(), "[error] parse error");
}
