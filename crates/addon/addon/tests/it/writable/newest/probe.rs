//! The probe of one document type: the judgement of each replaced value and the audit of
//! the type's documents.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bedrock_addon::diagnostic::{Diagnostic, Phase, Severity};
use bedrock_addon::json::Value;
use bedrock_addon::storage::PackPath;
use bedrock_addon::version::{FormatVersion, FormatVersionInput};

use crate::writable::places::{
    Kind, Node, Outcome, code, is_its_reading, kinds, leaves, lookup, nodes, non_strict_readings,
    number, parse, path_of, same_float, scalar, without, writes_its_reading,
};

use super::documents_of_the_probe::documents_of_the_probe;
use super::vanilla_files::vanilla_sample;

/// The numbers of one corpus file probed at most.
const NUMBERS_PER_FILE: usize = 200;
/// The places of one signature probed at most, over a family's corpus files.
const PER_SIGNATURE: usize = 2;
/// The bytes of probe text a family's corpus half loads at most (each text is loaded, its
/// written form loaded again).
const BUDGET: usize = 24 << 20;

/// What a number is replaced by.
const NUMBERS: &[&str] = &[
    "1e39",
    "-1e39",
    "1e999",
    "-1e999",
    "4294967296",
    "-2147483649",
    "0.5",
    "-1",
    "\"7\"",
    "true",
    "null",
];

/// The replacements a float member holds as the nearest `f32`, each with a second number that
/// is another `f32` (see `judge`).
const TWINS: &[(&str, &str)] = &[("4294967296", "4294968296"), ("-2147483649", "-2147484649")];

/// Places where the invariant does not hold for a recorded reason: the family, the file, the
/// end of the place's path (indices as `*`), the replacement (`*` for all) and the reason.
const EXEMPT: &[(&str, &str, &str, &str, &str)] = &[
    // A filter subject written as vanilla's number (`7`) is the subject of that number
    // (`damager`; vanilla's own re-serialised files write numbers) and is written
    // by its name: the same subject in the form the family writes.
    ("entity", "*", "/target", "7", "subject written by name"),
    // The same member under its other name: `subject` of a filter (16 places of
    // `villager_v2.json` alone, which the caps of the corpus sample left out).
    ("entity", "*", "/subject", "7", "subject written by name"),
    // A legacy quantity written as a text is a range (`"2-4"`, `"7"`), which the upgrade to
    // the newest format writes as `{"min": 7, "max": 7}`: the same quantity in the form
    // the newest format has.
    (
        "trade_table",
        "*",
        "/quantity",
        "\"7\"",
        "quantity written as a range",
    ),
    // A legacy group without `num_to_select` (a `null` is none) selects every trade, -1; the
    // newest format's default is 0, so the upgrade writes the -1.
    (
        "trade_table",
        "*",
        "groups/*/num_to_select",
        "null",
        "default selection count written",
    ),
    // The legacy particle parser stops at render parameters it cannot read, as the game
    // does; the components (curves, events) it does not get to are each noted where the file
    // has them (`DroppedField` at `particle_effect/components`): told at the member
    // that is lost, which this probe's rule of a finding ABOVE the place does not look at.
    (
        "particle",
        "particles/demo.particle.json",
        "description/basic_render_parameters",
        "7",
        "components after unreadable parameters are lost",
    ),
    (
        "particle",
        "particles/demo.particle.json",
        "description/basic_render_parameters/material",
        "7",
        "components after unreadable parameters are lost",
    ),
    // A cube of a file below 1.26.40 is written with the `pivot` the upgrade gives it, the
    // middle of the cube (`origin + size / 2`): a number beyond a float in `origin` or `size`
    // is held as the largest finite float and told at its element, and the pivot that then
    // moves is the cube's own, no value of the author's beside the member.
    (
        "geometry",
        "*",
        "cubes/*/origin/*",
        "1e39",
        "pivot given by the upgrade",
    ),
    (
        "geometry",
        "*",
        "cubes/*/origin/*",
        "-1e39",
        "pivot given by the upgrade",
    ),
    (
        "geometry",
        "*",
        "cubes/*/origin/*",
        "1e999",
        "pivot given by the upgrade",
    ),
    (
        "geometry",
        "*",
        "cubes/*/origin/*",
        "-1e999",
        "pivot given by the upgrade",
    ),
    (
        "geometry",
        "*",
        "cubes/*/size/*",
        "1e39",
        "pivot given by the upgrade",
    ),
    (
        "geometry",
        "*",
        "cubes/*/size/*",
        "-1e39",
        "pivot given by the upgrade",
    ),
    (
        "geometry",
        "*",
        "cubes/*/size/*",
        "1e999",
        "pivot given by the upgrade",
    ),
    (
        "geometry",
        "*",
        "cubes/*/size/*",
        "-1e999",
        "pivot given by the upgrade",
    ),
];

