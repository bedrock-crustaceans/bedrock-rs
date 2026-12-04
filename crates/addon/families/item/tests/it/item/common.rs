//! Helpers of the item tests.

#![allow(dead_code)]
use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_item::Item;
use bedrock_addon_json::Object;
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::with_code;

/// One of the ten vanilla pack UUIDs that satisfy `LegacyCreatorFeatures`.
pub const ALLOWLISTED: Uuid = Uuid::from_u128(0xda09_e399_6f5e_4287_a013_4cf1_3de3_2166);
/// A third-party pack UUID.
pub const THIRD_PARTY: Uuid = Uuid::from_u128(0x1234_5678_9abc_4def_8123_4567_89ab_cdef);

/// A third-party behaviour pack's context.
pub fn third_party() -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.pack_uuid = THIRD_PARTY;
    cx
}

/// An allowlisted (legacy creator features) pack's context.
pub fn allowlisted() -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.pack_uuid = ALLOWLISTED;
    cx
}

/// Loads `json` as an item file.
pub fn load(json: &str, cx: &LoadContext) -> Result<Document<Item>, Rejected> {
    Item::parse(
        &PackPath::from_static("items/test.json"),
        json.as_bytes(),
        cx,
    )
}

/// Loads `json`, which must load.
#[track_caller]
pub fn loads(json: &str, cx: &LoadContext) -> Document<Item> {
    match load(json, cx) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Loads `json`, which must be rejected; its findings.
#[track_caller]
pub fn rejects(json: &str, cx: &LoadContext) -> Diagnostics {
    match load(json, cx) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The findings of a load, loaded or not.
pub fn findings(json: &str, cx: &LoadContext) -> Diagnostics {
    match load(json, cx) {
        Ok(document) => document.diagnostics().clone(),
        Err(rejected) => rejected.diagnostics,
    }
}

/// Whether a finding's message contains `text`.
pub fn has_text(d: &Diagnostics, text: &str) -> bool {
    d.iter().any(|f| f.code.to_string().contains(text))
}

/// The findings above info.
pub fn above_info(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.iter().filter(|f| f.severity > Severity::Info).collect()
}

/// The `UnrecognizedField` findings of `d`, at any severity.
pub fn unknown_members(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.iter()
        .filter(|f| f.code.id() == "core/unrecognized_field")
        .collect()
}

/// A minimal document at `version` with `components` (a JSON object's members) and
/// `identifier`.
pub fn item(version: &str, identifier: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "{identifier}"}}, "components": {{{components}}}}}}}"#
    )
}

/// Whether `d` holds a finding whose code matches.
pub fn has(d: &Diagnostics, pred: impl Fn(&Code) -> bool) -> bool {
    d.iter().any(|f| pred(&f.code))
}

/// Whether the newest writer refused the item at `path` (`minecraft:item/…`): a member the
/// strict 1.26.50 format does not bind.
#[track_caller]
pub fn refused_at(written: &Result<String, bedrock_addon_json::EncodeError>, path: &str) -> bool {
    matches!(
        written,
        Err(bedrock_addon_json::EncodeError::NotRepresentable { at, .. }) if at.to_string() == path
    )
}

/// The text the as-written writer gives of `json` (the struct its version selects, in its own
/// format): where an older document keeps what the newest format refuses.
#[track_caller]
pub fn written_as_read(json: &str, cx: &LoadContext) -> String {
    let document = Item::parse_as_written(
        &PackPath::from_static("items/test.json"),
        json.as_bytes(),
        cx,
    )
    .unwrap_or_else(|rejected| panic!("rejected: {:#?}", rejected.diagnostics));
    document.to_json().expect("written as read")
}

