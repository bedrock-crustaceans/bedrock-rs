//! Every ranged member of the eight payloads at both of its bounds, from one table
//! the bound itself loads, the next `f32` beyond
//! it is refused with the range finding, and the finding's text names both bounds.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_deferred_settings::{
    AtmosphereSettings, ColorGradingSettings, CubemapSettings, LightingSettings, ShadowSettings,
    WaterSettings,
};

use crate::common::*;

/// The payload a row belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Payload {
    Lighting,
    Water,
    Atmosphere,
    Grading,
    Cubemap,
    Shadows,
}

impl Payload {
    /// The payload's key and whether it takes a `description`.
    fn key(self) -> (&'static str, bool) {
        match self {
            Self::Lighting => (LIGHTING, true),
            Self::Water => (WATER, true),
            Self::Atmosphere => (ATMOSPHERE, true),
            Self::Grading => (GRADING, true),
            Self::Cubemap => (CUBEMAP, true),
            Self::Shadows => (SHADOWS, false),
        }
    }

    /// Loads `text`: nothing, or the errors of its rejection.
    fn load(self, text: &str) -> Result<(), Vec<(&'static str, String, String)>> {
        fn run<T: Content>(text: &str) -> Result<(), Vec<(&'static str, String, String)>> {
            parse::<T>(text)
                .map(|_| ())
                .map_err(|rejected| errors(&rejected.diagnostics))
        }
        match self {
            Self::Lighting => run::<LightingSettings>(text),
            Self::Water => run::<WaterSettings>(text),
            Self::Atmosphere => run::<AtmosphereSettings>(text),
            Self::Grading => run::<ColorGradingSettings>(text),
            Self::Cubemap => run::<CubemapSettings>(text),
            Self::Shadows => run::<ShadowSettings>(text),
        }
    }
}

/// How a member holds its ranged number(s).
#[derive(Clone, Copy, Debug)]
enum Form {
    /// A number.
    Number,
    /// A number, or keyframes of numbers.
    Keyframed,
    /// Three numbers, as an array or as an object of `x`, `y`, `z`.
    Vec3,
    /// An integer.
    Integer,
}

/// One ranged member.
#[derive(Clone, Copy, Debug)]
struct Row {
    payload: Payload,
    /// Every struct version that declares the member at `path`.
    versions: &'static [&'static str],
    /// The member's path below the payload.
    path: &'static str,
    form: Form,
    min: f32,
    max: f32,
    /// Members the innermost object needs beside the ranged one.
    beside: &'static str,
}

const fn row(
    payload: Payload,
    versions: &'static [&'static str],
    path: &'static str,
    form: Form,
    min: f32,
    max: f32,
) -> Row {
    Row {
        payload,
        versions,
        path,
        form,
        min,
        max,
        beside: "",
    }
}

const LIGHTING_ALL: &[&str] = &["1.21.40", "1.21.60", "1.21.70", "1.21.80", "1.26.0"];
const LIGHTING_FLAT: &[&str] = &["1.21.40", "1.21.60", "1.21.70"];
const LIGHTING_ORBITAL: &[&str] = &["1.21.80", "1.26.0"];
const LIGHTING_PLAIN: &[&str] = &["1.21.40", "1.21.60", "1.21.70", "1.21.80"];
const WATER_ALL: &[&str] = &["1.21.40", "1.21.80", "1.21.120", "1.26.0", "1.26.20"];
const WATER_FROM_80: &[&str] = &["1.21.80", "1.21.120", "1.26.0", "1.26.20"];
const ATMOSPHERE_ALL: &[&str] = &["1.21.40", "1.26.20"];
const GRADING_ALL: &[&str] = &["1.21.40", "1.21.90"];
const CUBEMAP_ALL: &[&str] = &["1.21.130"];