/// The families whose loaded document may hold entries the load refused with an ERROR and
/// keeps as written, each with its reason: the written text's load may give the errors the
/// text's own load gave, kind for kind (code and path, each known one counted once), and no
/// other. For every other family the written text loads without an error.
///
/// `sound_definitions` is not listed: its two findings of a
/// `sound_definitions` member that is no object are warnings of a document that loads.
const ERRORS_AS_READ: &[(&str, &str)] = &[("block_client", "refused entries kept as written")];

/// The families in which a `null` member is an absent member (an `Option` member
/// reads `null` as none, by the rule of the strict wrappers), so that a `null` put where a
/// number stood, written as no member, is the outcome "absent". The rule is a family's by
/// name: in a family not listed here a `null` that leaves no member and no finding is a
/// fault, and a family is added with the reader that makes it so. Listed are the
/// families whose typed structs read their members as `Option`s; the others
/// refuse a `null`, hold it as written (a kept `Value`), or tell of it.
const NULL_IS_ABSENT: &[&str] = &[
    "atmosphere",
    "behavior_tree",
    "biome",
    "block",
    "block_cereal",
    "biome_client",
    "color_grading",
    "cubemap",
    "entity",
    "feature",
    "flipbook_textures",
    "geometry",
    "item",
    "item_beta",
    "lighting",
    "loot_table",
    "spawn_group",
    "spawn_rules",
    "trade_table",
    "water",
];

/// The families with a document that loads and is not written, for a recorded reason: the
/// family, its reason, and the phase of the warning the load gives at the path the writer
/// refuses at (`NotRepresentable`, `Unsupported`). The outcome is counted as "not written,
/// as the load says".
///
/// Item: a component-based document every component of which the load drops is an item
/// without one, and a text whose `components` name no component the game's routing test
/// knows is the legacy item format to the game: the document has no text. The load says so
/// at `components` in the validate phase (nothing is upgraded: the newest format has the
/// case too), where the writer refuses the item.
///
/// Fog and block are not listed: a block of an older format
/// that breaks a rule only the newest format has is written at its own format version, and a
/// fog file that breaks a rule of its distances or densities is refused at the load in every
/// era (the older schemas hold the same rules), so no text of either probe is left unwritten.
// The finding is matched by its code, its severity (the information of ours), its
// phase, its path and the start of its note, not by any information at the path.
const TOLD_NOT_WRITTEN: &[(&str, &str, Phase, &str, &str)] = &[(
    "item",
    "item without components",
    Phase::Validate,
    "core/invalid_value",
    "no registered component is left",
)];

/// The families whose upgrade writes a Molang value given as `true` as the number it is, 1,
/// each with its reason. The outcome is "held": the written text has to hold exactly 1 at
/// the place.
///
/// Particle: the legacy parser takes a bool where a number or an expression stands; the
/// 1.20.80 reader does not, so the step to it writes the bool as its
/// number. The same value in the form the newest format has.
const BOOL_AS_NUMBER: &[(&str, &str)] = &[("particle", "bool written as number")];

/// The families whose documents below a format version are read by the game's non-strict
/// reader, with that version: a bool and a number read as each other, an integer token by its
/// low bits, a real by its truncation toward zero, silently. The outcome is "held" when the
/// written text holds one of those readings at the place (see [`non_strict_readings`]).
///
/// Block: the block loader reads the cereal-registered
/// descriptions of a document below 1.26.20 with the game's non-strict schema reader
/// (bool, unsigned and float reads); no log on a conversion.
const NON_STRICT_BELOW: &[(&str, FormatVersion)] = &[("block", FormatVersion::new(1, 26, 20))];

// --- the judgement ---------------------------------------------------------------------------

/// The unchanged document: what its load found and the scalars of what it writes.
struct Base {
    findings: Vec<String>,
    /// Each finding in full: its code with its text, its path and its detail.
    texts: Vec<String>,
    leaves: Vec<String>,
    /// What the unchanged document is written as.
    value: Value,
    /// The unchanged document as the author wrote it.
    input: Value,
}

