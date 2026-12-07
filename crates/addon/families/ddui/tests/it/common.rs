//! Helpers of the data-driven UI tests: the load contexts of each engine, roots, compositions
//! and styles built from their members, the findings as the tests compare them, and the
//! fixture files.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_ddui::{UiComposition, UiRoot, UiStyle};
use bedrock_addon_json::EncodeError;
use bedrock_addon_test_support::json;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{loaded as loads, rejected as rejects};

/// The fixture folder of this family.
pub fn fixtures() -> std::path::PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
}

/// The text of the fixture file `path` (relative to the family's fixture folder).
pub fn fixture(path: &str) -> String {
    std::fs::read_to_string(fixtures().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The `.json` files of the fixture folder `dir`, as `(file name, text)`, sorted.
pub fn fixture_files(dir: &str) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = std::fs::read_dir(fixtures().join(dir))
        .unwrap_or_else(|error| panic!("{dir}: {error}"))
        .map(|entry| {
            let path = entry.unwrap().path();
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read_to_string(&path).unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

/// The text of the fixture file `name` of the folder `dir`.
#[track_caller]
pub fn fixture_text<'f>(files: &'f [(String, String)], name: &str) -> &'f str {
    &files
        .iter()
        .find(|(file, _)| file == name)
        .unwrap_or_else(|| panic!("{name}"))
        .1
}

/// Engine 1.26.20: the catalogue the fixtures are written against unless they say otherwise.
pub const E20: FormatVersion = FormatVersion::new(1, 26, 20);
/// Engine 1.26.45: the later catalogue.
pub const E45: FormatVersion = FormatVersion::new(1, 26, 45);
/// Engine 1.26.60: the catalogue of the five `Form.*` types.
pub const E60: FormatVersion = FormatVersion::new(1, 26, 60);

/// Engine 1.26.70: the catalogue with the layout as an array and the renamed controls.
pub const E70: FormatVersion = FormatVersion::new(1, 26, 70);

/// The load context of a pack read by an engine of version `engine`; `builtin` is a pack the
/// game ships.
pub fn cx(engine: FormatVersion, builtin: bool) -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.engine_version = engine;
    cx.is_base_game_pack = builtin;
    cx
}

/// Loads `json` as a root file of an add-on pack on engine 1.26.20.
pub fn root(json: &str) -> Result<Document<UiRoot>, Rejected> {
    root_in(json, &cx(E20, false))
}

/// Loads `json` as a root file with `cx`.
pub fn root_in(json: &str, cx: &LoadContext) -> Result<Document<UiRoot>, Rejected> {
    UiRoot::parse(
        &PackPath::from_static("ddui/root/test.json"),
        json.as_bytes(),
        cx,
    )
}

/// Loads `json` as a composition file of an add-on pack on engine 1.26.20.
pub fn composition(json: &str) -> Result<Document<UiComposition>, Rejected> {
    composition_in(json, &cx(E20, false))
}

/// Loads `json` as a composition file with `cx`.
pub fn composition_in(json: &str, cx: &LoadContext) -> Result<Document<UiComposition>, Rejected> {
    UiComposition::parse(
        &PackPath::from_static("ddui/composition/test.json"),
        json.as_bytes(),
        cx,
    )
}

/// One finding as the tests compare it: severity, code name, JSON path, message.
pub type Found = (Severity, &'static str, String, String);

/// Every finding of `d`.
pub fn found<'a>(d: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Found> {
    d.into_iter()
        .map(|f| {
            let detail = f.detail.as_ref().map(ToString::to_string);
            (
                f.severity,
                f.code.id(),
                f.location.json_path.to_string(),
                format!("{}{}", f.code, detail.unwrap_or_default()),
            )
        })
        .collect()
}

/// An expected error.
pub fn error(code: &'static str, path: &str, message: &str) -> Found {
    (Severity::Error, code, path.to_owned(), message.to_owned())
}

/// An expected warning.
pub fn warning(code: &'static str, path: &str, message: &str) -> Found {
    (Severity::Warning, code, path.to_owned(), message.to_owned())
}

/// An expected info finding.
pub fn info(code: &'static str, path: &str, message: &str) -> Found {
    (Severity::Info, code, path.to_owned(), message.to_owned())
}

/// The loader's closing line of a file the Puv load or a validator failed.
pub fn failed_to_load() -> Found {
    error(
        "ddui/failed_to_load",
        "",
        "Failed to load DataDrivenUI file",
    )
}

/// The loader's text for a file whose payload member is not `key`.
pub fn missing_object(key: &str) -> Found {
    error(
        "ddui/missing_object",
        "",
        &format!("Failed to parse DataDrivenUI file. Missing object \"{key}\""),
    )
}

/// Severity, code and path of a finding, its text left out.
pub type Coded = (Severity, &'static str, String);

/// Severity, code and path of each finding, the closing line left out.
pub fn code_paths<'a>(d: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Coded> {
    d.into_iter()
        .filter(|f| f.code.id() != "ddui/failed_to_load")
        .map(|f| (f.severity, f.code.id(), f.location.json_path.to_string()))
        .collect()
}

/// An expected error, by code and path.
pub fn error_at(code: &'static str, path: &str) -> Coded {
    (Severity::Error, code, path.to_owned())
}

/// The findings of a root file of an add-on pack on engine 1.26.20 that must be refused, the
/// closing line checked and left out.
#[track_caller]
pub fn refused(text: &str) -> Vec<Coded> {
    refused_on(text, E20)
}

/// The findings of a root file of an add-on pack on `engine` that must be refused, the closing
/// line checked and left out.
#[track_caller]
pub fn refused_on(text: &str, engine: FormatVersion) -> Vec<Coded> {
    let d = rejects(root_in(text, &cx(engine, false)));
    assert_eq!(found(&d).last(), Some(&failed_to_load()), "{d:#?}");
    assert_eq!(
        d.iter()
            .filter(|f| f.code.id() == "ddui/failed_to_load")
            .count(),
        1
    );
    code_paths(&d)
}

/// The text of the file a finding's span covers.
#[track_caller]
pub fn spanned<'t>(text: &'t str, finding: &Diagnostic) -> &'t str {
    let span = finding.location.span.expect("a span");
    &text[span.offset as usize..(span.offset + span.len) as usize]
}