/// The ranged members, with the bounds the game reads them with.
#[allow(clippy::too_many_lines, reason = "one row per ranged member")]
fn rows() -> Vec<Row> {
    use Form::{Integer, Keyframed, Number, Vec3};
    use Payload::{Atmosphere, Cubemap, Grading, Lighting, Shadows, Water};
    let mut rows = vec![
        // lighting
        row(
            Lighting,
            LIGHTING_FLAT,
            "directional_lights/sun/illuminance",
            Keyframed,
            0.0,
            110_000.0,
        ),
        row(
            Lighting,
            LIGHTING_FLAT,
            "directional_lights/moon/illuminance",
            Keyframed,
            0.0,
            110_000.0,
        ),
        row(
            Lighting,
            LIGHTING_FLAT,
            "directional_lights/orbital_offset_degrees",
            Keyframed,
            0.0,
            359.99,
        ),
        row(
            Lighting,
            LIGHTING_ORBITAL,
            "directional_lights/orbital/sun/illuminance",
            Keyframed,
            0.0,
            110_000.0,
        ),
        row(
            Lighting,
            LIGHTING_ORBITAL,
            "directional_lights/orbital/moon/illuminance",
            Keyframed,
            0.0,
            110_000.0,
        ),
        row(
            Lighting,
            LIGHTING_ORBITAL,
            "directional_lights/orbital/orbital_offset_degrees",
            Keyframed,
            0.0,
            359.99,
        ),
        row(
            Lighting,
            LIGHTING_ALL,
            "emissive/desaturation",
            Number,
            0.0,
            1.0,
        ),
        Row {
            beside: r##""color": "#FFFFFF""##,
            ..row(
                Lighting,
                LIGHTING_PLAIN,
                "ambient/illuminance",
                Number,
                0.0,
                5.0,
            )
        },
        Row {
            beside: r##""color": "#FFFFFF""##,
            ..row(
                Lighting,
                &["1.26.0"],
                "ambient/illuminance",
                Keyframed,
                0.0,
                5.0,
            )
        },
        row(
            Lighting,
            &["1.21.70", "1.21.80"],
            "sky/intensity",
            Number,
            0.1,
            1.0,
        ),
        row(Lighting, &["1.26.0"], "sky/intensity", Keyframed, 0.1, 1.0),
        // water
        row(
            Water,
            WATER_ALL,
            "particle_concentrations/chlorophyll",
            Number,
            0.0,
            10.0,
        ),
        row(
            Water,
            WATER_ALL,
            "particle_concentrations/suspended_sediment",
            Number,
            0.0,
            300.0,
        ),
        row(
            Water,
            WATER_ALL,
            "particle_concentrations/cdom",
            Number,
            0.0,
            15.0,
        ),
        row(Water, WATER_ALL, "waves/frequency", Number, 0.01, 3.0),
        row(Water, WATER_ALL, "waves/octaves", Integer, 1.0, 30.0),
        row(Water, WATER_ALL, "waves/depth", Number, 0.0, 3.0),
        row(
            Water,
            &["1.21.40", "1.21.80"],
            "waves/sampleWidth",
            Number,
            0.01,
            1.0,
        ),
        row(Water, WATER_ALL, "waves/speed", Number, 0.01, 10.0),
        row(Water, WATER_ALL, "waves/pull", Number, -1.0, 1.0),
        row(Water, WATER_ALL, "waves/mix", Number, 0.0, 1.0),
        row(
            Water,
            WATER_ALL,
            "waves/frequency_scaling",
            Number,
            0.0,
            2.0,
        ),
        row(Water, WATER_ALL, "waves/speed_scaling", Number, 0.0, 2.0),
        row(
            Water,
            WATER_FROM_80,
            "waves/direction_increment",
            Number,
            0.0,
            360.0,
        ),
        row(Water, WATER_ALL, "waves/shape", Number, 1.0, 10.0),
        row(
            Water,
            WATER_FROM_80,
            "caustics/frame_length",
            Number,
            0.01,
            5.0,
        ),
        row(Water, WATER_FROM_80, "caustics/scale", Number, 0.1, 5.0),
        row(Water, WATER_FROM_80, "caustics/power", Number, 1.0, 6.0),
        row(
            Water,
            &["1.26.0", "1.26.20"],
            "biome_water_color_contribution",
            Number,
            0.0,
            1.0,
        ),
        // atmosphere
        row(
            Atmosphere,
            ATMOSPHERE_ALL,
            "horizon_blend_stops/min",
            Keyframed,
            0.0,
            1.0,
        ),
        row(
            Atmosphere,
            ATMOSPHERE_ALL,
            "horizon_blend_stops/start",
            Keyframed,
            0.0,
            1.0,
        ),
        row(
            Atmosphere,
            ATMOSPHERE_ALL,
            "horizon_blend_stops/mie_start",
            Keyframed,
            0.0,
            1.2,
        ),
        row(
            Atmosphere,
            ATMOSPHERE_ALL,
            "horizon_blend_stops/max",
            Keyframed,
            0.0,
            1.0,
        ),
        row(
            Atmosphere,
            ATMOSPHERE_ALL,
            "rayleigh_strength",
            Keyframed,
            0.0,
            50.0,
        ),
        row(
            Atmosphere,
            ATMOSPHERE_ALL,
            "sun_mie_strength",
            Keyframed,
            0.0,
            60.0,
        ),
        row(
            Atmosphere,
            ATMOSPHERE_ALL,
            "moon_mie_strength",
            Keyframed,
            0.0,
            20.0,
        ),
        row(
            Atmosphere,
            ATMOSPHERE_ALL,
            "sun_glare_shape",
            Keyframed,
            0.0,
            50.0,
        ),
        // colour grading
        row(
            Grading,
            GRADING_ALL,
            "color_grading/highlights/highlightsMin",
            Number,
            1.0,
            20.0,
        ),
        row(
            Grading,
            GRADING_ALL,
            "color_grading/shadows/shadowsMax",
            Number,
            0.0,
            1.0,
        ),
        row(
            Grading,
            &["1.21.90"],
            "color_grading/temperature/temperature",
            Number,
            1000.0,
            15000.0,
        ),
        // cubemap
        row(
            Cubemap,
            CUBEMAP_ALL,
            "lighting/ambient_light_illuminance",
            Keyframed,
            0.0,
            100_000.0,
        ),
        row(
            Cubemap,
            CUBEMAP_ALL,
            "lighting/sky_light_contribution",
            Number,
            0.0,
            1.0,
        ),
        row(
            Cubemap,
            CUBEMAP_ALL,
            "lighting/directional_light_contribution",
            Number,
            0.0,
            1.0,
        ),
        // shadows
        row(Shadows, &["1.21.80"], "texel_size", Integer, 1.0, 1024.0),
    ];
    // The five controls of each of the three tonal ranges.
    for (path, min, max) in [
        ("color_grading/midtones/contrast", 0.0, 4.0),
        ("color_grading/midtones/gain", 0.0, 10.0),
        ("color_grading/midtones/gamma", 0.0, 4.0),
        ("color_grading/midtones/offset", -1.0, 1.0),
        ("color_grading/midtones/saturation", 0.0, 10.0),
        ("color_grading/highlights/contrast", 0.0, 4.0),
        ("color_grading/highlights/gain", 0.0, 10.0),
        ("color_grading/highlights/gamma", 0.0, 4.0),
        ("color_grading/highlights/offset", -1.0, 1.0),
        ("color_grading/highlights/saturation", 0.0, 10.0),
        ("color_grading/shadows/contrast", 0.0, 4.0),
        ("color_grading/shadows/gain", 0.0, 10.0),
        ("color_grading/shadows/gamma", 0.0, 4.0),
        ("color_grading/shadows/offset", -1.0, 1.0),
        ("color_grading/shadows/saturation", 0.0, 10.0),
    ] {
        rows.push(row(Grading, GRADING_ALL, path, Vec3, min, max));
    }
    rows
}