/// The payload the newest struct holds of `item` (`VersionStruct::write`), as JSON text: what
/// the newest writer writes, without its refusal of the members the strict 1.26.50 format does
/// not bind; for the tests of what a step carries.
pub fn newest_payload(item: &bedrock_addon_core::document::Document<Item>) -> String {
    let unknown = item.unknown();
    let payload =
        bedrock_addon_core::versioning::VersionStruct::write_with_unknown(item.value(), unknown)
            .expect("the payload");
    // With the document's unknown members, at their objects below the payload key.
    let mut root = Object::new();
    root.insert("minecraft:item", payload);
    let mut root = bedrock_addon_json::Value::from(root);
    let _ = bedrock_addon_core::document::merge_unknown(&mut root, unknown);
    let payload = root
        .as_object()
        .and_then(|root| root.get("minecraft:item"))
        .cloned()
        .expect("the payload");
    let mut out = Vec::new();
    bedrock_addon_json::write_text(
        &payload,
        &mut out,
        bedrock_addon_json::WriteStyle::default(),
        bedrock_addon_json::Writing::REAL,
    )
    .expect("the payload's text");
    String::from_utf8(out).expect("UTF-8")
}

/// The newest writer's text when it wrote the item as a 1.26.0 legacy component document: the item holds a member the strict 1.26.50 format refuses, and that
/// text reads back as the same item.
#[track_caller]
pub fn written_at_1_26_0(written: &Result<String, bedrock_addon_json::EncodeError>) -> String {
    match written {
        Ok(text) if text.contains("\"format_version\": \"1.26.0\"") => text.clone(),
        other => panic!("not written at 1.26.0: {other:?}"),
    }
}

/// A fixture file under `tests/fixtures/item/` (`upgrade/<name>.before.json`, `vanilla/…`).
pub fn item_fixture(name: &str) -> String {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join("item")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The engine's gtest item `engine/<name>.json` with each `<LevelSoundEvent N>` placeholder
/// replaced by the name `SharedTypes::Legacy::bindLevelSoundEventType` binds to `N`: 615 =
/// 0x267 is `undefined`, 17 `hurt`, 3 `fly`, 4 `jump`
/// (`xtask/src/script_meta/game/gen/level_sound_event_ids.tsv`).
pub fn gtest(name: &str) -> String {
    item_fixture(&format!("engine/{name}.json"))
        .replace("<LevelSoundEvent 17>", "hurt")
        .replace("<LevelSoundEvent 615>", "undefined")
        .replace("<LevelSoundEvent 3>", "fly")
        .replace("<LevelSoundEvent 4>", "jump")
}

/// The `format_version` of the text the newest writer gives of `item`.
pub fn written_version(item: &Item) -> String {
    let text = item.to_json().unwrap();
    let value: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(&text).unwrap();
    value.as_object().unwrap()["format_version"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The newest-format document the round trips start from: shorthands and a custom component.
/// (An unknown member or `events` rejects a modern document.)
pub const RICH: &str = r#"{
  "format_version": "1.26.30",
  "minecraft:item": {
    "description": {"identifier": "demo:rich", "menu_category": {"category": "equipment", "group": "demo:tools"}},
    "components": {
      "minecraft:max_stack_size": 16,
      "minecraft:glint": true,
      "minecraft:icon": "rich",
      "minecraft:display_name": {"value": "item.rich.name"},
      "minecraft:interact_button": "Use me",
      "minecraft:damage": {"value": 7},
      "minecraft:durability": {"max_durability": 100, "damage_chance": {"min": 10, "max": 50}},
      "minecraft:repairable": {"repair_items": [{"items": ["minecraft:stick", {"tags": "query.any_tag('planks')"}], "repair_amount": "context.other->query.max_durability * 0.25"}]},
      "minecraft:digger": {"use_efficiency": true, "destroy_speeds": [{"block": {"tags": "query.any_tag('stone')"}, "speed": 4}]},
      "minecraft:use_modifiers": {"use_duration": 1.25, "movement_modifier": 0.5, "start_using": "always"},
      "minecraft:wearable": {"slot": "slot.armor.chest", "protection": 4, "hides_player_location": true},
      "minecraft:cooldown": {"category": "rich", "duration": 0.5, "type": "attack"},
      "minecraft:kinetic_weapon": {"reach": {"min": 0.0, "max": 4.5}, "damage_conditions": {"max_duration": 20, "min_speed": 2.0}},
      "minecraft:use_animation": "spear",
      "minecraft:tags": {"tags": ["demo:shiny"]},
      "demo:spin": {"speed": 2}
    }
  }
}"#;

/// The value `json` loads as in a third-party pack, without the legacy reading (derived from
/// the JSON each side holds).
pub fn loaded_value(json: &str) -> Item {
    let mut item = loads(json, &third_party()).into_value();
    item.legacy.shared.clear();
    item
}

/// Whether `written` refuses the item at `components`: an item left without a registered
/// component.
pub fn refused_at_components(written: &Result<String, bedrock_addon_json::EncodeError>) -> bool {
    matches!(
        written,
        Err(bedrock_addon_json::EncodeError::NotRepresentable { at, .. })
            if at.to_string() == "minecraft:item/components"
    )
}

/// A finding as `code Severity at path`, the path below `minecraft:item/`.
pub fn told_line(f: &Diagnostic) -> String {
    let at = f.location.json_path.to_string();
    let at = at.strip_prefix("minecraft:item/").unwrap_or(&at).to_owned();
    format!("{} {:?} at {at}", f.code.id(), f.severity)
}

/// The item with `components` at `version`; an item the steps leave without a component the
/// game's routing knows has no text, so such a document is read with a stack size beside its
/// components.
#[track_caller]
pub fn told_document(version: &str, components: &str, cx: &LoadContext) -> Document<Item> {
    let document = loads(&item(version, "demo:x", components), cx);
    if refused_at_components(&document.to_json()) {
        let components = format!(r#"{components}, "minecraft:max_stack_size": 16"#);
        return loads(&item(version, "demo:x", &components), cx);
    }
    document
}

/// The newest writer's text of `document`; where it refuses the item (a member the strict
/// 1.26.50 format does not bind), `REFUSED at <place>:` and the payload the newest struct
/// holds (what the steps carried).
pub fn written_or_refused(document: &Document<Item>) -> String {
    match document.to_json() {
        Ok(written) => written,
        Err(bedrock_addon_json::EncodeError::NotRepresentable { at, .. }) => {
            format!("REFUSED at {at}: {}", newest_payload(document))
        }
        Err(error) => panic!("the item writes: {error:?}"),
    }
}

/// The findings of the item with `components` at `version` as [`told_line`]s, and the
/// written text on one line.
#[track_caller]
pub fn told(version: &str, components: &str, cx: &LoadContext) -> (Vec<String>, String) {
    let document = told_document(version, components, cx);
    let found = document.diagnostics().iter().map(told_line).collect();
    let written = written_or_refused(&document);
    (
        found,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// Requires `finding` among `found`.
#[track_caller]
pub fn assert_told(found: &[String], finding: &str) {
    assert!(
        found.iter().any(|f| f == finding),
        "no `{finding}` in {found:#?}"
    );
}

/// A 1.21.0 item with `events` and `components` (JSON object members after a stack size).
pub fn with_events(events: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.0", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:max_stack_size": 1{components}}}, "events": {{{events}}}}}}}"#
    )
}

