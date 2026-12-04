//! Helpers of the data-driven UI stack tests: roots, compositions and styles built from their
//! members, and the findings as the tests compare them.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};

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

/// The loader's closing line of a file the Puv load or a validator failed.
pub fn failed_to_load() -> Found {
    error(
        "ddui/failed_to_load",
        "",
        "Failed to load DataDrivenUI file",
    )
}

/// The text of the file a finding's span covers.
#[track_caller]
pub fn spanned<'t>(text: &'t str, finding: &Diagnostic) -> &'t str {
    let span = finding.location.span.expect("a span");
    &text[span.offset as usize..(span.offset + span.len) as usize]
}

/// The payload key of a root.
pub const ROOT_KEY: &str = "minecraft:ui-root";
/// The external-pack namespace rule's text.
pub const EXTERNAL: &str =
    "external packs must not use the 'minecraft' namespace for DataDrivenUI documents";
/// The text of an add-on composition that names an extension point.
pub const OVERRIDEN: &str = "extension_point cannot be overriden at external packs.";
/// The path of a composition's extension point.
pub const POINT_AT: &str = "minecraft:ui-composition/attribs/extension_point";
/// A control that binds nothing.
pub const DIVIDER: &str = r#"{ "component": "Form.Divider" }"#;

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

/// The root `demo:screen`: a panel holding a text.
pub fn demo_screen() -> String {
    root_json("demo:screen", TEXT_PANEL)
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
