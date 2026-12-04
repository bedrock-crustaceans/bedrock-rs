//! Unit tests of the fog internals the integration tests cannot name: the chain's parameters,
//! the format-version rule no file reaches, and the field-gate table against the readers.

use super::{FLOOR, FOG_FIELD_GATES, LATEST, codes, rules};
use crate::history::FogFamily;
use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, VersionChain,
};
use bedrock_addon_json::JsonPath;
use bedrock_addon_test_support::assert_located;

#[test]
fn the_chain_is_1_16_100_to_1_26_20_closed_at_its_newest_struct() {
    let versions: Vec<String> =
        <<FogFamily as Family>::History as VersionChain<FogFamily>>::VERSIONS
            .iter()
            .map(ToString::to_string)
            .collect();
    assert_eq!(versions, ["1.16.100", "1.21.0", "1.21.90", "1.26.20"]);
    assert_eq!(FogFamily::FLOOR, FLOOR);
    assert_eq!(FogFamily::RANGE_MODEL, RangeModel::ClosedToLatest);
    assert!(matches!(
        FogFamily::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
    assert_eq!(FogFamily::ENVELOPE.check, EnvelopeCheck::From(LATEST));
    assert_eq!(FogFamily::PAYLOAD_KEY, "minecraft:fog_settings");
    assert_eq!(super::LOADER.walk.directories, ["fogs"]);
    let has_beta = <<FogFamily as Family>::History as VersionChain<FogFamily>>::HAS_BETA;
    assert_eq!(has_beta, std::hint::black_box(false));
}

/// The 1.26.20 parser's own format-version rule cannot be reached from a file, whose version
/// was read before that parser ran; called directly, it refuses text that is no version.
#[test]
fn the_format_version_rule_refuses_text_that_is_not_a_version() {
    let mut d = Diagnostics::default();
    rules::format_version("not a version", &JsonPath::new(), &mut d);
    let finding = d.iter().next().expect("the rule reports");
    assert_eq!(finding.severity, Severity::Error);
    assert_eq!(finding.code.id(), "fog/bad_format_version");
    assert!(finding.is(&codes::BAD_FORMAT_VERSION));
    assert_eq!(finding.code.to_string(), "Invalid format version.");
    assert_eq!(finding.location.json_path.to_string(), "format_version");
}

#[test]
fn the_format_version_rule_passes_a_version() {
    let mut d = Diagnostics::default();
    rules::format_version("1.26.20", &JsonPath::new(), &mut d);
    assert!(d.is_empty());
}

#[test]
fn the_gate_table_names_the_chain_s_versions_and_the_keyframe_engine() {
    let versions = <<FogFamily as Family>::History as VersionChain<FogFamily>>::VERSIONS;
    for gate in FOG_FIELD_GATES {
        assert!(versions.contains(&gate.released), "{}", gate.path);
        if let Some(removed) = gate.removed {
            assert!(versions.contains(&removed), "{}", gate.path);
            assert!(removed > gate.released, "{}", gate.path);
        }
        if let Some(engine) = gate.since_engine {
            // The keyframe rows are the engine-gated ones, and the gate the rules apply.
            assert_eq!(engine, rules::KEYFRAMES_SINCE, "{}", gate.path);
            assert_eq!(gate.released, LATEST, "{}", gate.path);
        }
    }
    let gated = |path: &str| FOG_FIELD_GATES.iter().find(|g| g.path == path).unwrap();
    assert_eq!(
        gated("volumetric.density.weather").released.to_string(),
        "1.21.0"
    );
    assert_eq!(
        gated("volumetric.henyey_greenstein_g.*")
            .released
            .to_string(),
        "1.21.90"
    );
    assert_eq!(gated("distance.*.transition_fog").removed, Some(LATEST));
    assert_eq!(
        FOG_FIELD_GATES
            .iter()
            .filter(|g| g.since_engine.is_some())
            .count(),
        6
    );
}

/// A 1.16.100 file whose air setting starts at `start` and ends at 1.
fn older_file_starting_at(start: &str) -> String {
    format!(
        r#"{{"format_version": "1.16.100", "minecraft:fog_settings": {{"description": {{"identifier": "demo:x"}}, "distance": {{"air": {{"fog_start": {start}, "fog_end": 1, "fog_color": [1, 1, 1], "render_distance_type": "fixed"}}}}}}}}"#
    )
}

/// A file of an older format within the rules of the schema loads with nothing to tell and is
/// written at the newest format.
#[test]
fn an_older_file_within_the_rules_loads_and_is_written_at_1_26_20() {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::load::LoadContext;
    use bedrock_addon_core::pack_identity::PackPath;
    let path = PackPath::from_static("fogs/x.json");
    let cx = LoadContext::detached();
    let document = super::FogSettings::parse(&path, older_file_starting_at("1").as_bytes(), &cx)
        .expect("loads");
    assert!(document.diagnostics().is_empty());
    let written = document.to_json().expect("written");
    assert!(
        written.contains(r#""format_version": "1.26.20""#),
        "{written}"
    );
}

/// A file of an older format whose `fog_end` is below its `fog_start` is refused, as the game
/// refuses it: the strict schema's typed nodes carry the rules of the distance and density
/// settings at level 3 and fail the validation, and `registerFogFromJson` logs "Failed to
/// validate fog schema" and registers nothing. The refusal is at the setting, with the game's
/// closing line.
#[test]
fn an_older_file_that_breaks_a_rule_of_the_schema_is_refused() {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::load::LoadContext;
    use bedrock_addon_core::pack_identity::PackPath;
    let path = PackPath::from_static("fogs/x.json");
    let cx = LoadContext::detached();
    let rejected = super::FogSettings::parse(&path, older_file_starting_at("7").as_bytes(), &cx)
        .map(|_| ())
        .expect_err("refused");
    let told: Vec<_> = rejected
        .diagnostics
        .iter()
        .map(|f| {
            format!(
                "{} {:?} {:?} at {}",
                f.code.id(),
                f.severity,
                f.phase,
                f.location.json_path
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            "fog/end_below_start Error Validate at minecraft:fog_settings/distance/air",
            "fog/failed_to_validate Error Parse at ",
        ]
    );
}

/// Settings that break a rule have no text any era reads: the older schemas hold the same
/// rules. The writer refuses them at the entry that breaks the rule, whether or
/// not an older schema holds their members (the game does not load such a file).
#[test]
fn settings_that_break_a_rule_of_the_schema_are_not_written() {
    use super::{
        DistanceType, FogColor, FogDistanceCollection, FogDistanceSetting, FogSettings,
        FogVolumetricCollection, FogVolumetricDensityCollection, FogVolumetricDensitySetting,
        Keyframed,
    };
    use bedrock_addon_core::document::Content;
    use bedrock_addon_json::EncodeError;
    let backwards = || FogDistanceSetting {
        fog_start: Some(7.0),
        fog_end: Some(1.0),
        ..FogDistanceSetting::default()
    };
    let refused_at = |settings: &FogSettings| match settings.to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => at.to_string(),
        other => panic!("{other:?}"),
    };
    let with_air = |air: FogDistanceSetting| {
        let mut settings = FogSettings::new(bedrock_addon_core::id::FogId::parse("demo:x"));
        settings.distance = Some(FogDistanceCollection {
            air: Some(air),
            ..FogDistanceCollection::default()
        });
        settings
    };
    // Two of the four members an older schema requires, and all four.
    assert_eq!(
        refused_at(&with_air(backwards())),
        "minecraft:fog_settings/distance/air"
    );
    let mut whole = backwards();
    whole.render_distance_type = Some(DistanceType::Fixed);
    whole.fog_color = Some(FogColor::Array([1, 1, 1]));
    assert_eq!(
        refused_at(&with_air(whole)),
        "minecraft:fog_settings/distance/air"
    );
    // A keyframed density without its heights.
    let mut keyed = FogSettings::new(bedrock_addon_core::id::FogId::parse("demo:x"));
    keyed.volumetric = Some(FogVolumetricCollection {
        density: Some(FogVolumetricDensityCollection {
            air: Some(FogVolumetricDensitySetting {
                max_density: Some(Keyframed::from_pairs([(0.0, 0.1), (0.5, 0.2)])),
                ..FogVolumetricDensitySetting::default()
            }),
            ..FogVolumetricDensityCollection::default()
        }),
        ..FogVolumetricCollection::default()
    });
    assert_eq!(
        refused_at(&keyed),
        "minecraft:fog_settings/volumetric/density/air"
    );
}

#[test]
fn findings_carry_the_file_and_pack() {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::load::LoadContext;
    use bedrock_addon_core::pack_identity::PackPath;
    const PATH: &str = "fogs/x.json";
    let path = PackPath::from_static(PATH);
    let cx = LoadContext::detached();
    let fog = |version: &str, start: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:fog_settings": {{"description": {{"identifier": "demo:x"}}, "distance": {{"air": {{"fog_start": {start}, "fog_end": 1, "fog_color": [1, 1, 1], "render_distance_type": "fixed"}}}}}}}}"#
        )
    };
    // A loaded file with an information: a pre-release of the newest version.
    let document = super::FogSettings::parse(&path, fog("1.26.20-beta.1", "1").as_bytes(), &cx)
        .expect("loads");
    assert_located(document.diagnostics(), PATH);
    // Refused by a rule after the parse, and by the gates.
    for bytes in [fog("1.16.100", "7").into_bytes(), b"{".to_vec()] {
        let rejected = super::FogSettings::parse(&path, &bytes, &cx)
            .map(|_| ())
            .expect_err("refused");
        assert_located(&rejected.diagnostics, PATH);
    }
}

/// The gates check the nesting before the encoding: a text that is both too deep and not
/// UTF-8 is told as too deep.
#[test]
fn a_text_too_deep_and_not_utf8_is_told_as_too_deep() {
    use bedrock_addon_core::diagnostic::DiagnosticDetail;
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::load::LoadContext;
    use bedrock_addon_core::pack_identity::PackPath;
    let mut bytes = vec![b'['; bedrock_addon_json::MAX_JSON_DEPTH + 1];
    bytes.push(0xff);
    let rejected = super::FogSettings::parse(
        &PackPath::from_static("fogs/x.json"),
        &bytes,
        &LoadContext::detached(),
    )
    .map(|_| ())
    .expect_err("refused");
    let messages: Vec<_> = rejected
        .diagnostics
        .iter()
        .filter(|f| f.code.id() == "fog/parse_error")
        .filter_map(|f| match f.detail.as_deref() {
            Some(DiagnosticDetail::Syntax(message)) => Some(message.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(messages, ["nesting too deep"]);
}

/// Behind a byte-order mark too: the mark is blanked before the nesting is scanned.
#[test]
fn a_text_too_deep_and_not_utf8_behind_a_bom_is_told_as_too_deep() {
    use bedrock_addon_core::diagnostic::DiagnosticDetail;
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::load::LoadContext;
    use bedrock_addon_core::pack_identity::PackPath;
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend(vec![b'['; bedrock_addon_json::MAX_JSON_DEPTH + 1]);
    bytes.push(0xff);
    let rejected = super::FogSettings::parse(
        &PackPath::from_static("fogs/x.json"),
        &bytes,
        &LoadContext::detached(),
    )
    .map(|_| ())
    .expect_err("refused");
    let messages: Vec<_> = rejected
        .diagnostics
        .iter()
        .filter(|f| f.code.id() == "fog/parse_error")
        .filter_map(|f| match f.detail.as_deref() {
            Some(DiagnosticDetail::Syntax(message)) => Some(message.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(messages, ["nesting too deep"]);
}

/// Two members, the second required.
#[derive(Debug, PartialEq, bedrock_addon_core::schema::Schema)]
struct Two {
    a: Option<bool>,
    b: bool,
}

/// Under the family's rules a member that failed fails its object, and the required check
/// is then not made (as geometry, the object is judged by the errors raised below it).
#[test]
fn a_failed_member_fails_the_object_and_the_required_check_is_not_made() {
    use bedrock_addon_core::diagnostic::Diagnostics;
    use bedrock_addon_core::read::{Node, Read, Texts};
    use bedrock_addon_core::versioning::Reading;
    use bedrock_addon_json::JsonPath;
    use bedrock_addon_json::parse::{Options, parse};
    let parsed = parse(r#"{"a": 1}"#, Options::default()).unwrap();
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::OWN, &mut found)
        .profile(super::jsonutil::PROFILE)
        .texts(Texts::TREE);
    let value = bedrock_addon_core::schema::read_document::<Two>(
        &Node::parsed(&parsed, JsonPath::new()),
        &mut read,
    );
    drop(read);
    assert_eq!(value, None, "a member that failed must fail the object");
    let findings: Vec<_> = found.iter().map(|d| d.code.id()).collect();
    assert_eq!(
        findings,
        ["core/unknown_child_option"],
        "the required check must not run after a failed member"
    );
}