/// The payload key of a root.
pub const ROOT_KEY: &str = "minecraft:ui-root";
/// The payload key of a composition.
pub const COMPOSITION_KEY: &str = "minecraft:ui-composition";
/// The note on a document whose envelope has another number of members than two.
pub const MEMBER_COUNT: &str =
    "A Minecraft Document must have exactly two members: \"format_version\" and a payload member";
/// The external-pack namespace rule's text.
pub const EXTERNAL: &str =
    "external packs must not use the 'minecraft' namespace for DataDrivenUI documents";
/// The shipped-pack namespace rule's text.
pub const BUILTIN: &str =
    "builtin packs must use the 'minecraft' namespace for DataDrivenUI documents";
/// The text of an add-on composition that names an extension point.
pub const OVERRIDEN: &str = "extension_point cannot be overriden at external packs.";
/// The text of an identifier without a namespace.
pub const NAMESPACE_TEXT: &str = "string must be prefixed with a namespace (eg. namespace:value)";
/// The path of a root's identifier.
pub const ROOT_ID: &str = "minecraft:ui-root/description/identifier";
/// The path of a composition's identifier.
pub const COMPOSITION_ID: &str = "minecraft:ui-composition/description/identifier";
/// The path of a composition's extension point.
pub const POINT_AT: &str = "minecraft:ui-composition/attribs/extension_point";
/// The game's text of a number no double holds.
pub const TOO_BIG: &str =
    "Failed to parse the Minecraft Document JSON: Number too big to be stored in double.";
/// A control that binds nothing.
pub const DIVIDER: &str = r#"{ "component": "Form.Divider" }"#;

/// The findings of a file whose `format_version` has no parser.
pub fn no_parser(version: &str) -> Vec<Found> {
    vec![
        error(
            "core/no_parser_for_version",
            "format_version",
            &format!("unsupported version: no parser available for version {version}"),
        ),
        failed_to_load(),
    ]
}

/// The findings of a file that reached the load without a version.
pub fn no_valid_version() -> Vec<Found> {
    vec![
        error(
            "ddui/no_valid_version",
            "format_version",
            "no valid version passed by the caller or found in the input",
        ),
        failed_to_load(),
    ]
}

/// The findings of a file whose `format_version` is no version.
pub fn malformed_version() -> Vec<Found> {
    vec![
        info(
            "ddui/malformed_version",
            "format_version",
            "Malformed format version",
        ),
        missing_object(ROOT_KEY),
    ]
}

/// `Panel` → `Panel.Text`: the markup of `demo_screen()`.
pub const TEXT_PANEL: &str = r#"{ "component": "Panel", "children": [ { "component": "Panel.Text", "attribs": { "text": "hi" } } ] }"#;

/// A root document named `identifier` with `markup` (the elements of the JSON array).
pub fn root_json(identifier: &str, markup: &str) -> String {
    format!(
        r#"{{ "format_version": "1.21.130", "minecraft:ui-root": {{
  "description": {{ "identifier": "{identifier}" }},
  "attribs": {{ "root_point": "minecraft:screen" }},
  "layout": {{ "markup": [ {markup} ] }} }} }}"#
    )
}