/// The scalars of `value` outside the member at `path`; `None` when it has no such member.
fn leaves_beside(value: &Value, path: &[String]) -> Option<Vec<String>> {
    fn walk(value: &Value, path: &[String], out: &mut Vec<String>) -> bool {
        let Some((first, rest)) = path.split_first() else {
            return true;
        };
        let mut found = false;
        if let Some(object) = value.as_object() {
            for (key, member) in object {
                if key.as_str() == first && !found {
                    found = walk(member, rest, out);
                } else {
                    leaves(member, out);
                }
            }
        } else if let Some(array) = value.as_array() {
            let at = first.parse::<usize>().ok();
            for (index, element) in array.as_slice().iter().enumerate() {
                if Some(index) == at {
                    found = walk(element, rest, out);
                } else {
                    leaves(element, out);
                }
            }
        }
        found
    }
    let mut out = Vec::new();
    walk(value, path, &mut out).then_some(out)
}

/// What the written text loses BESIDE the member a finding is at: the scalars the
/// unchanged document is written with outside the member that `value` is written with fewer
/// of. An element of a list is told of as the list is: a list is one value.
///
/// A family that writes its reading ([`WRITES_ITS_READING`](places::WRITES_ITS_READING)) respells what it reads (`null` as
/// `0.0`, `"true"` as `true`) and keeps a member it does not read as written: what stands
/// beside is held when the written text holds all of it as the family writes it or all of it
/// as the author wrote it.
fn lost_beside(family: &str, base: &Base, node: &Node, value: &Value) -> Vec<String> {
    let lost = lost_beside_of(&base.value, node, value);
    if !lost.is_empty()
        && writes_its_reading(family)
        && lost_beside_of(&base.input, node, value).is_empty()
    {
        return Vec::new();
    }
    lost
}

/// What `value` loses beside the member against `unchanged` (see [`lost_beside`]).
fn lost_beside_of(unchanged: &Value, node: &Node, value: &Value) -> Vec<String> {
    let elements = node.index.iter().rev().take_while(|index| **index).count();
    let unit = &node.path[..node.path.len() - elements];
    let (Some(before), Some(mut after)) =
        (leaves_beside(unchanged, unit), leaves_beside(value, unit))
    else {
        // The member is at another place in one of the texts, or in none: not judged.
        return Vec::new();
    };
    // The version a family writes is no value the written text owes the author.
    let version = unchanged
        .as_object()
        .and_then(|root| root.get("format_version"))
        .and_then(scalar);
    let mut lost: Vec<String> = before
        .into_iter()
        .filter(|leaf| version.as_ref() != Some(leaf))
        .filter(|leaf| match after.iter().position(|held| held == leaf) {
            Some(index) => {
                after.swap_remove(index);
                false
            }
            None => true,
        })
        .collect();
    lost.sort();
    lost.dedup();
    lost
}

/// A finding as one text: its code (with its message), path and detail.
fn finding_text(finding: &bedrock_addon::diagnostic::Diagnostic) -> String {
    format!(
        "{:?} at `{}`: {:?}",
        finding.code, finding.location.json_path, finding.detail
    )
}

