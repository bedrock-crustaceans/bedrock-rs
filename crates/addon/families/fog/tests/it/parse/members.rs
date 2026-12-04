//! The members of a document of 1.26.20, the newest format: unknown members, what a setting
//! leaves out, and the members of the wrong type.

use bedrock_addon_core::diagnostic::{Kind, Severity, codes};
use bedrock_addon_family_fog::DistanceType;

use crate::common::{
    air, air_of, count, density, find, latest, lines, loaded, named, pack, parse, refused,
    rejected, transition, unknown_members_everywhere,
};

/// The game accepts an unknown member without a log line; we keep it and note it with an
/// information of our own, at its path.
#[test]
fn an_unknown_member_is_kept_with_an_info_at_its_path() {
    let document = loaded(parse(&latest(&air(r#""fog_density": 1"#)), &pack()));
    let warning = find(
        document.diagnostics(),
        "core/unrecognized_field",
        Severity::Info,
    )
    .unwrap();
    // Our own finding: no text of the game's.
    assert!(warning.code.is(&codes::UNRECOGNIZED_FIELD));
    assert_eq!(
        warning.location.json_path.to_string(),
        "minecraft:fog_settings/distance/air/fog_density"
    );
    assert_eq!(document.diagnostics().len(), 1);
    assert!(air_of(&document).extra.get("fog_density").is_some());
}

#[test]
fn an_unknown_member_at_every_level_is_noted() {
    let document = loaded(parse(&unknown_members_everywhere(), &pack()));
    assert_eq!(
        count(
            document.diagnostics(),
            "core/unrecognized_field",
            Severity::Info
        ),
        14,
        "{:?}",
        lines(document.diagnostics())
    );
}

#[test]
fn a_member_named_extra_is_an_unknown_member_like_any_other() {
    let document = loaded(parse(&latest(r#""extra": {"deep": true}"#), &pack()));
    assert_eq!(
        count(
            document.diagnostics(),
            "core/unrecognized_field",
            Severity::Info
        ),
        1
    );
    assert!(document.extra.get("extra").is_some());
}

#[test]
fn an_identifier_without_a_namespace_loads_at_1_26_20() {
    let document = loaded(parse(&named("1.26.20", "myfog", ""), &pack()));
    assert_eq!(document.description.identifier.as_str(), "myfog");
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_transition_on_air_is_an_unknown_member_at_1_26_20() {
    let members = air(r#""fog_start": 0, "transition_fog": {"min_percent": 0.5}"#);
    let document = loaded(parse(&latest(&members), &pack()));
    let unknown = find(
        document.diagnostics(),
        "core/unrecognized_field",
        Severity::Info,
    )
    .unwrap();
    assert_eq!(
        unknown.location.json_path.to_string(),
        "minecraft:fog_settings/distance/air/transition_fog"
    );
    assert!(air_of(&document).extra.get("transition_fog").is_some());
}

#[test]
fn a_distance_setting_reads_what_it_leaves_out_as_zero_and_fixed() {
    let document = loaded(parse(&latest(&air(r##""fog_color": "#FF0000""##)), &pack()));
    let air = air_of(&document);
    assert_eq!(
        (air.fog_start, air.fog_end, air.render_distance_type),
        (None, None, None)
    );
    assert_eq!((air.fog_start(), air.fog_end()), (0.0, 0.0));
    assert_eq!(air.render_distance_type(), DistanceType::Fixed);
    assert_eq!(air.fog_color.as_ref().unwrap().unit_rgb(), [1.0, 0.0, 0.0]);
}

#[test]
fn an_empty_water_setting_reads_as_zero_and_fixed() {
    let document = loaded(parse(&latest(r#""distance": {"water": {}}"#), &pack()));
    let water = document.distance.as_ref().unwrap().water.as_ref().unwrap();
    assert_eq!((water.fog_start(), water.fog_end()), (0.0, 0.0));
    assert_eq!(water.render_distance_type(), DistanceType::Fixed);
}

#[test]
fn a_member_of_the_wrong_type_is_a_type_error_at_1_26_20() {
    for members in [
        r#""distance": []"#.to_owned(),
        air(r#""fog_start": "1""#),
        air(r#""render_distance_type": 1"#),
        density(r#""uniform": 1"#),
        density(r#""uniform": true, "max_density": true"#),
        r#""volumetric": {"henyey_greenstein_g": []}"#.to_owned(),
        r#""volumetric": {"media_coefficients": {"air": 3}}"#.to_owned(),
        transition(r#""init_fog": 1"#),
    ] {
        let d = rejected(parse(&latest(&members), &pack()));
        assert_eq!(
            count(&d, "core/invalid_type", Severity::Error),
            1,
            "{members}: {:?}",
            lines(&d)
        );
        // Our own finding: no text of the game's.
        assert!(
            d.iter()
                .all(|f| !(f.code.kind() == Kind::WrongType && f.vanilla().is_some()))
        );
        refused(&d);
    }
}

#[test]
fn a_render_distance_type_is_spelled_exactly_at_1_26_20() {
    for kind in ["Render", "FIXED", "dynamic"] {
        let d = rejected(parse(
            &latest(&air(&format!(r#""render_distance_type": "{kind}""#))),
            &pack(),
        ));
        assert_eq!(
            count(&d, "core/invalid_enum_value", Severity::Error),
            1,
            "{kind}"
        );
        refused(&d);
    }
}