/// The `InvalidType` findings of a load, as (path, severity, kept).
pub fn wrong_typed(d: &Diagnostics) -> Vec<(String, Severity, bool)> {
    d.iter()
        .filter(|f| f.code.id() == "core/invalid_type")
        .map(|f| (f.location.json_path.to_string(), f.severity, f.kept))
        .collect()
}

/// A component-based item with `description_members` after the identifier (a JSON fragment
/// starting with `, `, or empty).
pub fn described(version: &str, description_members: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"{description_members}}}, "components": {{"minecraft:hand_equipped": true}}}}}}"#
    )
}

/// The description of `json` as loaded.
pub fn description_of(json: &str) -> bedrock_addon_family_item::ItemDescription {
    loads(json, &third_party()).into_value().description
}

/// Whether `d` has an error with code `name` at `path`.
pub fn error_at(d: &Diagnostics, name: &str, path: &str) -> bool {
    d.iter().any(|f| {
        f.severity == Severity::Error
            && f.code.id() == name
            && f.location.json_path.to_string() == path
    })
}

/// The error texts of a refused load, in order.
pub fn error_texts(d: &Diagnostics) -> Vec<String> {
    d.iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.code.to_string())
        .collect()
}

/// The paths of the errors of a refused load, in order.
pub fn error_paths(d: &Diagnostics) -> Vec<String> {
    d.iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.location.json_path.to_string())
        .collect()
}