/// What reading a text and writing it back gave: the written value, or the outcome's name
/// (`Ok`) or the fault (`Err`) that ends the judgement.
fn written(
    family: &str,
    read: &dyn Fn(&str) -> Outcome,
    text: &str,
) -> Result<(Outcome, Value), Result<&'static str, String>> {
    let ours = read(text);
    if !ours.loaded {
        return Err(Ok("refused"));
    }
    let written = match &ours.written {
        Ok(written) => written.clone(),
        Err(error) => {
            if error.contains("what: Unsupported")
                && TOLD_NOT_WRITTEN
                    .iter()
                    .filter(|(of, _, _, _, _)| *of == family)
                    .any(|(_, _, phase, code, note)| {
                        ours.findings.iter().any(|finding| {
                            // The load's own word that the newest format does not hold
                            // it: an information of ours.
                            finding.severity == Severity::Info
                                && finding.code.id() == *code
                                && matches!(
                                    finding.detail.as_deref(),
                                    Some(bedrock_addon::diagnostic::DiagnosticDetail::Note(text))
                                        if text.starts_with(note)
                                )
                                && finding.phase == *phase
                                && error.contains(&format!("at: {:?},", finding.location.json_path))
                        })
                    })
            {
                return Err(Ok("not written, as the load says"));
            }
            return Err(Err(format!(
                "loads and is not written: {error}; findings {:?}",
                kinds(&ours.findings)
            )));
        }
    };
    let again = read(&written);
    // An error of the written text's load that the load of the text itself did not give. (A
    // document that loads has no error, but for a file that holds entries of its
    // own: `blocks.json` refuses an entry with an error and keeps it as written, and
    // the written file says of that entry what the read one said.)
    // For that file type alone: every other family's written text loads without any error.
    // A kept error of the read is the game's line after which it keeps the
    // document; the written text keeps what was read, so its load says it again.
    let mut known = if ERRORS_AS_READ.iter().any(|(of, _)| *of == family) {
        kinds(&ours.findings)
    } else {
        let kept: Vec<Diagnostic> = ours.findings.iter().filter(|d| d.kept).cloned().collect();
        kinds(&kept)
    };
    // A kept error of the written text's load with the game's text of a kept error of the
    // read is the same line of the game's, wherever the crate places it: the written text
    // drops a value the game reads as absent (a loot pool's `entries` that is no array and
    // the missing member are one test and one line).
    let mut kept_lines: Vec<String> = ours.findings.iter().filter_map(kept_line).collect();
    let errors: Vec<Diagnostic> = again
        .findings
        .iter()
        .filter(|d| d.severity >= Severity::Error)
        .filter(|d| {
            let kind = format!("{} at `{}`", code(d), d.location.json_path);
            if let Some(index) = known.iter().position(|known| *known == kind) {
                known.swap_remove(index);
                return false;
            }
            if let Some(line) = kept_line(d)
                && let Some(index) = kept_lines.iter().position(|kept| *kept == line)
            {
                kept_lines.swap_remove(index);
                return false;
            }
            true
        })
        .cloned()
        .collect();
    if !again.loaded || !errors.is_empty() {
        return Err(Err(format!(
            "the written text does not load without an error: {:?}\n{written}",
            kinds(&errors)
        )));
    }
    if again.written.as_ref() != Ok(&written) {
        return Err(Err(format!(
            "the written text is not what its own reading writes; its findings: {:?}; first difference: {}",
            kinds(&again.findings),
            difference(
                &written,
                again.written.as_deref().unwrap_or("(not written)")
            )
        )));
    }
    let Some(value) = parse(&written) else {
        return Err(Err(format!("the written text is no JSON:\n{written}")));
    };
    Ok((ours, value))
}

