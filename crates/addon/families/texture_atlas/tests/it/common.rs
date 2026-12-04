//! Helpers of the atlas tests: one pack's `textures/terrain_texture.json` or
//! `textures/item_texture.json` read through the family's own loader (what `rp.texture_atlases()`
//! gives for a stack of that one pack, with no image in it), the fixture files, and the findings
//! of what it gave.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Merged, RawLayer};
use bedrock_addon_core::load::{LoadContext, LoadOptions, StackCx, WalkFile};
use bedrock_addon_core::pack_identity::{PackPath, PackSide, PackType};
use bedrock_addon_family_texture_atlas::{
    AtlasItem, Color, LOADER, TextureAtlas, TextureAtlases, TextureElement, TextureLayer, Tint,
};
use bedrock_addon_test_support::stack_pack;

/// The terrain atlas's path in a resource pack.
pub const TERRAIN: &str = "textures/terrain_texture.json";
/// The item atlas's path in a resource pack.
pub const ITEM: &str = "textures/item_texture.json";

/// The bytes of the fixture `name`, a `.json` file below this family's `tests/fixtures`
/// (`terrain/<name>` or `item/<name>`).
pub fn fixture(name: &str) -> Vec<u8> {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join(format!("{name}.json"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The atlases the family's loader makes of one pack whose file at `path` is `bytes`. The
/// stack lists no other file, so every image path is missing. Every finding is located in
/// `pack 0`.
pub fn load(path: &'static str, bytes: &[u8]) -> TextureAtlases {
    let file = WalkFile {
        pack: stack_pack(0, PackType::Resource),
        side: PackSide::Resource,
        path: PackPath::from_static(path),
        key: PackPath::from_static(path),
        bytes: bytes::Bytes::copy_from_slice(bytes),
    };
    let parsed = vec![(LOADER.parse)(&file, &LoadContext::detached())];
    let options = LoadOptions::default();
    (LOADER.combine)(parsed, &StackCx::new(&options, &[]))
}

/// The atlases of one pack whose terrain atlas is the fixture `terrain/<name>`.
pub fn terrain_fixture(name: &str) -> TextureAtlases {
    load(TERRAIN, &fixture(&format!("terrain/{name}")))
}

/// The atlases of one pack whose item atlas is the fixture `item/<name>`.
pub fn item_fixture(name: &str) -> TextureAtlases {
    load(ITEM, &fixture(&format!("item/{name}")))
}

/// The atlases of one pack whose terrain atlas is `text`.
pub fn inline(text: &str) -> TextureAtlases {
    load(TERRAIN, text.as_bytes())
}

/// The atlas file `bytes` read on its own as the document at `path` (`Content::parse`).
pub fn parse(path: &str, bytes: &[u8]) -> TextureAtlas {
    let path = PackPath::new(path).unwrap();
    TextureAtlas::parse(&path, bytes, &LoadContext::detached())
        .unwrap_or_else(|rejected| panic!("{:?}", rejected.diagnostics))
        .into_value()
}

/// The terrain atlas of `atlases`.
pub fn terrain(atlases: &TextureAtlases) -> &TextureAtlas {
    atlases.terrain().expect("a terrain atlas")
}

/// The item atlas of `atlases`.
pub fn item(atlases: &TextureAtlases) -> &TextureAtlas {
    atlases.item().expect("an item atlas")
}

/// The tile `x` of the terrain atlas of `atlases`.
pub fn x(atlases: &TextureAtlases) -> &AtlasItem {
    terrain(atlases).get("x").expect("the tile x")
}

/// The findings of `atlas` without the missing-image ones: the stack has no image.
pub fn found(atlas: &Merged<TextureAtlas, RawLayer>) -> Vec<Rendered> {
    rendered(
        atlas
            .diagnostics()
            .filter(|finding| finding.code.id() != "core/texture_not_found"),
    )
}

/// The findings of the terrain atlas without the missing-image ones.
pub fn findings(atlases: &TextureAtlases) -> Vec<Rendered> {
    found(&atlases.terrain_atlas)
}

/// The findings of the item atlas without the missing-image ones.
pub fn item_findings(atlases: &TextureAtlases) -> Vec<Rendered> {
    found(&atlases.item_atlas)
}

/// Every finding of both atlases.
pub fn all(atlases: &TextureAtlases) -> Vec<Rendered> {
    rendered(atlases.diagnostics())
}

/// The object layers of the elements of a tile.
pub fn object_layers(item: &AtlasItem) -> Vec<&TextureLayer> {
    item.elements()
        .iter()
        .map(|element| match element {
            TextureElement::Layer(layer) => &**layer,
            other => panic!("not an object layer: {other:?}"),
        })
        .collect()
}

/// The plain tints of the object layers of the tile `x`.
pub fn tints(atlases: &TextureAtlases) -> Vec<Option<Color>> {
    object_layers(x(atlases))
        .iter()
        .map(|layer| match &layer.tint_color {
            Some(Tint::Color(color)) => Some(*color),
            None => None,
            Some(Tint::Map(map)) => panic!("a tint map: {map:?}"),
        })
        .collect()
}

/// An element that is an image path.
pub fn path(text: &str) -> TextureElement {
    TextureElement::Path(text.to_owned())
}

/// A terrain atlas whose `mip_fade_amount`s lie beyond a float: `x` above and below, `y` beyond
/// a double, `z` the largest a float holds.
pub const MIP_FADE_BEYOND_A_FLOAT: &[u8] = br#"{ "texture_name": "atlas.terrain", "texture_data": {
        "x": { "textures": { "path": "textures/a", "mip_fade_amount": -1e39 }, "mip_fade_amount": 1e39 },
        "y": { "textures": "textures/a", "mip_fade_amount": 1e400 },
        "z": { "textures": "textures/a", "mip_fade_amount": 3.0e38 } } }"#;

/// The game's text of an item atlas without `texture_name`.
pub const NO_NAME: &str = "failed to read texture_name in atlas file textures/item_texture.json";

/// The game's text of a colour that is none of its shapes.
pub const BAD_COLOR: &str = "Expected [ r, g, b ] or [r, g, b, a] or \"#RRGGBB\".";
/// The game's text of a colour component that is no integer.
pub const NOT_INTEGRAL: &str = "Expected Integral Number.";

/// What a test compares of a finding: the code's name, the severity, the place in the document
/// and the rendered text.
pub type Rendered = (&'static str, Severity, String, String);

/// Every finding of `diagnostics`, in order.
pub fn rendered<'a>(diagnostics: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Rendered> {
    diagnostics
        .into_iter()
        .map(|finding| {
            (
                finding.code.id(),
                finding.severity,
                finding.location.json_path.to_string(),
                finding.code.to_string(),
            )
        })
        .collect()
}

/// One expected finding.
pub fn finding(code: &'static str, severity: Severity, at: &str, text: &str) -> Rendered {
    (code, severity, at.to_owned(), text.to_owned())
}

/// The information a member of the wrong type gives at `at`.
pub fn invalid(at: &str) -> Rendered {
    finding("core/invalid_value", Severity::Info, at, "invalid value")
}
