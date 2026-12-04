//! Helpers of the tests of the AI goals: a goal row's parse, strict and lenient, a goal read
//! through an entity document of a given format version, the round trip of a goal, the goal
//! fixtures, and the findings by code and path.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::Component;
use bedrock_addon_core::load::{Experiment, LoadContext};
use bedrock_addon_core::schema::GoalVisitor;
use bedrock_addon_core::shared::EventTrigger;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{ConvertMode, LoadOutcome};
use bedrock_addon_family_entity_server::Entity;
use bedrock_addon_family_entity_server::component::{EntityComponent, WitherTargetHighestDamage};
use bedrock_addon_json::{JsonSlice, Value, to_text};

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::json::strict as json;

/// `(key, first typed format version, round trip)` of one goal.
pub type Goal = (&'static str, (u16, u16, u16), RoundTrip);

/// Parses a goal's JSON, writes it, parses the written text strictly and requires the same
/// value; returns the findings of the first parse, or `None` when the first parse dropped it.
pub type RoundTrip = fn(&str, &str, ConvertMode) -> Option<Diagnostics>;

/// The goal row `key` parses `json` in `mode`: the component (if kept) and the findings.
pub fn parse(key: &str, json: &str, mode: ConvertMode) -> (Option<EntityComponent>, Diagnostics) {
    let row = EntityComponent::TABLE
        .get(key)
        .unwrap_or_else(|| panic!("{key} has a row"));
    let mut d = Diagnostics::default();
    let value = (row.parse)(JsonSlice::new(json), mode, &LoadContext::detached(), &mut d);
    (value, d)
}

/// [`parse`], strict.
pub fn strict(key: &str, json: &str) -> (Option<EntityComponent>, Diagnostics) {
    parse(key, json, ConvertMode::Strict)
}

/// [`parse`], lenient.
pub fn lenient(key: &str, json: &str) -> (Option<EntityComponent>, Diagnostics) {
    parse(key, json, ConvertMode::Lenient)
}

/// The goal of type `T` the row `key` reads from `json` in `mode`, and the findings.
pub fn goal<T: Component<Set = EntityComponent>>(
    key: &str,
    json: &str,
    mode: ConvertMode,
) -> (Option<T>, Diagnostics) {
    let (value, d) = parse(key, json, mode);
    let value =
        value.map(|v| T::try_from_set(v).unwrap_or_else(|_| panic!("{key} is a {}", T::NAME)));
    (value, d)
}

/// The goal of type `T` the lenient conversion reads from `json`; no errors allowed.
pub fn converted<T: Component<Set = EntityComponent>>(key: &str, json: &str) -> (T, Diagnostics) {
    let (value, d) = goal::<T>(key, json, ConvertMode::Lenient);
    assert!(errors(&d).is_empty(), "{key}: {d:?}");
    (value.unwrap_or_else(|| panic!("{key} is kept: {d:?}")), d)
}

/// The goal of type `T` that an entity document of format version `version` reads from `json`
/// under `key`, and the findings at or below `minecraft:entity/components/<key>`, with paths
/// relative to the goal (the versioned goal parse is the document's own). An error
/// rejects the document, so the goal is then `None`.
pub fn at_version<T: Component<Set = EntityComponent>>(
    key: &str,
    json: &str,
    version: (u16, u16, u16),
) -> (Option<T>, Diagnostics) {
    let (major, minor, patch) = version;
    let outcome = entity_with_components(
        &format!("{major}.{minor}.{patch}"),
        &format!(r#""{key}": {json}"#),
        &LoadContext::detached(),
    );
    let prefix = format!("minecraft:entity/components/{key}");
    let mut d = Diagnostics::default();
    for mut finding in outcome.diagnostics.iter().cloned() {
        let json_path = finding.location.json_path.to_string();
        let Some(rest) = json_path.strip_prefix(&prefix) else {
            continue;
        };
        let Some(rest) = rest.strip_prefix('/').or(rest.is_empty().then_some("")) else {
            continue;
        };
        let mut relative = bedrock_addon_json::JsonPath::new();
        for segment in rest.split('/').filter(|s| !s.is_empty()) {
            match segment.parse::<usize>() {
                Ok(index) => relative.push_index(index),
                Err(_) => relative.push(segment),
            }
        }
        finding.location.json_path = relative;
        d.push(finding);
    }
    // And the goal's unknown members, below it.
    let at = bedrock_addon_json::JsonPath::of_keys(["minecraft:entity", "components", key]);
    for (path, member, value) in outcome.diagnostics.unknown().iter() {
        if let Some(below) = path.strip_prefix(&at) {
            d.unknown_mut().put(&below, member, value.clone());
        }
    }
    let value = match outcome.value {
        Some(bedrock_addon_core::versioning::Loaded::Stable(mut entity)) => {
            entity.components.remove::<T>()
        }
        _ => None,
    };
    (value, d)
}

/// Loads an entity document of `version` (`demo:goal`) whose `components` hold `components`
/// (JSON members, without the braces) in the load context `cx`.
pub fn entity_with_components(
    version: &str,
    components: &str,
    cx: &LoadContext,
) -> LoadOutcome<Entity> {
    let text = format!(
        r#"{{"format_version": "{version}", "minecraft:entity": {{"description": {{"identifier": "demo:goal"}}, "components": {{{components}}}}}}}"#
    );
    bedrock_addon_core::versioning::load::<Entity>(JsonSlice::new(&text), cx)
}

/// A load context with the Brain Prototype experiment on.
pub fn brain_context() -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.experiments.insert(Experiment::BrainPrototype);
    cx
}

/// The round trip of goal type `T` (see [`RoundTrip`]): the written goal is a document at the
/// newest version, so it is read back strictly, without errors, and writes the same text; a
/// goal read strictly reads back equal.
pub fn round_trip<T>(key: &str, json: &str, mode: ConvertMode) -> Option<Diagnostics>
where
    T: Component<Set = EntityComponent> + bedrock_addon_json::ToJson + PartialEq + std::fmt::Debug,
{
    let (value, d) = goal::<T>(key, json, mode);
    let value = value?;
    let written = to_text(&value).unwrap_or_else(|e| panic!("{key} writes: {e}"));
    let (again, d2) = goal::<T>(key, &written, ConvertMode::Strict);
    assert!(
        errors(&d2).is_empty(),
        "{key}: the written goal reads back without errors: {d2:?}\n{written}"
    );
    let again = again.unwrap_or_else(|| panic!("{key}: the written goal reads back\n{written}"));
    let rewritten = to_text(&again).unwrap_or_else(|e| panic!("{key} writes: {e}"));
    assert_eq!(
        rewritten, written,
        "{key}: the written goal writes the same text"
    );
    if matches!(mode, ConvertMode::Strict) {
        assert_eq!(
            again, value,
            "{key}: the written goal reads back equal\n{written}"
        );
    }
    Some(d)
}

/// `(key, first typed, round trip)` for every `minecraft:behavior.*` goal typed by 1.26.50,
/// sorted by key: each goal's row (or its hand-listed `goals!` line) gives its key, its typed
/// version and its type.
pub fn goals() -> Vec<Goal> {
    /// The goals a round trip can read strictly.
    struct Collect(Vec<Goal>);

    impl GoalVisitor<EntityComponent> for Collect {
        fn goal<T>(&mut self, key: &'static str, typed: FormatVersion)
        where
            T: Component<Set = EntityComponent>
                + bedrock_addon_json::ToJson
                + PartialEq
                + std::fmt::Debug,
        {
            // The round trip reads the written goal strictly as of 1.26.50, the newest version
            // a goal's typed read has rules for: the goals typed after it and the Brain's
            // memory goals and sensors stay out.
            if key.starts_with("minecraft:behavior.") && typed <= FormatVersion::new(1, 26, 50) {
                self.0.push((
                    key,
                    (typed.major, typed.minor, typed.patch),
                    round_trip::<T>,
                ));
            }
        }
    }

    let mut out = Collect(Vec::new());
    bedrock_addon_family_entity_server::goal::visit_goals(&mut out);
    out.0.sort_by_key(|(key, ..)| *key);
    out.0
}

/// The members of fixture `name` (under `tests/fixtures/goal/`), each as its key
/// and its value's JSON text, in file order.
pub fn fixture(name: &str) -> Vec<(String, String)> {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join("goal")
        .join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let json: Value = bedrock_addon_json::from_str_jsonc(&text)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    json.as_object()
        .expect("a fixture is an object")
        .iter()
        .map(|(key, value)| {
            let text = bedrock_addon_json::compact_text(value).expect("a fixture value writes");
            (key.as_str().to_owned(), text)
        })
        .collect()
}

/// The JSON text of member `key` of fixture `name`.
pub fn fixture_member(name: &str, key: &str) -> String {
    fixture(name)
        .into_iter()
        .find(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("{name} has {key}"))
        .1
}

/// The vanilla 1.26.60 entity files (`tests/fixtures/vanilla/<name>.json`) that hold a goal
/// typed at 1.26.60.
pub const VANILLA_1_26_60_WITH_TYPED_GOALS: [&str; 8] = [
    "fox",
    "horse",
    "llama",
    "trader_llama",
    "ocelot",
    "sheep",
    "strider",
    "zombie_nautilus",
];

/// Each typed memory goal with the members of its own it needs.
pub const MEMORY_GOALS: [(&str, &str); 4] = [
    (
        "minecraft:memory_behavior.look_at_entity",
        r#""look_distance": 6, "target_entity": "demo:player""#,
    ),
    (
        "minecraft:memory_behavior.follow_target",
        r#""target_memory": "demo:parent", "min_range": 1.5"#,
    ),
    (
        "minecraft:memory_behavior.move_to_position",
        r#""memory": "demo:spot""#,
    ),
    ("minecraft:memory_behavior.wait", r#""priority": 1"#),
];

/// The keys of the ram and jump memory goals (a `.<name>` family each) and the ram charge
/// sensor, typed from 1.26.50 with the Brain Prototype.
pub const RAM_AND_JUMP_BRAIN_KEYS: [&str; 4] = [
    "minecraft:memory_behavior.jump_to_block.hop",
    "minecraft:memory_behavior.prepare_ram_attack.ram",
    "minecraft:memory_behavior.ram_attack.ram",
    "minecraft:memory_sensor.find_ram_charge_position",
];

/// A 1.26.50 entity with the Brain Prototype that holds each of [`RAM_AND_JUMP_BRAIN_KEYS`],
/// and its findings; panics when it is rejected.
pub fn ram_and_jump_brain_goals_at_1_26_50() -> (Entity, Diagnostics) {
    let all = r#""minecraft:memory_behavior.jump_to_block.hop": {"priority": 1, "target_blockpos_memory": "jump_target", "jump_velocity_memory": "jump_velocity", "on_complete": [{"event": "demo:landed"}]},
        "minecraft:memory_behavior.prepare_ram_attack.ram": {"priority": 2, "target_entity_memory": "target", "target_position_memory": "target_pos", "on_entity_moved": [{"event": "demo:moved"}]},
        "minecraft:memory_behavior.ram_attack.ram": {"priority": 3, "ram_position_memory": "ram_pos", "knockback_force": 2.5, "on_collide": [{"event": "demo:hit"}]},
        "minecraft:memory_sensor.find_ram_charge_position": {"sensor_entries": [{"target_entity_memory": "target", "charge_position_memory": "charge", "min_ram_distance": 3}]}"#;
    let outcome = entity_with_components("1.26.50", all, &brain_context());
    let Some(bedrock_addon_core::versioning::Loaded::Stable(entity)) = outcome.value else {
        panic!("{:#?}", outcome.diagnostics);
    };
    (entity, outcome.diagnostics)
}

/// `entity_types` with one mob descriptor that writes every member.
pub const ENTITY_TYPES_WITH_EVERY_MEMBER: &str = r#"{"entity_types": [{"check_if_outnumbered": true, "cooldown": 2,
    "filters": {"test": "is_family", "subject": "other", "value": "monster"}, "max_dist": 8,
    "max_flee": 4, "max_height": 2, "must_see": true, "must_see_forget_duration": 5,
    "priority": 1, "reevaluate_description": true, "sprint_speed_multiplier": 1.5,
    "walk_speed_multiplier": 0.5}]}"#;