/// Where two texts first differ: some characters of each from there.
fn difference(one: &str, other: &str) -> String {
    let same = one
        .bytes()
        .zip(other.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let from = one[..same.min(one.len())]
        .char_indices()
        .rev()
        .nth(40)
        .map_or(0, |(at, _)| at);
    let part = |text: &str| -> String { text[from..].chars().take(160).collect() };
    format!("`{}` then `{}`", part(one), part(other))
}

/// Whether the written text holds the replacement at the place: as it is, as the `1` a
/// number family gives a `true`, as a reading below a family's strict version, or as the
/// nearest `f32` of a float member.
fn held_at_the_place(
    family: &str,
    read: &dyn Fn(&str) -> Outcome,
    template: (&str, &str),
    node: &Node,
    replacement: &str,
    value: &Value,
) -> bool {
    let text = format!("{}{replacement}{}", template.0, template.1);
    let at = lookup(value, &node.path);
    let expected = parse(replacement).and_then(|value| scalar(&value));
    let expected = expected.expect("a replacement is a scalar");
    if at.and_then(scalar).as_ref() == Some(&expected) {
        return true;
    }
    if replacement == "true"
        && BOOL_AS_NUMBER.iter().any(|(of, _)| *of == family)
        && at.and_then(number) == Some(1.0)
    {
        return true;
    }
    if let Some((_, below)) = NON_STRICT_BELOW.iter().find(|(of, _)| *of == family)
        && parse(&text)
            .as_ref()
            .and_then(Value::as_object)
            .and_then(|root| root.get("format_version"))
            .and_then(FormatVersionInput::from_json)
            .and_then(|input| input.version)
            .is_some_and(|version| version < *below)
        && let Some(held) = at.and_then(number)
        && non_strict_readings(replacement).contains(&held)
    {
        return true;
    }
    // A float member holds the nearest `f32` and writes its shortest spelling
    // (`4294967300.0` for `4294967296`). That is told from an integer member saturating at
    // a bound of its type (which is the same `f32`) by a second number 1000 further out: a
    // float holds it as another `f32`, a saturated integer as the same bound.
    if let Some((_, twin)) = TWINS.iter().find(|(of, _)| *of == replacement)
        && let Some(held) = at.and_then(number)
        && same_float(held, replacement)
        && let Ok((_, value)) =
            written(family, read, &format!("{}{twin}{}", template.0, template.1))
        && let Some(other) = lookup(&value, &node.path).and_then(number)
        && same_float(other, twin)
        && !same_float(other, replacement)
    {
        return true;
    }
    false
}

/// Whether the findings of a load of the written text tell of the replacement: at the place,
/// at a member above it, or at one the load drops whole. `Err` when they tell of it at the
/// member alone and the written text loses what stood beside it.
fn told_by_findings(
    family: &str,
    base: &Base,
    node: &Node,
    ours: &Outcome,
    value: &Value,
) -> Result<Option<&'static str>, String> {
    // A finding at the place; or one the unchanged document does not have at an enclosing
    // member.
    let mut known = base.findings.clone();
    let mut known_texts = base.texts.clone();
    let (mut said_here, mut said_above) = (false, false);
    for finding in &ours.findings {
        let at = path_of(finding);
        // At the place: said, unless the unchanged document has the very finding there
        // (the same code, text and path), which then says nothing of the replacement.
        let text = finding_text(finding);
        let unchanged = known_texts.iter().position(|known| *known == text);
        if let Some(index) = unchanged {
            known_texts.swap_remove(index);
        }
        if at == node.path && unchanged.is_none() {
            said_here = true;
            continue;
        }
        let kind = format!("{} at `{}`", code(finding), finding.location.json_path);
        if let Some(index) = known.iter().position(|known| *known == kind) {
            known.swap_remove(index);
        } else if at.starts_with(&node.path) {
            // Below the place, where the family names the member of the long form a short
            // form stands for (`max_stack_size/value`).
            said_here = true;
        } else if !at.is_empty() && node.path.starts_with(&at) {
            // At an enclosing member.
            said_above = true;
        }
    }
    if said_above {
        return Ok(Some("said"));
    }
    if said_here {
        // Told at the member alone: what the written text loses BESIDE the member (a
        // component that goes whole for one member of another type) must be told above it.
        let lost = lost_beside(family, base, node, value);
        if !lost.is_empty() {
            return Err(format!(
                "told at the member alone, and the written text loses {lost:?} beside it; findings: {:?}",
                kinds(&ours.findings)
            ));
        }
        return Ok(Some("said"));
    }
    // Dropped with an enclosing member the load says it drops: a finding at a member above
    // the place that the written text does not have (a loot condition the game does not
    // register is skipped whole, with its warning, whatever its members hold).
    if ours.findings.iter().any(|finding| {
        let at = path_of(finding);
        !at.is_empty()
            && at.len() < node.path.len()
            && node.path.starts_with(&at)
            && lookup(value, &at).is_none()
    }) {
        return Ok(Some("said"));
    }
    Ok(None)
}

