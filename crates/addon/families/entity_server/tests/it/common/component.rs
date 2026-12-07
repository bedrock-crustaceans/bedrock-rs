//! Helpers of the component tests: a component read on its own through its row of the table
//! (strictly, as at and above its typed version, or through the lenient conversion below it),
//! written back, and a component read inside a whole document at a format version.

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Location, Severity};
use bedrock_addon_core::document::{Component, Content};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::{ExperimentMask, MolangContext, MolangFields, pass_one};
use bedrock_addon_core::version::{FormatVersionInput, MinEngineVersion};
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::Entity;
use bedrock_addon_family_entity_server::component::EntityComponent;
use bedrock_addon_json::{JsonPath, JsonSlice, Value, to_text};

pub use bedrock_addon_test_support::json::strict as json;

use crate::common::{cx, doc, outcome, stable};

// ---- a component read on its own ----

/// The text of fixture `name`.
pub fn fixture(name: &str) -> String {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join("component")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Runs the table's `parse` of `T`'s row on `json`.
pub fn read_as<T>(json: &str, mode: ConvertMode) -> (Option<T>, Diagnostics)
where
    T: Component<Set = EntityComponent>,
{
    let (value, d) = read(T::NAME, json, mode);
    let typed = value.map(|v| {
        T::try_from_set(v).unwrap_or_else(|other| panic!("{} read as {other:?}", T::NAME))
    });
    (typed, d)
}

/// Runs the table's `parse` of row `key` on `json`.
pub fn read(key: &str, json: &str, mode: ConvertMode) -> (Option<EntityComponent>, Diagnostics) {
    read_with(key, json, mode, &LoadContext::detached())
}

/// [`read`] in the load context `cx`.
pub fn read_with(
    key: &str,
    json: &str,
    mode: ConvertMode,
    cx: &LoadContext,
) -> (Option<EntityComponent>, Diagnostics) {
    let meta = EntityComponent::TABLE
        .get(key)
        .unwrap_or_else(|| panic!("{key} has a row"));
    let mut d = Diagnostics::default();
    let value = (meta.parse)(
        JsonSlice {
            text: json,
            offset: 0,
        },
        mode,
        cx,
        &mut d,
    );
    (value, d)
}

/// A strict read that must succeed without an error.
pub fn strict<T>(json: &str) -> (T, Diagnostics)
where
    T: Component<Set = EntityComponent>,
{
    let (value, d) = read_as::<T>(json, ConvertMode::Strict);
    assert!(!d.has_errors(), "{}: {d:?}", T::NAME);
    (
        value.unwrap_or_else(|| panic!("{} was dropped: {d:?}", T::NAME)),
        d,
    )
}

/// A lenient read that must keep the component.
pub fn lenient<T>(json: &str) -> (T, Diagnostics)
where
    T: Component<Set = EntityComponent>,
{
    let (value, d) = read_as::<T>(json, ConvertMode::Lenient);
    assert!(!d.has_errors(), "the lenient conversion never errs: {d:?}");
    (
        value.unwrap_or_else(|| panic!("{} was dropped: {d:?}", T::NAME)),
        d,
    )
}

/// The value as JSON, written the way documents are.
pub fn write<T: bedrock_addon_json::ToJson>(value: &T) -> Value {
    let text = to_text(value).expect("writes");
    bedrock_addon_json::from_str_jsonc(&text).expect("the writer's JSON reads back")
}

/// [`write`] with the unknown members a read kept (paths below the value).
pub fn write_with<T: bedrock_addon_json::ToJson>(
    value: &T,
    unknown: &bedrock_addon_json::Unknown,
) -> Value {
    let out = {
        let mut out = Vec::new();
        bedrock_addon_core::document::write_json_with(
            value,
            unknown,
            &mut out,
            bedrock_addon_json::WriteStyle::default(),
        )
        .expect("writes");
        out
    };
    bedrock_addon_json::parse::parse_bytes(&out, bedrock_addon_json::parse::Options::default())
        .expect("the writer's JSON reads back")
}

/// Strict read, write, strict read again: the two values are equal; returns the first.
pub fn round_trip<T>(json: &str) -> T
where
    T: Component<Set = EntityComponent> + bedrock_addon_json::ToJson + PartialEq + std::fmt::Debug,
{
    let (first, _) = strict::<T>(json);
    let text = to_text(&first).expect("writes");
    let (second, _) = strict::<T>(&text);
    assert_eq!(first, second, "{} round trip through {text}", T::NAME);
    first
}

/// Whether `d` holds a finding of `code` (by variant) at `path`.
pub fn has(d: &Diagnostics, code: fn(&Code) -> bool, severity: Severity, path: &str) -> bool {
    d.iter().any(|f| {
        code(&f.code) && f.severity == severity && f.location.json_path.to_string() == path
    })
}

/// Reads an older shape strictly through its own parse.
pub fn older<T>(
    read: fn(
        JsonSlice<'_>,
        ConvertMode,
        &LoadContext,
        &mut bedrock_addon_core::diagnostic::Diagnostics,
    ) -> Option<T>,
    text: &str,
) -> (Option<T>, bedrock_addon_core::diagnostic::Diagnostics) {
    let mut d = bedrock_addon_core::diagnostic::Diagnostics::default();
    let value = read(
        JsonSlice { text, offset: 0 },
        ConvertMode::Strict,
        &LoadContext::detached(),
        &mut d,
    );
    (value, d)
}

// ---- the Molang passes ----

/// The Molang context of a document at 1.26.0 in a pack at `min_engine_version`.
pub fn pack(min_engine_version: [u16; 3]) -> MolangContext {
    let [major, minor, patch] = min_engine_version;
    MolangContext::new(
        Some(&MinEngineVersion::new(major, minor, patch)),
        ExperimentMask::empty(),
        &FormatVersionInput::parse("1.26.0").expect("a version"),
        None,
    )
}

/// Pass 1 (reader check, context version) and, with the `molang` feature, pass 2 (compile).
pub fn passes<T: MolangFields>(value: &mut T, cx: &MolangContext) -> Diagnostics {
    let base = Location::new(None, None, JsonPath::new(), None);
    let mut d = Diagnostics::default();
    pass_one(value, cx, &base, &mut d);
    #[cfg(feature = "molang")]
    bedrock_addon_core::molang::check_fields(
        value,
        &bedrock_addon_core::molang::MolangCheck::new(),
        bedrock_addon_core::molang::Side::Server,
        cx,
        &base,
        &mut d,
    );
    d
}

/// The compiler's codes behind the `InvalidMolang` / `MolangLint` findings, with severities.
#[cfg(feature = "molang")]
pub fn molang_codes(d: &Diagnostics) -> Vec<(Severity, bedrock_addon_core::molang::DiagCode)> {
    use bedrock_addon_core::diagnostic::DiagnosticDetail;
    d.iter()
        .filter_map(|f| match f.detail.as_deref() {
            Some(DiagnosticDetail::Molang(m)) => Some((f.severity, m.code())),
            _ => None,
        })
        .collect()
}

/// A detached load context with the compile check, the pack at Molang 13.
#[cfg(feature = "molang")]
pub fn checking() -> bedrock_addon_core::load::LoadContext {
    let mut cx = bedrock_addon_core::load::LoadContext::detached();
    cx.molang = Some(std::sync::Arc::new(
        bedrock_addon_core::molang::MolangCheck::new(),
    ));
    cx
}

// ---- a component read inside a document ----

/// The text of `engine/<name>`: an input of the game's own actor component tests.
pub fn engine(name: &str) -> String {
    fixture(&format!("engine/{name}"))
}

/// A document at `version` whose `components` hold `key` with `value` (JSON text): the
/// game's snippet wrapper (`_make<X>ActorJson`).
pub fn wrapped(version: &str, key: &str, value: &str) -> String {
    doc(
        version,
        &format!(
            r#"{{"description": {{"identifier": "test:mob"}}, "components": {{"{key}": {value}}}}}"#
        ),
    )
}

/// The `components` of `text` as the newest struct writes them back, with the findings.
pub fn written_components(text: &str) -> (Value, Diagnostics) {
    // A refused document (an error at the typed version) has nothing
    // written back; an absence asserted on it would hold for any member, so it is a failure.
    let outcome = outcome(text, &cx());
    let Some(bedrock_addon_core::versioning::Loaded::Stable(_)) = &outcome.value else {
        panic!("the entity is refused: {:#?}", outcome.diagnostics);
    };
    let (entity, found) = stable(text, &cx());
    let written = json(&entity.to_json().expect("the entity writes"));
    let components = written
        .as_object()
        .and_then(|o| o.get("minecraft:entity"))
        .and_then(Value::as_object)
        .and_then(|e| e.get("components"))
        .cloned()
        .expect("components are written");
    (components, found)
}

/// Component `key` of `components`.
pub fn member(components: &Value, key: &str) -> Value {
    components
        .as_object()
        .and_then(|o| o.get(key))
        .cloned()
        .unwrap_or_else(|| panic!("{key} is written: {components:?}"))
}

/// The written component `key` of a wrapped document, asserting no warning or error.
pub fn written(version: &str, key: &str, value: &str) -> Value {
    let (components, found) = written_components(&wrapped(version, key, value));
    assert!(quiet(&found), "{version} {key} {value}: {found:#?}");
    member(&components, key)
}

/// Whether `found` has no warning and no error (an information, such as an unresolved
/// reference outside a pack, is allowed).
pub fn quiet(found: &Diagnostics) -> bool {
    !found.iter().any(|f| f.severity >= Severity::Warning)
}

/// Whether `found` has a finding of `code` at `severity` at a path ending in `tail`.
pub fn told(found: &Diagnostics, code: &str, severity: Severity, tail: &str) -> bool {
    found.iter().any(|f| {
        f.code.id() == code
            && f.severity == severity
            && f.location.json_path.to_string().ends_with(tail)
    })
}

/// Whether every member of `expected` (an object) is in `actual` with the same value, at
/// every level of nested objects; lists are compared whole.
pub fn has_members(actual: &Value, expected: &Value) -> bool {
    match (actual.as_object(), expected.as_object()) {
        (Some(actual), Some(expected)) => expected.iter().all(|(key, value)| {
            actual
                .get(key.as_str())
                .is_some_and(|found| has_members(found, value))
        }),
        _ => actual == expected,
    }
}

/// Asserts that the written `key` of a wrapped document at `version` holds the members of
/// `expected` (JSON text), with no warning or error.
pub fn assert_members(version: &str, key: &str, value: &str, expected: &str) {
    let found = written(version, key, value);
    assert!(
        has_members(&found, &json(expected)),
        "{version} {key}: {found:?} lacks {expected}"
    );
}

/// The member at `path` (keys joined by `/`) of the written component `key`.
pub fn at(component: &Value, path: &str) -> Option<Value> {
    let mut node = component.clone();
    for key in path.split('/') {
        node = if let Ok(i) = key.parse::<usize>() {
            node.as_array()?.get(i)?.clone()
        } else {
            node.as_object()?.get(key)?.clone()
        };
    }
    Some(node)
}

/// An error of code `code` whose path ends in `tail` is told for the document at `version`
/// (`InvalidType` is a value of the wrong JSON type; `InvalidValue` a value
/// outside the typed reader's constraint; `InvalidEnumValue` a name outside the enum).
pub fn assert_error_at(version: &str, key: &str, value: &str, tail: &str, code: &str) {
    let found = outcome(&wrapped(version, key, value), &cx()).diagnostics;
    assert!(
        found.iter().any(|f| f.severity == Severity::Error
            && f.code.id() == code
            && f.location.json_path.to_string().ends_with(tail)),
        "{version} {key} {value}: no {code} error at {tail}: {found:#?}"
    );
}

/// Whether `entity` holds component `T`, in `components` or in a component group.
pub fn somewhere<T>(entity: &bedrock_addon_family_entity_server::Entity) -> bool
where
    T: bedrock_addon_core::document::Component<
            Set = bedrock_addon_family_entity_server::component::EntityComponent,
        >,
{
    entity.components.get::<T>().is_some()
        || entity
            .component_groups
            .values()
            .any(|group| group.components.get::<T>().is_some())
}

/// The eleven entity files of vanilla's `vanilla_1.26.60` pack, copied from the 1.26.60 game
/// files: every file at `format_version` 1.26.60.
pub const VANILLA_1_26_60: [&str; 11] = [
    "cushion",
    "fireball",
    "fox",
    "horse",
    "llama",
    "ocelot",
    "sheep",
    "shulker",
    "strider",
    "trader_llama",
    "zombie_nautilus",
];

/// The newest struct of vanilla 1.26.60's entity file `name`.
pub fn vanilla_1_26_60(name: &str) -> Entity {
    stable(
        &crate::common::fixture(&format!("vanilla/{name}.json")),
        &cx(),
    )
    .0
}

/// The five opted-in components whose legacy reader is a schema reader, each with a value of
/// a type its reader does not take, nested where the schema nests it: the member, its path below
/// the component, and the allowed types the game lists.
pub const SCHEMA_READER_NESTED: [(&str, &str, &str, &str); 5] = [
    (
        "minecraft:healable",
        r#"{"items": [{"item": "minecraft:apple"},
                      {"item": "minecraft:golden_apple", "heal_amount": 4,
                       "effects": [{"name": "regeneration", "amplifier": "bad", "chance": 0.5}]}]}"#,
        "items/1/effects/0/amplifier",
        " 'int'",
    ),
    (
        "minecraft:rideable",
        r#"{"seat_count": 2, "seats": [{"position": [0, 1, 0], "min_rider_count": "two", "max_rider_count": 2}]}"#,
        "seats/0/min_rider_count",
        " 'int'",
    ),
    (
        "minecraft:shareables",
        r#"{"items": [{"item": "minecraft:apple", "priority": "high", "max_amount": 3}]}"#,
        "items/0/priority",
        " 'int'",
    ),
    (
        "minecraft:economy_trade_table",
        r#"{"display_name": "x", "table": 5}"#,
        "table",
        " 'string'",
    ),
    (
        "minecraft:timer",
        r#"{"looping": false, "random_time_choices": [{"value": 2, "weight": "heavy"}]}"#,
        "random_time_choices/0/weight",
        " 'int'",
    ),
];