/// One member out of its schema bound per row: `(key, json, member)`.
pub const OUT_OF_BOUNDS: [(&str, &str, &str); 10] = [
    (
        "minecraft:behavior.breed",
        r#"{"priority": -1}"#,
        "priority",
    ),
    (
        "minecraft:behavior.aquatic_charge_attack",
        r#"{"charge_speed": 0.01}"#,
        "charge_speed",
    ),
    (
        "minecraft:behavior.transport_items",
        r#"{"max_stack_size": 65}"#,
        "max_stack_size",
    ),
    (
        "minecraft:behavior.transport_items",
        r#"{"max_stack_size": 0}"#,
        "max_stack_size",
    ),
    (
        "minecraft:behavior.transport_items",
        r#"{"interaction_time": -1}"#,
        "interaction_time",
    ),
    (
        "minecraft:behavior.look_at_player",
        r#"{"angle_of_view_horizontal": 361}"#,
        "angle_of_view_horizontal",
    ),
    (
        "minecraft:behavior.look_at_player",
        r#"{"probability": 1.5}"#,
        "probability",
    ),
    (
        "minecraft:behavior.dragonstrafeplayer",
        r#"{"view_angle": 0}"#,
        "view_angle",
    ),
    (
        "minecraft:behavior.nearest_attackable_target",
        r#"{"scan_interval": 0}"#,
        "scan_interval",
    ),
    (
        "minecraft:behavior.jump_to_block",
        r#"{"search_width": 16}"#,
        "search_width",
    ),
];

