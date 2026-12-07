//! `minecraft:collision_box`: `true` / `false` or up to 16 boxes, each by `origin`/`size` (below
//! 1.26.70) or by `min`/`max` (from 1.26.70).

use crate::codes;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_json::Value;

use super::BlockComponent;
use super::types::{FULL_ORIGIN, FULL_SIZE, Vec3};
use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::ComponentMap;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::version::{FormatVersion, known};
use bedrock_addon_json::JsonPath;

/// `minecraft:collision_box`: what entities collide with.
///
/// JSON: `true` / `false`, an array of at most 16 boxes, or (from 1.26.70) a voxel shape's
/// identifier. A 1.26.20 document may write one
/// box as an object; the 1.26.20 → 1.26.60 step makes it an array of one, and a document of
/// 1.26.60 or later may not: the component is a `bool` or an array of boxes, with no
/// single-object alternative.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(untagged)]
#[repr(u8)]
pub enum CollisionBox {
    /// The full block (`true`) or none (`false`).
    Enabled(bool),
    /// The boxes.
    Boxes(Vec<CollisionBoundingBox>),
    /// A voxel shape by its identifier (1.26.70, the Voxel Shapes experiment): `minecraft:empty`,
    /// `minecraft:unit_cube` or a shape of a pack.
    Shape(String),
}

/// [`CollisionBox`] as a document below 1.26.70 holds it: a `bool` or an array of boxes, with no
/// shape identifier. Read by [`super::parse_collision_box`].
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(untagged)]
#[repr(u8)]
pub(super) enum BoxesOrBool {
    /// The full block (`true`) or none (`false`).
    Enabled(bool),
    /// The boxes.
    Boxes(Vec<CollisionBoundingBox>),
}

impl From<BoxesOrBool> for CollisionBox {
    fn from(old: BoxesOrBool) -> Self {
        match old {
            BoxesOrBool::Enabled(enabled) => CollisionBox::Enabled(enabled),
            BoxesOrBool::Boxes(boxes) => CollisionBox::Boxes(boxes),
        }
    }
}

impl CollisionBox {
    /// The boxes it describes: none for `false`, the full block for `true`, and none for a shape
    /// (which only resolves where the shape's file is read).
    pub fn boxes(&self) -> Vec<CollisionBoundingBox> {
        match self {
            CollisionBox::Enabled(true) => vec![CollisionBoundingBox::default()],
            CollisionBox::Enabled(false) | CollisionBox::Shape(_) => Vec::new(),
            CollisionBox::Boxes(boxes) => boxes.clone(),
        }
    }
}

/// One box of `minecraft:collision_box` in sixteenths of a block.
///
/// JSON: `{"origin", "size"}` (relative to the block's bottom centre, as a document below
/// 1.26.70 reads a box) or `{"min", "max"}` (from the block's bottom-left corner, 1.26.70);
/// every member optional, and the two pairs exclusive: a document reads the pair of its own
/// version and holds the other as unknown members. With neither pair the box is the full
/// block. A box of a document below 1.26.70 is converted to `min`/`max` by the upgrade
/// ([`CollisionBoundingBox::from_origin_size`]).
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct CollisionBoundingBox {
    /// The corner nearest `[-8, 0, -8]` (JSON `origin`); x and z in `-8..=8`, y in `0..=24`;
    /// `[-8, 0, -8]` when absent, as 1.26.20 reads it.
    #[schema(fallback = FULL_ORIGIN)]
    pub origin: Option<Vec3>,
    /// The extent (JSON `size`); x and z in `-16..=16`, y in `-24..=24`; `[16, 16, 16]` when
    /// absent, as 1.26.20 reads it.
    #[schema(fallback = FULL_SIZE)]
    pub size: Option<Vec3>,
    /// The minimum corner (JSON `min`, 1.26.70); x and z in `0..=16`, y in `0..=24`.
    pub min: Option<Vec3>,
    /// The maximum corner (JSON `max`, 1.26.70); x and z in `0..=16`, y in `0..=24`.
    pub max: Option<Vec3>,
}

impl CollisionBoundingBox {
    /// Whether the box is written by `min`/`max` (either of them).
    pub fn has_min_max(&self) -> bool {
        self.min.is_some() || self.max.is_some()
    }