/// The components whose legacy reader reads a range from an object's `range_min` /
/// `range_max`: the component, the range member, and what the component needs beside it.
pub const LEGACY_RANGES: [(&str, &str, &str); 4] = [
    (
        "minecraft:timer",
        "time",
        r#", "time_down_event": {"event": "demo:go"}"#,
    ),
    ("minecraft:movement.jump", "jump_delay", ""),
    ("minecraft:attack", "damage", ""),
    ("minecraft:economy_trade_table", "cured_discount", ""),
];

/// The written components and the findings of a 1.26.50 document whose component `key` holds
/// `member_key: range` and the members `beside`.
pub fn legacy_range(
    key: &str,
    member_key: &str,
    range: &str,
    beside: &str,
) -> (Value, Diagnostics) {
    written_components(&wrapped(
        "1.26.50",
        key,
        &format!(r#"{{"{member_key}": {range}{beside}}}"#),
    ))
}

/// The components whose legacy reader is hand-written, each with a nested value of another type
/// than its reader takes: the component, its value, the member kept and its value, and the path
/// of the value of another type.
pub const HAND_WRITTEN_LEGACY: [(&str, &str, &str, &str, &str); 2] = [
    (
        "minecraft:transformation",
        r#"{"into": "minecraft:villager", "delay": {"value": 5, "block_radius": "far"}}"#,
        "delay/value",
        "5",
        "minecraft:transformation/delay/block_radius",
    ),
    (
        "minecraft:spell_effects",
        r#"{"add_effects": [{"effect": "speed", "duration": 5, "amplifier": "bad"}]}"#,
        "add_effects/0/duration",
        "5",
        "minecraft:spell_effects/add_effects/0/amplifier",
    ),
];

/// Vectors written as an object that leaves a coordinate out: the version, the component, its
/// value, the path of the vector in the file and its path in the write-back.
pub const VECTORS_MISSING_A_COORDINATE: [(&str, &str, &str, &str, &str); 6] = [
    (
        "1.26.60",
        "minecraft:rideable",
        r#"{"seats": [{"position": {"y": 1}}]}"#,
        "minecraft:rideable/seats/0/position",
        "seats/0/position",
    ),
    (
        "1.16.0",
        "minecraft:rideable",
        r#"{"seats": {"position": {}}}"#,
        "minecraft:rideable/seats/position",
        "seats/0/position",
    ),
    (
        "1.26.60",
        "minecraft:teleport",
        r#"{"random_teleport_cube": {"x": 4, "z": 4}}"#,
        "minecraft:teleport/random_teleport_cube",
        "random_teleport_cube",
    ),
    (
        "1.26.50",
        "minecraft:trail",
        r#"{"spawn_offset": {}}"#,
        "minecraft:trail/spawn_offset",
        "offset",
    ),
    (
        "1.26.70",
        "minecraft:trail",
        r#"{"offset": {"y": 1}}"#,
        "minecraft:trail/offset",
        "offset",
    ),
    (
        "1.26.70",
        "minecraft:teleport",
        r#"{"target_teleport_offset": {"x": 4}}"#,
        "minecraft:teleport/target_teleport_offset",
        "target_teleport_offset",
    ),
];

/// A `transformation` whose `delay` is a string.
pub const TRANSFORMATION_WITH_A_STRING_DELAY: &str =
    r#"{"into": "minecraft:pig", "delay": "soon"}"#;

/// An `anger_level` with one sound and its condition.
pub const ANGER_LEVEL: &str = r#"{"max_anger": 150, "angry_threshold": 80, "remove_targets_below_angry_threshold": true,
    "angry_boost": 20, "anger_decrement_interval": 1,
    "default_annoyingness": 35, "default_projectile_annoyingness": 10,
    "on_increase_sounds": [{"sound": "listening", "condition": "query.anger_level(this) >= 40"}],
    "nuisance_filter": {"all_of": [{"test": "is_family", "subject": "other", "operator": "not", "value": "warden"}]}}"#;

/// The `minecraft:` marker that the step of an upgrade inserts reads as written there, `{}`,
/// and writes back the same.
pub fn inserted_marker<T>()
where
    T: Component<Set = EntityComponent> + bedrock_addon_json::ToJson + PartialEq + std::fmt::Debug,
{
    let marker = round_trip::<T>("{}");
    assert_eq!(write(&marker), json("{}"));
}

/// The first and second chances, the second count and the findings of a `projectile` whose
/// `on_hit.spawn_chance` is `spawn` (the members, JSON text without the braces), read by the
/// lenient conversion.
pub fn legacy_spawn_chances(spawn: &str) -> (f32, f32, i32, Diagnostics) {
    use bedrock_addon_family_entity_server::component::Projectile;
    let (value, d) =
        lenient::<Projectile>(&format!(r#"{{"on_hit": {{"spawn_chance": {{{spawn}}}}}}}"#));
    let spawn = value
        .on_hit
        .and_then(|o| o.spawn_chance)
        .expect("spawn_chance");
    (
        spawn.first_spawn_chance,
        spawn.second_spawn_chance,
        spawn.second_spawn_count,
        d,
    )
}