/// A root document named `identifier` whose `layout` is `layout` (the elements of the JSON
/// array), the shape engine 1.26.70 reads and the writer writes.
pub fn root_json70(identifier: &str, layout: &str) -> String {
    format!(
        r#"{{ "format_version": "1.21.130", "minecraft:ui-root": {{
  "description": {{ "identifier": "{identifier}" }},
  "attribs": {{ "root_point": "minecraft:screen" }},
  "layout": [ {layout} ] }} }}"#
    )
}

/// The root `demo:screen`: a panel holding a text.
pub fn demo_screen() -> String {
    root_json("demo:screen", TEXT_PANEL)
}

/// The root `demo:screen` as engine 1.26.70 reads it.
pub fn demo_screen70() -> String {
    root_json70("demo:screen", TEXT_PANEL)
}

/// `demo_screen70()` with `children` as the children of its panel.
pub fn panel70(children: &str) -> String {
    root_json70(
        "demo:screen",
        &format!(r#"{{ "component": "Panel", "children": [ {children} ] }}"#),
    )
}

/// The path of the `index`th child of the panel of `demo_screen70()`.
pub fn child70(index: usize) -> String {
    format!("{ROOT_KEY}/layout/0/children/{index}")
}

/// `demo_screen()` with `version` (a JSON value) as its `format_version`.
pub fn versioned(version: &str) -> String {
    demo_screen().replace(r#""1.21.130""#, version)
}

/// A root named `identifier` with the markup of `demo_screen()`.
pub fn named(identifier: &str) -> String {
    root_json(identifier, TEXT_PANEL)
}

/// `demo_screen()` with `children` as the children of its panel.
pub fn panel(children: &str) -> String {
    root_json(
        "demo:screen",
        &format!(r#"{{ "component": "Panel", "children": [ {children} ] }}"#),
    )
}

/// The path of the `index`th child of the panel of `demo_screen()`.
pub fn child(index: usize) -> String {
    format!("{ROOT_KEY}/layout/markup/0/children/{index}")
}

/// An `ExtensionPoint` named `name`.
pub fn point(name: &str) -> String {
    format!(r#"{{ "component": "ExtensionPoint", "attribs": {{ "name": "{name}" }} }}"#)
}

/// A composition document named `identifier` with `attribs` (the members of the JSON object)
/// and `markup` (the elements of the JSON array).
pub fn composition_json(identifier: &str, attribs: &str, markup: &str) -> String {
    format!(
        r#"{{ "format_version": "1.21.130", "minecraft:ui-composition": {{
  "description": {{ "identifier": "{identifier}" }},
  "attribs": {{ {attribs} }},
  "layout": {{ "markup": [ {markup} ] }} }} }}"#
    )
}

/// A composition document as engine 1.26.70 reads it: `layout` is `layout` (the elements of the
/// JSON array).
pub fn composition_json70(identifier: &str, attribs: &str, layout: &str) -> String {
    format!(
        r#"{{ "format_version": "1.21.130", "minecraft:ui-composition": {{
  "description": {{ "identifier": "{identifier}" }},
  "attribs": {{ {attribs} }},
  "layout": [ {layout} ] }} }}"#
    )
}

/// Loads `json` as a root file of an add-on pack on engine 1.26.70.
pub fn root70(json: &str) -> Result<Document<UiRoot>, Rejected> {
    root_in(json, &cx(E70, false))
}

/// Loads `json` as a composition file of an add-on pack on engine 1.26.70.
pub fn composition70(json: &str) -> Result<Document<UiComposition>, Rejected> {
    composition_in(json, &cx(E70, false))
}

/// A slider whose `attribs` hold `value` once at the top, once inside an array below an
/// object, with a number a double holds and a member after it.
pub fn slider(value: &str) -> String {
    panel(&format!(
        r#"{{ "component": "Form.Slider", "attribs": {{ "value": {value}, "deep": {{ "list": [1, {value}] }}, "half": 0.5, "after": true }} }}"#
    ))
}

/// `slider(value)` as engine 1.26.70 reads it.
pub fn slider70(value: &str) -> String {
    panel70(&format!(
        r#"{{ "component": "minecraft:form_slider", "attribs": {{ "value": {value}, "deep": {{ "list": [1, {value}] }}, "half": 0.5, "after": true }} }}"#
    ))
}