    /// The box `origin`/`size` names as the 1.26.60 → 1.26.70 step gives it.
    /// `a = origin + (8, 0, 8)`, `b = a + size`, `lo`/`hi` their componentwise minimum and
    /// maximum, `min = (16 − hi.x, lo.y, lo.z)`, `max = (16 − lo.x, hi.y, hi.z)`: the x axis
    /// is mirrored. Only `min` and `max` are set.
    pub fn from_origin_size(origin: Vec3, size: Vec3) -> CollisionBoundingBox {
        let (min, max) = legacy_aabb(origin, size);
        CollisionBoundingBox {
            min: Some(min),
            max: Some(max),
            ..CollisionBoundingBox::default()
        }
    }

    /// The box's corners in sixteenths from the block's bottom-left corner: `min`/`max` when
    /// either is written (an absent one `[0, 0, 0]` or `[16, 16, 16]`, the game's
    /// constructor defaults), each axis sorted so the lower value is the minimum; else the conversion of
    /// `origin`/`size` (with their defaults).
    pub fn corners(&self) -> ([f32; 3], [f32; 3]) {
        if self.has_min_max() {
            // The game sorts each axis, so a `min` above its `max` is still a box.
            let a = self.min.unwrap_or([0.0; 3]);
            let b = self.max.unwrap_or([16.0; 3]);
            (
                [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
                [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
            )
        } else {
            legacy_aabb(self.origin(), self.size())
        }
    }

    /// The box as the 1.26.20 reading names it, `(origin, size)` with a size of no negative
    /// axis: the inverse of [`from_origin_size`](Self::from_origin_size) on the box's
    /// [`corners`](Self::corners), `origin = (8 − max.x, min.y, min.z − 8)`,
    /// `size = max − min`.
    pub fn legacy_origin_size(&self) -> (Vec3, Vec3) {
        let (min, max) = self.corners();
        let origin = [8.0 - max[0], min[1], min[2] - 8.0];
        let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
        (origin, size)
    }
}

/// The version of the 1.26.60 document, from which the one-box object is no alternative.
const V1_26_60: FormatVersion = known::V1_26_60;
/// The version of the 1.26.70 document, from which a box is `min`/`max` and no longer
/// `origin`/`size`.
const V1_26_70: FormatVersion = known::V1_26_70;
/// The first version vanilla reads with the cereal document.
const V1_26_20: FormatVersion = known::V1_26_20;
/// The most boxes the game's constraint allows; the 1.26.20 constraint allows the same number.
const MAX_BOXES: usize = 16;

/// What the reader of a document of `version` says of the section's `minecraft:collision_box`
/// (`raw`, at `at`), and whether it is one box written as an object:
///
/// - below 1.26.60 (the 1.26.20 struct, and the conversion of a legacy document): `min` and
///   `max` are no members of the box (an `UnrecognizedField` each, which the strict
///   slice makes an error; the value is kept with the box's unknown members); in a cereal
///   document the 1.26.20 constraint holds: at most 16 boxes, each member in its range, each
///   box inside `(0, 0, 0)`–`(16, 24, 16)` with the 1.26.20 text, an error that fails the
///   block (the game refuses to load a block whose collision description overflows these limits);
/// - from 1.26.60: the object is no alternative of the component (`InvalidType`, an error;
///   the component's schema is a variant of a bool or a vector of boxes, so an object matches
///   neither). A box binds `origin`/`size` alone below 1.26.70 and `min`/`max` alone from it:
///   the pair of the other version is an unknown member, an error, and the constraint of the
///   version holds on the pair it reads.
pub(crate) fn read_collision_box(
    map: &mut ComponentMap<BlockComponent>,
    one: bool,
    at: &JsonPath,
    version: FormatVersion,
    unknown: Severity,
    d: &mut Diagnostics,
) -> bool {
    let Some(CollisionBox::Boxes(boxes)) = map.get_mut::<CollisionBox>() else {
        return false;
    };
    let box_at = |index: usize| {
        let mut path = at.clone();
        if !one {
            path.push_index(index);
        }
        path
    };
    if version >= V1_26_60 && one {
        d.push(Diagnostic::of(&core_codes::INVALID_TYPE).at(at.clone()));
        return false;
    }
    // The pair the version does not bind.
    let unbound = if version >= V1_26_70 {
        ["origin", "size"]
    } else {
        ["min", "max"]
    };
    for (index, b) in boxes.iter_mut().enumerate() {
        for name in unbound {
            let slot = match name {
                "origin" => &mut b.origin,
                "size" => &mut b.size,
                "min" => &mut b.min,
                _ => &mut b.max,
            };
            if let Some(value) = slot.take() {
                let mut path = box_at(index);
                path.push(name);
                // An unknown member of this box, at `unknown` (the strict slice's error, which
                // refuses the block). Below 1.26.20 the game's description binds origin and size
                // alone and says nothing of an unknown member, so the crate reports it as an
                // information.
                let severity = if version >= V1_26_20 {
                    unknown
                } else {
                    Severity::Info
                };
                d.push(
                    Diagnostic::of(&core_codes::UNRECOGNIZED_FIELD)
                        .severity(Severity::Error)
                        .severity(severity)
                        .at(path),
                );
                let json =
                    bedrock_addon_core::versioning::write_payload(&value).unwrap_or(Value::NULL);
                d.unknown_mut().put(&box_at(index), name, json);
            }
        }
    }
    if version >= V1_26_60 {
        newest_constraint(boxes, at, version, d);
        return false;
    }
    if version >= V1_26_20
        && let Some(finding) = legacy_constraint(boxes, one, at)
    {
        d.push(finding);
    }
    one
}

/// The 1.26.20 constraint on the boxes of a section (`one`: written as one object): `None`
/// when they keep it. The ranges of the members are the 1.26.60 box's (a 1.26.20 document
/// with a size of 19 in y loads, so the 1.26.20 ranges are no tighter), the bounds `(0, 0, 0)`–`(16, 24, 16)` with x and z shifted by 8.
pub(crate) fn legacy_constraint(
    boxes: &[CollisionBoundingBox],
    one: bool,
    at: &JsonPath,
) -> Option<Diagnostic> {
    if boxes.len() > MAX_BOXES {
        return Some(Diagnostic::of(&core_codes::INVALID_VALUE).at(at.clone()));
    }
    let ranged = boxes
        .iter()
        .all(|b| in_ranges(b.origin, ORIGIN_RANGES) && in_ranges(b.size, SIZE_RANGES));
    let inside = boxes.iter().all(|b| within(b.corners()));
    if ranged && inside {
        return None;
    }
    let limit = if one {
        &codes::BOX_LIMIT_ONE
    } else {
        &codes::BOX_LIMIT_EACH
    };
    Some(Diagnostic::of(limit.with(["(0, 0, 0)", "(16, 24, 16)"])).at(at.clone()))
}

/// A member of a box a version binds: its name, how to read it and its range per axis.
type Member = (
    &'static str,
    fn(&CollisionBoundingBox) -> Option<Vec3>,
    [(f32, f32); 3],
);

/// The constraint of 1.26.60 and later: at most 16 boxes; each member of the pair the version
/// binds in its range; the union of the boxes inside `MIN_BOUNDS`–`MAX_BOUNDS`. Each break is an
/// error.
fn newest_constraint(
    boxes: &[CollisionBoundingBox],
    at: &JsonPath,
    version: FormatVersion,
    d: &mut Diagnostics,
) {
    if boxes.len() > MAX_BOXES {
        d.push(Diagnostic::of(&core_codes::INVALID_VALUE).at(at.clone()));
        return;
    }
    let members: [Member; 2] = if version >= V1_26_70 {
        [
            ("min", |b| b.min, MIN_MAX_RANGES),
            ("max", |b| b.max, MIN_MAX_RANGES),
        ]
    } else {
        [
            ("origin", |b| b.origin, ORIGIN_RANGES),
            ("size", |b| b.size, SIZE_RANGES),
        ]
    };
    for (index, b) in boxes.iter().enumerate() {
        for (name, value, ranges) in members {
            if !in_ranges(value(b), ranges) {
                let member = at.index(index).child(name);
                d.push(Diagnostic::of(&core_codes::INVALID_VALUE).at(member));
            }
        }
    }
    // The union must lie within the bounds; the game's one message is "Invalid box bounds"
    // inserted at the start of the area text.
    if !boxes.iter().all(|b| within(b.corners())) {
        d.push(
            Diagnostic::of(
                codes::BOX_BOUNDS.with(["(0, 0, 0)".to_owned(), "(16, 24, 16)".to_owned()]),
            )
            .at(at.clone()),
        );
    }
}

/// `origin`: x and z in `-8..=8`, y in `0..=24`.
const ORIGIN_RANGES: [(f32, f32); 3] = [(-8.0, 8.0), (0.0, 24.0), (-8.0, 8.0)];
/// `size`: x and z in `-16..=16`, y in `-24..=24`.
const SIZE_RANGES: [(f32, f32); 3] = [(-16.0, 16.0), (-24.0, 24.0), (-16.0, 16.0)];
/// `min` and `max`: x and z in `0..=16`, y in `0..=24`.
const MIN_MAX_RANGES: [(f32, f32); 3] = [(0.0, 16.0), (0.0, 24.0), (0.0, 16.0)];

/// Whether each axis of a written member is in its range (an absent member is).
fn in_ranges(value: Option<Vec3>, ranges: [(f32, f32); 3]) -> bool {
    value.is_none_or(|v| (0..3).all(|axis| (ranges[axis].0..=ranges[axis].1).contains(&v[axis])))
}

/// Whether the corners lie inside `(0, 0, 0)`–`(16, 24, 16)`.
fn within((min, max): ([f32; 3], [f32; 3])) -> bool {
    let limit = [16.0, 24.0, 16.0];
    (0..3).all(|axis| {
        (0.0..=limit[axis]).contains(&min[axis]) && (0.0..=limit[axis]).contains(&max[axis])
    })
}

/// Converts a legacy `origin`/`size` box to its `min`/`max` corners, as the game's upgrade does.
fn legacy_aabb(origin: Vec3, size: Vec3) -> ([f32; 3], [f32; 3]) {
    let a = [origin[0] + 8.0, origin[1], origin[2] + 8.0];
    let b = [a[0] + size[0], a[1] + size[1], a[2] + size[2]];
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    ([16.0 - hi[0], lo[1], lo[2]], [16.0 - lo[0], hi[1], hi[2]])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::vec3;

    /// A legacy box of origin `(0, 0, 0)` and size `(8, 12, 8)` loads as the game's own tests
    /// expect: `min` is (0, 0, 8) and `max` is (8, 12, 16).
    #[test]
    fn the_step_mirrors_x_as_the_game_expects() {
        let b = CollisionBoundingBox::from_origin_size(vec3(0.0, 0.0, 0.0), vec3(8.0, 12.0, 8.0));
        assert_eq!(b.min, Some(vec3(0.0, 0.0, 8.0)));
        assert_eq!(b.max, Some(vec3(8.0, 12.0, 16.0)));
        assert_eq!((b.origin, b.size), (None, None));
    }

    /// Two examples of the conversion.
    #[test]
    fn worked_examples_convert_as_stated() {
        let b =
            CollisionBoundingBox::from_origin_size(vec3(-8.0, 0.0, -8.0), vec3(4.0, 16.0, 16.0));
        assert_eq!(b.corners(), ([12.0, 0.0, 0.0], [16.0, 16.0, 16.0]));
        let full =
            CollisionBoundingBox::from_origin_size(vec3(-8.0, 0.0, -8.0), vec3(16.0, 16.0, 16.0));
        assert_eq!(full.corners(), ([0.0, 0.0, 0.0], [16.0, 16.0, 16.0]));
    }

    /// The writer's inverse gives back a box the step converts to the same corners.
    #[test]
    fn the_legacy_form_converts_back_to_the_same_corners() {
        for (origin, size) in [
            (vec3(-5.0, 4.0, 1.0), vec3(10.0, 7.0, 7.0)),
            (vec3(8.0, 0.0, 8.0), vec3(-16.0, 16.0, -16.0)),
            (vec3(-8.0, 5.0, -8.0), vec3(16.0, 19.0, 16.0)),
        ] {
            let converted = CollisionBoundingBox::from_origin_size(origin, size);
            let (o, s) = converted.legacy_origin_size();
            assert_eq!(
                CollisionBoundingBox::from_origin_size(o, s).corners(),
                converted.corners()
            );
        }
    }
}
