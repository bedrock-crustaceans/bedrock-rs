//! The components: the table of the 29 the family reads, and the shapes and defaults of their
//! members.

use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::Family;
use bedrock_addon_family_particle::ParticleEffect;
use bedrock_addon_family_particle::component::{
    ColorExpr, EmitterShapePoint, Gradient, ParticleAppearanceBillboard, ParticleAppearanceTinting,
    ParticleComponent, ParticleInitialSpeed, ParticleMotionCollision, TintColor,
};
use bedrock_addon_family_particle::history::ParticleFamily;

use crate::common::{CEREAL, LEGACY, context, effect, findings, loaded, number};

/// The component table: 29 rows, sorted, each released at the floor without a gate.
#[test]
fn the_component_table_has_29_rows_released_at_1_10_0() {
    let table = <ParticleFamily as Family>::components();
    assert_eq!(table.0.len(), 29);
    assert!(table.is_sorted());
    for row in table.0 {
        assert!(row.name.starts_with("minecraft:"), "{}", row.name);
        assert_eq!(
            row.released,
            Some(FormatVersion::new(1, 10, 0)),
            "{}",
            row.name
        );
        assert_eq!(row.deprecated_since, None);
        assert_eq!(row.supersedes, None);
        assert!(row.requires.is_empty() && row.fields.is_empty());
    }
}

/// The 1.26.30 legacy registry's 30th name is no row: it has no 1.20.80 type.
#[test]
fn the_camera_distance_fade_has_no_row_in_the_component_table() {
    let table = <ParticleFamily as Family>::components();
    assert!(
        table
            .get("minecraft:particle_appearance_camera_distance_fade")
            .is_none()
    );
}

/// A row's parser reads its component from its slice, leniently or strictly.
#[test]
fn a_component_table_row_parses_its_component_leniently_or_strictly() {
    let table = <ParticleFamily as Family>::components();
    let row = table.get("minecraft:emitter_rate_instant").unwrap();
    let slice = bedrock_addon_json::JsonSlice::new("{}");
    let mut found = bedrock_addon_core::diagnostic::Diagnostics::default();
    let lenient = (row.parse)(
        slice,
        bedrock_addon_core::versioning::ConvertMode::Lenient,
        &context(),
        &mut found,
    );
    assert!(matches!(
        lenient,
        Some(ParticleComponent::EmitterRateInstant(_))
    ));
    // The legacy parser's line, kept: the component is read at its default.
    let lines: Vec<_> = found
        .iter()
        .map(|d| (d.location.json_path.to_string(), d.code.id(), d.kept))
        .collect();
    assert_eq!(
        lines,
        [(
            "num_particles".to_owned(),
            "particle/required_missing",
            true
        )]
    );
    let mut found = bedrock_addon_core::diagnostic::Diagnostics::default();
    let strict = (row.parse)(
        slice,
        bedrock_addon_core::versioning::ConvertMode::Strict,
        &context(),
        &mut found,
    );
    assert!(strict.is_some());
    let lines: Vec<_> = found
        .iter()
        .map(|d| (d.location.json_path.to_string(), d.code.id(), d.rejects()))
        .collect();
    assert_eq!(
        lines,
        [(
            "num_particles".to_owned(),
            "core/missing_required_field",
            true
        )]
    );
}