/// What became of `text`, which has `replacement` at `node`.
fn judge(
    family: &str,
    read: &dyn Fn(&str) -> Outcome,
    base: &Base,
    template: (&str, &str),
    node: &Node,
    replacement: &str,
) -> Result<&'static str, String> {
    let text = format!("{}{replacement}{}", template.0, template.1);
    let (ours, value) = match written(family, read, &text) {
        Ok(read) => read,
        Err(done) => return done,
    };
    let expected = parse(replacement).and_then(|value| scalar(&value));
    let expected = expected.expect("a replacement is a scalar");
    let at = lookup(&value, &node.path);
    if held_at_the_place(family, read, template, node, replacement, &value) {
        return Ok("held");
    }
    let null_is_absent = replacement == "null" && NULL_IS_ABSENT.contains(&family);
    if null_is_absent
        && node.index.last() == Some(&false)
        && at.is_none()
        && lookup(&value, &node.path[..node.path.len() - 1]).is_some_and(Value::is_object)
    {
        // Absent by the member, not by the family: the `null` is read as the
        // document WITHOUT the member is read. A member whose `null` is written as
        // another text than its absence (a component dropped whole for it, a default put
        // elsewhere) is no absent member, and falls through to the other outcomes.
        let null_at = Node {
            end: node.start + replacement.len(),
            ..node.clone()
        };
        let as_absent = without(&text, &null_at)
            .and_then(|absent| written(family, read, &absent).ok())
            .is_some_and(|(_, absent)| absent == value);
        if as_absent {
            return Ok("absent");
        }
    }
    if let Some(told) = told_by_findings(family, base, node, &ours, &value)? {
        return Ok(told);
    }
    if writes_its_reading(family)
        && let Some(held) = at
        && is_its_reading(replacement, held, lookup(&base.value, &node.path))
    {
        return Ok("written as read");
    }
    // Held at another place: a scalar the unchanged document's written text has not.
    let mut ours_leaves = Vec::new();
    leaves(&value, &mut ours_leaves);
    let mut left = base.leaves.clone();
    for leaf in &ours_leaves {
        match left.iter().position(|known| known == leaf) {
            Some(index) => {
                left.swap_remove(index);
            }
            None if *leaf == expected => return Ok("held elsewhere"),
            None => {}
        }
    }
    // Held at another place by a float member, as the nearest `f32`: told from a saturated
    // integer by the second number, as at the place itself.
    if let Some((_, twin)) = TWINS.iter().find(|(of, _)| *of == replacement)
        && fresh(base, &value)
            .iter()
            .any(|held| same_float(*held, replacement))
        && let Ok((_, value)) =
            written(family, read, &format!("{}{twin}{}", template.0, template.1))
        && fresh(base, &value)
            .iter()
            .any(|other| same_float(*other, twin) && !same_float(*other, replacement))
    {
        return Ok("held elsewhere");
    }
    // A `null` whose member an upgrade step moved: nothing the unchanged document does not
    // write is written, so the member is absent wherever it would be.
    if null_is_absent && node.index.last() == Some(&false) && left.len() < base.leaves.len() {
        let mut new = ours_leaves.clone();
        for leaf in &base.leaves {
            if let Some(index) = new.iter().position(|known| known == leaf) {
                new.swap_remove(index);
            }
        }
        if new.is_empty() {
            return Ok("absent");
        }
    }
    let now = match at {
        None => "nothing".to_owned(),
        Some(at) => bedrock_addon::json::to_text(at)
            .unwrap_or_else(|error| format!("{error:?}"))
            .chars()
            .take(120)
            .collect(),
    };
    Err(format!(
        "the written text holds {now} there and no finding is at the place; findings: {:?}",
        kinds(&ours.findings)
    ))
}

/// The numbers of `value` the unchanged document's written text has not.
fn fresh(base: &Base, value: &Value) -> Vec<f64> {
    let mut all = Vec::new();
    leaves(value, &mut all);
    let mut left = base.leaves.clone();
    all.into_iter()
        .filter(|leaf| match left.iter().position(|known| known == leaf) {
            Some(index) => {
                left.swap_remove(index);
                false
            }
            None => true,
        })
        .filter_map(|leaf| leaf.strip_prefix("n:")?.parse().ok())
        .collect()
}

/// Whether a place is exempt (see [`EXEMPT`]).
fn exempt(family: &str, file: &str, node: &Node, replacement: &str) -> bool {
    let starred = node.starred().join("/");
    EXEMPT.iter().any(|(of, in_file, end, with, _entry)| {
        *of == family
            && (*in_file == "*" || *in_file == file)
            && starred.ends_with(end)
            && (*with == "*" || *with == replacement)
    })
}

/// The counts of a family's test.
#[derive(Default)]
struct Tally {
    texts: usize,
    outcomes: BTreeMap<&'static str, usize>,
    /// Places the caps left out.
    capped: usize,
    faults: Vec<String>,
    /// The faults by signature and replacement.
    kinds: BTreeMap<String, usize>,
    /// Member names the wrong-shape probes have seen.
    names: BTreeSet<String>,
    /// Places probed per signature.
    signatures: HashMap<String, usize>,
    /// Bytes of probe text left.
    budget: usize,
    /// Corpus files the family does not load as they are.
    unread: usize,
    /// The warnings and errors of the corpus files as they are, by code.
    vanilla: BTreeMap<String, usize>,
}