/// The event a trigger names, if any.
pub fn event(trigger: Option<&EventTrigger>) -> Option<&str> {
    trigger.and_then(|t| t.event.as_deref())
}

/// The findings at error level that refuse the document (a kept error is not one).
pub fn errors(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.iter().filter(|d| d.rejects()).collect()
}

/// The finding with `code` (by variant) at `path`, if any.
pub fn finding<'d>(d: &'d Diagnostics, code: &str, path: &str) -> Option<&'d Diagnostic> {
    d.iter()
        .find(|d| d.code.id() == code && d.location.json_path.to_string() == path)
}

/// Asserts there is a finding with `code` at `path` and `severity`.
#[track_caller]
pub fn assert_finding(d: &Diagnostics, code: &str, path: &str, severity: Severity) {
    let found = d.iter().any(|f| {
        f.code.id() == code && f.location.json_path.to_string() == path && f.severity == severity
    });
    assert!(found, "{code} ({severity:?}) at {path} in {d:?}");
}

/// Every finding as `(code, severity, path)`.
pub fn findings(d: &Diagnostics) -> Vec<(&'static str, Severity, String)> {
    d.iter()
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect()
}

/// `wither_target_highest_damage`, the component whose mob descriptor and control flags are
/// the goals' twins, read from `json` in `mode`.
pub fn wither(json: &str, mode: ConvertMode) -> (Option<WitherTargetHighestDamage>, Diagnostics) {
    goal::<WitherTargetHighestDamage>(WitherTargetHighestDamage::NAME, json, mode)
}

/// The value as JSON, written the way documents are.
pub fn written_json<T: bedrock_addon_json::ToJson>(value: &T) -> Value {
    let text = to_text(value).expect("writes");
    bedrock_addon_json::from_str_jsonc(&text).expect("the writer's JSON reads back")
}

/// [`written_json`] with the unknown members a read kept (paths below the value).
pub fn written_json_with<T: bedrock_addon_json::ToJson>(
    value: &T,
    unknown: &bedrock_addon_json::Unknown,
) -> Value {
    let mut out = Vec::new();
    bedrock_addon_core::document::write_json_with(
        value,
        unknown,
        &mut out,
        bedrock_addon_json::WriteStyle::default(),
    )
    .expect("writes");
    bedrock_addon_json::parse::parse_bytes(&out, bedrock_addon_json::parse::Options::default())
        .expect("the writer's JSON reads back")
}
