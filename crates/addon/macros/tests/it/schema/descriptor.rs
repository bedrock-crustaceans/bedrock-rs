//! The rows of a `Schema` type's descriptor: each field's JSON name, presence, default, bounds
//! and linked type, and the facts the stored keys add.

use bedrock_addon_core::schema::{Facts, Schema, UnknownRule};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_json::descriptor::{Constraints, Described, Kind, Presence};

use super::{Boss, BreakDoor, Friction, Outer, TreeBounds, rows};

#[test]
fn the_rows_state_each_fields_presence_default_and_bound() {
    let rows = rows::<Boss>();
    let names: Vec<(&str, Presence)> = rows.iter().map(|r| (r.name, r.presence)).collect();
    assert_eq!(
        names,
        [
            ("hud_range", Presence::Default),
            ("should_darken_sky", Presence::Default),
            ("radius", Presence::Default),
            ("on_x", Presence::Optional),
            ("cond", Presence::Optional),
            ("color", Presence::Required),
        ]
    );
    assert_eq!(rows[0].default, Some("55"));
    assert_eq!(rows[1].default, Some("true"));
    assert_eq!(rows[2].default, Some("2.0"));
    assert_eq!(
        rows[2].constraints,
        Constraints {
            min: Some(0.0),
            ..Constraints::NONE
        }
    );
    assert!(rows[5].descriptor().name.ends_with("::Color"));
}

#[test]
fn a_rows_type_is_linked_as_its_descriptor() {
    let kinds: Vec<_> = rows::<BreakDoor>()
        .iter()
        .map(|r| match r.descriptor().kind {
            Kind::Option(inner) => match inner().kind {
                Kind::List(element) => format!("list of {}", element().name),
                _ => inner().name.to_owned(),
            },
            _ => r.descriptor().name.to_owned(),
        })
        .collect();
    let [priority, tags, speed, slot] = &kinds[..] else {
        panic!("four rows: {kinds:?}");
    };
    assert_eq!(priority, "i32");
    assert_eq!(tags, "list of alloc::string::String");
    assert_eq!(speed, "f32");
    assert!(slot.ends_with("::EquipmentSlot"), "{slot}");
    let map = rows::<Outer>()[1].descriptor();
    assert!(matches!(map.kind, Kind::Map { .. }), "{}", map.name);
    let Kind::Map { value, .. } = map.kind else {
        unreachable!()
    };
    assert!(value().name.ends_with("::Inner"));
}

#[test]
fn a_flattened_field_is_flagged_in_its_row() {
    assert!(rows::<Outer>()[3].flatten);
}

#[test]
fn a_transparent_newtype_is_described_as_transparent_with_its_fields_bounds() {
    let Kind::Struct(shape) = Friction::DESCRIPTOR.kind else {
        panic!("a struct");
    };
    assert!(shape.transparent);
    assert_eq!(Friction::DESCRIPTOR.constraints.max, Some(0.9));
}

#[test]
fn a_fallback_is_a_row_constraint_and_leaves_the_member_optional() {
    let rows = rows::<BreakDoor>();
    assert_eq!(rows[0].constraints.fallback, Some("0"));
    assert_eq!(rows[0].presence, Presence::Optional);
    assert_eq!(rows[2].constraints.fallback, Some("1.0"));
    assert_eq!(rows[2].constraints.min, Some(0.0));
}

#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(rename_all = "camelCase", unknown = "report")]
pub struct Renamed {
    #[schema(default = 1)]
    pub hud_range: i32,
    #[schema(rename = "Other", since_format = "1.21.60", unknown = "keep")]
    pub other_value: Option<i32>,
    #[schema(skip)]
    pub side: u8,
    #[schema(since_engine = "1.20.0")]
    pub r#type: Option<String>,
}

#[test]
fn the_json_names_follow_rename_all() {
    let names: Vec<&str> = rows::<Renamed>().iter().map(|r| r.name).collect();
    assert_eq!(names, ["hudRange", "Other", "type"]);
}

#[test]
fn the_stored_keys_of_a_field_are_facts_of_its_row() {
    let rows = rows::<Renamed>();
    let other = Facts::of(rows[1].ext);
    assert_eq!(other.since_format, Some(FormatVersion::new(1, 21, 60)));
    assert_eq!(other.unknown, Some(UnknownRule::Keep));
    assert_eq!(
        Facts::of(rows[2].ext).engines.since,
        Some(FormatVersion::new(1, 20, 0))
    );
}

#[test]
fn a_skipped_field_takes_its_types_default() {
    let renamed = Renamed::default();
    assert_eq!((renamed.hud_range, renamed.side), (1, 0));
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Gated {
    #[cfg_attr(all(), schema(min = 0))]
    pub on: Option<i32>,
    #[cfg_attr(any(), schema(min = 0))]
    pub off: Option<i32>,
}

#[test]
fn a_cfg_attr_key_counts_only_when_its_condition_holds() {
    assert_eq!(rows::<Gated>()[0].constraints.min, Some(0.0));
    assert_eq!(rows::<Gated>()[1].constraints.min, None);
}

#[test]
fn the_rows_state_the_length_bounds() {
    let rows = rows::<TreeBounds>();
    let lengths = |at: usize| (rows[at].constraints.min_len, rows[at].constraints.max_len);
    assert_eq!(lengths(2), (Some(1), Some(2)));
    assert_eq!(lengths(0), (None, None));
}

/// Members that say which parts of the game read them, and with what getter.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct ReadByParts {
    #[schema(read_by = "sprite text", getter = "array_or_string")]
    pub color: Option<i32>,
    #[schema(getter = "bool")]
    pub visible: Option<bool>,
    pub layer: Option<i32>,
}

#[test]
fn the_rows_name_the_parts_that_read_a_member_and_its_getter() {
    let read: Vec<(&[&str], Option<&str>)> = rows::<ReadByParts>()
        .iter()
        .map(|r| {
            let facts = Facts::of(r.ext);
            (facts.read_by, facts.getter)
        })
        .collect();
    assert_eq!(
        read,
        [
            (&["sprite", "text"][..], Some("array_or_string")),
            (&[][..], Some("bool")),
            (&[][..], None),
        ],
        "the rows carry `read_by` and `getter`"
    );
}

/// The engines of a variant, linked from its descriptor for the code that names it.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(tag = "kind")]
#[repr(u8)]
pub enum Retiring {
    #[schema(rename = "old", until_engine = "1.26.45")]
    Old { size: Option<i32> },
    #[schema(rename = "new", since_engine = "1.26.45")]
    New { size: Option<i32> },
    #[schema(rename = "always")]
    Always,
}

#[test]
fn a_variant_s_engines_are_read_back_from_the_descriptor() {
    use bedrock_addon_core::schema::VersionRange;
    let windows: Vec<VersionRange> = Retiring::DESCRIPTOR
        .variants()
        .iter()
        .map(|variant| Facts::of(variant.ext).engines)
        .collect();
    let v = FormatVersion::new(1, 26, 45);
    assert_eq!(
        windows,
        [
            VersionRange {
                since: None,
                until: Some(v)
            },
            VersionRange {
                since: Some(v),
                until: None
            },
            VersionRange::default(),
        ]
    );
    let below = FormatVersion::new(1, 26, 44);
    let admitted = |engine| {
        windows
            .iter()
            .map(|w| w.holds(Some(engine)))
            .collect::<Vec<_>>()
    };
    assert_eq!(admitted(below), [true, false, true]);
    assert_eq!(admitted(v), [false, true, true]);
}