/// One document of a row: its text and the path the range finding has in it.
struct Case {
    text: String,
    at: String,
}

/// The document of `row` at `version` whose member holds `value`; `suffix` is appended to the
/// finding's path.
fn case(row: &Row, version: &str, value: &str, suffix: &str) -> Case {
    let (key, described) = row.payload.key();
    let mut names: Vec<&str> = row.path.split('/').collect();
    let member = names.pop().unwrap();
    let comma = if row.beside.is_empty() { "" } else { ", " };
    let mut members = format!(r#"{}{comma}"{member}": {value}"#, row.beside);
    for name in names.iter().rev() {
        members = format!(r#""{name}": {{{members}}}"#);
    }
    if described {
        members = named("t:ranged", &members);
    }
    Case {
        text: doc(version, key, &members),
        at: format!("{key}/{}{suffix}", row.path),
    }
}

/// Every document of `row` at `version` in which the one ranged number is `value` and any
/// other number of the member is `inside` the range.
fn cases(row: &Row, version: &str, value: &str, inside: &str) -> Vec<Case> {
    match row.form {
        Form::Number | Form::Integer => vec![case(row, version, value, "")],
        Form::Keyframed => vec![
            case(row, version, value, ""),
            case(row, version, &format!(r#"{{"0.5": {value}}}"#), "/0.5"),
            case(
                row,
                version,
                &format!(r#"{{"0": {inside}, "1": {value}}}"#),
                "/1",
            ),
        ],
        Form::Vec3 => {
            let mut out = Vec::new();
            for index in 0..3 {
                let mut array = [inside; 3];
                array[index] = value;
                out.push(case(
                    row,
                    version,
                    &format!("[{}]", array.join(", ")),
                    &format!("/{index}"),
                ));
                let name = ["x", "y", "z"][index];
                let object: Vec<String> = ["x", "y", "z"]
                    .iter()
                    .zip(array)
                    .map(|(name, value)| format!(r#""{name}": {value}"#))
                    .collect();
                out.push(case(
                    row,
                    version,
                    &format!("{{{}}}", object.join(", ")),
                    &format!("/{name}"),
                ));
            }
            out
        }
    }
}

/// The game's range text for a value outside `[min, max]` (`rangeMessage`: the bounds as
/// cereal's `toString` writes them, no value).
fn range_text(min: f32, max: f32) -> String {
    let number = bedrock_addon_core::diagnostic::cereal::number;
    format!(
        "the input is outside of the accepted range [{}, {}]",
        number(f64::from(min)),
        number(f64::from(max))
    )
}

#[test]
fn every_ranged_member_takes_its_bounds_and_refuses_the_next_float_beyond_them() {
    let mut documents = 0;
    for row in rows() {
        assert!(row.min < row.max, "{row:?}");
        // (the bound as written, the value beyond it as written)
        let ends: [(String, String); 2] = if matches!(row.form, Form::Integer) {
            [
                (row.min.to_string(), (row.min - 1.0).to_string()),
                (row.max.to_string(), (row.max + 1.0).to_string()),
            ]
        } else {
            let (below, above) = (next_down(row.min), next_up(row.max));
            assert!(below < row.min && above > row.max, "{row:?}");
            [
                (exact(row.min), exact(below)),
                (exact(row.max), exact(above)),
            ]
        };
        let inside = &ends[1].0;
        for version in row.versions {
            for (bound, beyond) in &ends {
                for accepted in cases(&row, version, bound, inside) {
                    documents += 1;
                    assert_eq!(
                        row.payload.load(&accepted.text),
                        Ok(()),
                        "the bound is inside the range: {}",
                        accepted.text
                    );
                }
                for refused in cases(&row, version, beyond, inside) {
                    documents += 1;
                    let text = range_text(row.min, row.max);
                    assert_eq!(
                        row.payload.load(&refused.text),
                        Err(vec![finding(
                            "core/outside_accepted_range",
                            &refused.at,
                            &text
                        )]),
                        "the next float beyond the bound is outside the range: {}",
                        refused.text
                    );
                }
            }
        }
    }
    // The count moves only with the table.
    assert_eq!(documents, 1_524);
}

/// The table lists each member once per struct version.
#[test]
fn the_table_lists_no_member_twice_at_one_version() {
    let rows = rows();
    let mut seen = std::collections::HashSet::new();
    for row in &rows {
        for version in row.versions {
            assert!(
                seen.insert((row.payload.key().0, *version, row.path)),
                "{row:?}"
            );
        }
    }
}