/// An item at `version` whose sound members (`use_modifiers`, `swing_sounds`, `record`, a
/// durability threshold) all name `sound`.
pub fn sounds(version: &str, sound: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, "components": {{
            "minecraft:use_modifiers": {{"use_duration": 1.0, "start_sound": "{sound}"}},
            "minecraft:swing_sounds": {{"attack_miss": "{sound}", "attack_hit": "{sound}", "attack_critical_hit": "{sound}"}},
            "minecraft:record": {{"sound_event": "{sound}", "duration": 5.0}},
            "minecraft:durability": {{"max_durability": 10}},
            "minecraft:durability_sensor": {{"durability_thresholds": [{{"durability": 5, "sound_event": "{sound}"}}]}},
            "minecraft:allow_off_hand": true,
            "minecraft:max_stack_size": 1
        }}}}}}"#
    )
}

/// A third-party pack's context with the Beta APIs toggle on.
pub fn beta_apis() -> LoadContext {
    let mut cx = third_party();
    cx.beta_apis = true;
    cx
}

/// A list and a registered component beside it (an item of custom components alone has no
/// text in the newest format), read with the Beta APIs the list needs at 1.21.80.
pub fn listed_custom_component() -> Document<Item> {
    let json = item(
        "1.21.80",
        "demo:x",
        r#""minecraft:custom_components": ["demo:shake"], "minecraft:max_stack_size": 16"#,
    );
    loads(&json, &beta_apis())
}

/// A 1.26.0 digger with a trigger.
pub fn triggered_digger() -> Document<Item> {
    let json = item(
        "1.26.0",
        "demo:x",
        r#""minecraft:digger": {"__deprecated_on_dig": {"event": "demo:dug"}, "destroy_speeds": [{"block": "minecraft:dirt", "speed": 2}]}"#,
    );
    loads(&json, &third_party())
}

/// The `menu_category` members, the presence record, the category and whether it counts as
/// written, of each row.
pub const PRESENCE_ROWS: [(
    &str,
    bedrock_addon_family_item::MenuCategoryPresence,
    bedrock_addon_shared_shapes::CreativeCategory,
    bool,
); 5] = [
    (
        "",
        bedrock_addon_family_item::MenuCategoryPresence::Absent,
        bedrock_addon_shared_shapes::CreativeCategory::ItemCommandOnly,
        false,
    ),
    (
        r#", "menu_category": {}"#,
        bedrock_addon_family_item::MenuCategoryPresence::WithoutCategory,
        bedrock_addon_shared_shapes::CreativeCategory::ItemCommandOnly,
        false,
    ),
    (
        r#", "menu_category": {"group": "demo:tools"}"#,
        bedrock_addon_family_item::MenuCategoryPresence::WithoutCategory,
        bedrock_addon_shared_shapes::CreativeCategory::ItemCommandOnly,
        false,
    ),
    (
        r#", "menu_category": {"category": "none"}"#,
        bedrock_addon_family_item::MenuCategoryPresence::Category,
        bedrock_addon_shared_shapes::CreativeCategory::ItemCommandOnly,
        true,
    ),
    (
        r#", "menu_category": {"category": "items"}"#,
        bedrock_addon_family_item::MenuCategoryPresence::Category,
        bedrock_addon_shared_shapes::CreativeCategory::Items,
        true,
    ),
];

/// The finding of `d` with code `code` at `path`, whose text holds `text` (the game's line, or
/// a part of it); it fails the test when there is none.
#[track_caller]
pub fn finding<'a>(d: &'a Diagnostics, code: &str, path: &str, text: &str) -> &'a Diagnostic {
    d.iter()
        .find(|f| {
            f.code.id() == code
                && f.location.json_path.to_string() == path
                && f.code.to_string().contains(text)
        })
        .unwrap_or_else(|| panic!("no {code} at `{path}` holding `{text}`: {d:#?}"))
}

/// Whether `d` holds a finding with code `code`.
pub fn has_code(d: &Diagnostics, code: &str) -> bool {
    d.iter().any(|f| f.code.id() == code)
}