/// A scalar is the speed on every axis, in both eras.
#[test]
fn a_scalar_initial_speed_is_the_speed_on_every_axis() {
    for version in [LEGACY, CEREAL] {
        let uniform = loaded(&effect(version, r#""minecraft:particle_initial_speed": 2"#));
        let speed = uniform.components.get::<ParticleInitialSpeed>().unwrap();
        assert_eq!(speed.speed(), [number(2.0), number(2.0), number(2.0)]);
        assert!(!speed.overrides_initial_direction(), "{version}");
    }
}

/// An array is the speed per axis and overrides the initial direction, in both eras.
#[test]
fn an_array_initial_speed_overrides_the_initial_direction() {
    for version in [LEGACY, CEREAL] {
        let vector = loaded(&effect(
            version,
            r#""minecraft:particle_initial_speed": [1, 2, 3]"#,
        ));
        let speed = vector.components.get::<ParticleInitialSpeed>().unwrap();
        assert_eq!(speed.speed(), [number(1.0), number(2.0), number(3.0)]);
        assert!(speed.overrides_initial_direction(), "{version}");
    }
}

/// A 1.20.80 billboard without `min_speed_threshold` has none, and its default is 0.
#[test]
fn a_1_20_80_billboard_without_a_min_speed_threshold_has_the_default_0() {
    let billboard = r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "direction": {"mode": "custom", "custom_direction": [0, 1, 0]}}"#;
    let cereal = loaded(&effect(CEREAL, billboard));
    let billboard = cereal.components.get::<ParticleAppearanceBillboard>();
    let direction = billboard.unwrap().direction.clone().unwrap();
    assert_eq!(direction.min_speed_threshold, None);
    assert_eq!(direction.min_speed_threshold(), 0.0);
}

/// A 1.20.80 document has no default direction for a point emitter.
#[test]
fn a_1_20_80_point_emitter_has_no_default_direction() {
    let cereal = loaded(&effect(CEREAL, r#""minecraft:emitter_shape_point": {}"#));
    let point = cereal.components.get::<EmitterShapePoint>().unwrap();
    assert_eq!(point.direction, None);
}

/// The 1.20.80 reader keeps a collision event's `min_speed` as written.
#[test]
fn a_1_20_80_collision_event_keeps_its_min_speed() {
    let collision = r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": [{"event": "e", "min_speed": 0.5}]}"#;
    let speed = |effect: &ParticleEffect| {
        let collision = effect.components.get::<ParticleMotionCollision>().unwrap();
        collision.events.as_ref().unwrap().as_slice()[0].min_speed
    };
    let cereal = loaded(&effect(CEREAL, collision));
    assert_eq!(speed(&cereal), Some(0.5));
    assert_eq!(findings(cereal.diagnostics()), [] as [&str; 0]);
}

/// One collision event object in place of the list is one event (the game's
/// `particle.v1_26_70.collision_events.single` alias).
#[test]
fn a_collision_event_object_in_place_of_the_list_is_one_event() {
    let collision = r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": {"event": "spawn", "min_speed": 3}}"#;
    let effect = loaded(&effect("1.26.70", collision));
    let collision = effect.components.get::<ParticleMotionCollision>().unwrap();
    let events = collision.events.as_ref().unwrap().as_slice();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event, "spawn");
    assert_eq!(events[0].min_speed, Some(3.0));
}

/// The tint colour of `color`, a 1.20.80 document's `color` member.
fn tinting(color: &str) -> String {
    effect(
        CEREAL,
        &format!(r#""minecraft:particle_appearance_tinting": {{"color": {color}}}"#),
    )
}

#[test]
fn three_colour_channels_are_a_colour_with_alpha_1() {
    let rgb = loaded(&tinting("[1, 0.5, 0]"));
    assert_eq!(findings(rgb.diagnostics()), [] as [&str; 0]);
    assert_eq!(
        rgb.components
            .get::<ParticleAppearanceTinting>()
            .unwrap()
            .color,
        TintColor::Color(ColorExpr::Rgb([number(1.0), number(0.5), number(0.0)]))
    );
}

/// `#AARRGGBB` is read with its alpha first.
#[test]
fn a_hex_colour_is_read_as_argb() {
    let hex = loaded(&tinting(r##""#80FF0000""##));
    assert_eq!(findings(hex.diagnostics()), [] as [&str; 0]);
    let TintColor::Color(color) = &hex
        .components
        .get::<ParticleAppearanceTinting>()
        .unwrap()
        .color
    else {
        panic!();
    };
    assert_eq!(color.argb(), Some([0x80, 0xFF, 0, 0]));
}

/// The keys of a keyed gradient are held as written; the game uses the stops sorted.
#[test]
fn a_keyed_gradient_is_used_in_the_order_of_its_keys() {
    let effect = loaded(&effect(
        CEREAL,
        r##""minecraft:particle_appearance_tinting": {"color": {"gradient": {"1.0": "#FF0000", "0.0": "#00FF00", "0.5": "#0000FF"}, "interpolant": 0}}"##,
    ));
    let TintColor::Gradient(tint) = &effect
        .components
        .get::<ParticleAppearanceTinting>()
        .unwrap()
        .color
    else {
        panic!();
    };
    let Gradient::Keyed(colors) = &tint.gradient else {
        panic!();
    };
    // As written in the value; sorted for the game.
    assert_eq!(colors.keys().collect::<Vec<_>>(), ["1.0", "0.0", "0.5"]);
    let stops: Vec<f32> = tint.gradient.stops().iter().map(|stop| stop.0).collect();
    assert_eq!(stops, [0.0, 0.5, 1.0]);
    let list = Gradient::List(colors.values().cloned().collect());
    let stops: Vec<f32> = list.stops().iter().map(|stop| stop.0).collect();
    assert_eq!(stops, [0.0, 0.5, 1.0]);
}