/// The unchanged document written once; `None`, with the fault noted, when that fails. Warnings
/// and errors of a corpus file (`capped`) are counted by code.
fn base_of(
    family: &str,
    file: &str,
    read: &dyn Fn(&str) -> Outcome,
    document: &str,
    capped: bool,
    tally: &mut Tally,
) -> Option<Base> {
    match written(family, read, document) {
        Ok((ours, value)) => {
            if capped {
                for finding in &ours.findings {
                    if finding.severity >= Severity::Warning {
                        let first =
                            tally.vanilla.is_empty() || !tally.vanilla.contains_key(&code(finding));
                        *tally.vanilla.entry(code(finding)).or_default() += 1;
                        if first {
                            println!(
                                "writable-vanilla: {family} | the first {} | {file} | {}",
                                code(finding),
                                finding.location.json_path
                            );
                        }
                    }
                }
            }
            let mut all = Vec::new();
            leaves(&value, &mut all);
            Some(Base {
                findings: kinds(&ours.findings),
                texts: ours.findings.iter().map(finding_text).collect(),
                leaves: all,
                value,
                input: parse(document).unwrap_or(Value::NULL),
            })
        }
        Err(done) => {
            tally.faults.push(format!(
                "{family} | {file} | (the unchanged document) | {}",
                done.err()
                    .unwrap_or_default()
                    .chars()
                    .take(400)
                    .collect::<String>()
            ));
            *tally
                .kinds
                .entry("(the unchanged document)".to_owned())
                .or_default() += 1;
            None
        }
    }
}

/// Probes one document; `capped` for a corpus file.
fn probe(
    family: &str,
    file: &str,
    read: &dyn Fn(&str) -> Outcome,
    document: &str,
    capped: bool,
    tally: &mut Tally,
) {
    let plain = read(document);
    if !plain.loaded {
        assert!(
            capped,
            "{family}: the document does not load: {:?}",
            kinds(&plain.findings)
        );
        if tally.unread == 0 {
            println!(
                "writable-unread: {family} | {file} | {:?}",
                kinds(&plain.findings).iter().take(3).collect::<Vec<_>>()
            );
        }
        tally.unread += 1;
        return;
    }
    let Some(base) = base_of(family, file, read, document, capped, tally) else {
        return;
    };
    let mut numbers = 0;
    for node in nodes(document) {
        let replacements: Vec<&str> = match node.kind {
            Kind::Number => {
                let token = &document[node.start..node.end];
                let integer = !token.contains(['.', 'e', 'E']);
                let spelled = token.parse::<f64>().ok();
                NUMBERS
                    .iter()
                    .copied()
                    .filter(|with| *with != "0.5" || integer)
                    .filter(|with| with.parse::<f64>().ok() != spelled || spelled.is_none())
                    .collect()
            }
            Kind::String => vec!["7"],
            Kind::Object | Kind::Array if !node.path.is_empty() => vec!["7"],
            // A bool (not a `null`, which is no value to replace).
            Kind::Other if &document[node.start..node.end] != "null" => vec!["7"],
            Kind::Object | Kind::Array | Kind::Other => continue,
        };
        if node.kind == Kind::Number {
            if capped {
                numbers += 1;
                let seen = tally.signatures.entry(node.signature()).or_default();
                *seen += 1;
                if numbers > NUMBERS_PER_FILE || *seen > PER_SIGNATURE {
                    tally.capped += 1;
                    continue;
                }
            }
        } else if capped
            && !tally
                .names
                .insert(format!("{:?} {}", node.kind, node.name()))
        {
            // A corpus file: once per member name of the family. A small document is
            // probed at every place.
            continue;
        }
        let template = (&document[..node.start], &document[node.end..]);
        for replacement in replacements {
            if exempt(family, file, &node, replacement) {
                *tally.outcomes.entry("exempt").or_default() += 1;
                continue;
            }
            if capped {
                if tally.budget < document.len() {
                    tally.capped += 1;
                    continue;
                }
                tally.budget -= document.len();
            }
            tally.texts += 1;
            match judge(family, read, &base, template, &node, replacement) {
                Ok(outcome) => *tally.outcomes.entry(outcome).or_default() += 1,
                Err(fault) => {
                    let fault: String = fault.chars().take(400).collect();
                    *tally
                        .kinds
                        .entry(format!("{} <- {replacement}", node.signature()))
                        .or_default() += 1;
                    tally.faults.push(format!(
                        "{family} | {file} | {} | {replacement} | {fault}",
                        node.shown()
                    ));
                }
            }
        }
    }
}