/// Integers beyond 64 bits: the token, the double it is held as and the shortest decimal of
/// that double.
pub const BEYOND_64_BITS: [(&str, f64, &str); 6] = [
    (
        "18446744073709551616",
        18_446_744_073_709_551_616.0,
        "1.8446744073709552e19",
    ),
    (
        "-9223372036854775809",
        -9_223_372_036_854_775_809.0,
        "-9.223372036854776e18",
    ),
    (
        "123456789012345678901234567890",
        1.234_567_890_123_456_8e29,
        "1.2345678901234568e29",
    ),
    (
        "340282366920938463463374607431768211455",
        3.402_823_669_209_385e38,
        "3.402823669209385e38",
    ),
    // Beyond 128 bits, which the JSON reader once refused the file for.
    (
        "340282366920938463463374607431768211456",
        3.402_823_669_209_385e38,
        "3.402823669209385e38",
    ),
    (
        "-170141183460469231731687303715884105729",
        -1.701_411_834_604_692_3e38,
        "-1.7014118346046923e38",
    ),
];

/// `text` loads as a root on `engine`, writes the JSON it was read from and reads back equal.
#[track_caller]
pub fn root_round_trips(text: &str, engine: FormatVersion, builtin: bool) {
    let cx = cx(engine, builtin);
    let document = loads(root_in(text, &cx));
    let written = document.to_json().expect("writes");
    assert_eq!(json(&written), json(text), "as authored");
    let again = loads(root_in(&written, &cx));
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().expect("writes again"), written);
}

/// The path at which the writer refuses `value`.
#[track_caller]
pub fn refused_at<T: Content>(value: &T) -> String {
    match value.to_json() {
        Ok(text) => panic!("written: {text}"),
        Err(EncodeError::NotRepresentable { at, .. }) => at.to_string(),
        Err(other) => panic!("{other}"),
    }
}

/// A style document named `identifier` with `components` (the members of the JSON object),
/// at `version` (a JSON value).
pub fn style_json_at(version: &str, identifier: &str, components: &str) -> String {
    format!(
        r#"{{ "format_version": {version}, "minecraft:ui-style": {{
  "description": {{ "identifier": "{identifier}" }},
  "components": {{ {components} }} }} }}"#
    )
}

/// A beta style `demo:style` with `components`.
pub fn style_json(components: &str) -> String {
    style_json_at(r#""beta""#, "demo:style", components)
}

/// Loads `json` as a style file with `cx`.
pub fn style_in(json: &str, cx: &LoadContext) -> Result<Document<UiStyle>, Rejected> {
    UiStyle::parse(
        &PackPath::from_static("ddui/styling/test.json"),
        json.as_bytes(),
        cx,
    )
}

/// Loads `json` as a style file of an add-on pack on engine 1.26.60.
pub fn style(json: &str) -> Result<Document<UiStyle>, Rejected> {
    style_in(json, &cx(E60, false))
}

/// `text` loads as a style, writes the JSON it was read from, reads back equal and writes
/// again the same.
#[track_caller]
pub fn style_round_trips(text: &str) -> Document<UiStyle> {
    let document = loads(style(text));
    let written = document.to_json().expect("writes");
    assert_eq!(json(&written), json(text), "as authored");
    let again = loads(style(&written));
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().expect("writes again"), written);
    document
}

/// The findings of a refused style, without the loader's closing line.
#[track_caller]
pub fn style_refused(text: &str) -> Vec<Found> {
    let mut found = found(&rejects(style(text)));
    assert_eq!(found.pop(), Some(failed_to_load()), "the closing line");
    found
}

/// A form panel style with every member.
pub const PANEL_STYLE: &str = r#""minecraft:form_panel": { "padding": [2, 4], "image": "textures/ui/form_bg", "image_repeat_top_bottom": "repeat", "image_repeat_right_left": "stretch" }"#;
/// A form label style with every member.
pub const LABEL_STYLE: &str =
    r##""minecraft:form_label": { "color": "#FF101010", "shadow": false }"##;
/// A form text field style with every member.
pub const TEXTFIELD_STYLE: &str = r##""minecraft:form_textfield": { "text_color": [255, 255, 255, 255], "caret_color": [255, 255, 255], "selection_background_color": "#3366FF", "text_color_disabled": "#80FFFFFF", "default_image": "textures/ui/tf", "hovered_image": "textures/ui/tf_hover", "disabled_image": "textures/ui/tf_disabled", "focused_image": "textures/ui/tf_focus", "panel_image": "textures/ui/tf_panel" }"##;
/// A form panel style whose `padding` is `value`.
pub fn padding(value: &str) -> String {
    style_json(&format!(
        r#""minecraft:form_panel": {{ "padding": {value} }}"#
    ))
}

/// A form label style whose `color` is `value`.
pub fn label_color(value: &str) -> String {
    style_json(&format!(
        r#""minecraft:form_label": {{ "color": {value} }}"#
    ))
}

/// A form panel style whose `image_repeat_top_bottom` is `value`.
pub fn image_repeat(value: &str) -> String {
    style_json(&format!(
        r#""minecraft:form_panel": {{ "image_repeat_top_bottom": {value} }}"#
    ))
}