/// The probe of one document type: its small document at `path`, then its corpus files at
/// their own paths. A corpus file the family's context refuses (the `minecraft` namespace
/// outside the base game) is read with `vanilla`, the same context for a base-game pack.
pub(super) fn audit(
    family: &str,
    path: &'static str,
    read: &dyn Fn(&PackPath, &str) -> Outcome,
    vanilla: &dyn Fn(&PackPath, &str) -> Outcome,
    document: &str,
) {
    let mut tally = Tally {
        budget: BUDGET,
        ..Tally::default()
    };
    let at = PackPath::from_static(path);
    for document in std::iter::once(&document).chain(documents_of_the_probe(family)) {
        let read = |text: &str| read(&at, text);
        probe(family, path, &read, document, false, &mut tally);
    }
    let files = vanilla_sample(family);
    let mut loaded = 0;
    for (file, text) in &files {
        let Ok(at) = PackPath::new(file) else {
            continue;
        };
        let before = tally.texts;
        let read = if read(&at, text).loaded {
            read
        } else {
            vanilla
        };
        probe(
            family,
            file,
            &|text| read(&at, text),
            text,
            true,
            &mut tally,
        );
        loaded += usize::from(tally.texts > before);
    }
    let outcomes: Vec<String> = tally
        .outcomes
        .iter()
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    println!(
        "writable: {family} | corpus files {loaded} of {} (not loaded as they are: {}) | texts {} | {} | left out by the caps {} | faults {}",
        files.len(),
        tally.unread,
        tally.texts,
        outcomes.join(", "),
        tally.capped,
        tally.faults.len()
    );
    if !tally.vanilla.is_empty() {
        // What the vanilla files say as they are: a fix of this probe's faults must not add
        // to it.
        let counts: Vec<String> = tally
            .vanilla
            .iter()
            .map(|(code, count)| format!("{code} {count}"))
            .collect();
        println!("writable-vanilla: {family} | {}", counts.join(", "));
    }
    for (kind, count) in &tally.kinds {
        println!("writable-fault: {family} | {kind} | {count}");
    }
    for fault in tally.faults.iter().take(300) {
        let line: String = fault.replace('\n', " ").chars().take(520).collect();
        println!("writable-at: {line}");
    }
    let shown: Vec<&str> = tally.faults.iter().take(6).map(String::as_str).collect();
    assert!(
        tally.faults.is_empty(),
        "{family}: {} of {} texts are at fault ({} kinds, the `writable-fault:` lines); the first:\n{}",
        tally.faults.len(),
        tally.texts,
        tally.kinds.len(),
        shown.join("\n")
    );
}

/// The game line of a kept error, by which the written text's load and the read are matched:
/// only a finding with the game's sentence (`Diagnostic::vanilla`, a code's game sentence) has one; a kept error without it renders only its kind's
/// word and pairs with nothing.
fn kept_line(finding: &Diagnostic) -> Option<String> {
    let has_game_text = finding.vanilla().is_some();
    (finding.kept && has_game_text).then(|| finding.code.to_string())
}

#[cfg(test)]
mod tests {
    use super::kept_line;
    use bedrock_addon::{
        diagnostic::{Code, Diagnostic, Diagnostics, Location, Phase, Severity, codes},
        json::JsonPath,
    };

    /// A kept error of `code` at the member `key`.
    fn kept_at(code: Code, key: &str) -> Diagnostic {
        let mut path = JsonPath::new();
        path.push(key);
        let mut d = Diagnostics::default();
        d.push_kept_error(Diagnostic::new(
            code,
            Severity::Error,
            Phase::Validate,
            Location::new(None, None, path, None),
        ));
        d.iter().next().unwrap().clone()
    }

    /// Two kept errors without a game text render only their kind's word: they are no line
    /// of the game's to pair by.
    #[test]
    fn two_kept_errors_without_a_game_text_do_not_pair() {
        let a = kept_at(Code::from(&codes::INVALID_TYPE), "a");
        let b = kept_at(Code::from(&codes::INVALID_TYPE), "b");
        let (a, b) = (kept_line(&a), kept_line(&b));
        assert!(a.is_none() || a != b, "{a:?} pairs with {b:?}");
    }

    /// The same game text under two codes at two places is the one line.
    #[test]
    fn two_kept_errors_with_one_game_text_pair() {
        let text = "There must be an \"entries\" array inside the loot table pool.";
        let a = kept_at(codes::INVALID_TYPE_WORDED.with([text]), "entries");
        let b = kept_at(codes::MISSING_REQUIRED_FIELD_WORDED.with([text]), "pool");
        assert!(kept_line(&a).is_some());
        assert_eq!(kept_line(&a), kept_line(&b));
    }
}
