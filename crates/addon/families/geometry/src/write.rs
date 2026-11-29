//! Writing geometry files back: the shapes from 1.12.0 by the types' own writers (members in
//! declaration order, only those the value holds, the legacy side-cars as `__legacy`, a whole
//! float as an integer), and a file with a side-car in the shape older than 1.12.0 it was read in,
//! member by member, with the refusals of what that shape cannot hold.

use super::history::{v0_0_0, v1_8_0};
use super::types::LATEST;
use super::walk::has_geometry_name;
use super::{Bone, Cube, CubeUv, Geometry, GeometryFile, Locator};
use bedrock_addon_core::schema::write_value_with;
use bedrock_addon_core::version::{FormatVersion, known};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::Writing;
use bedrock_addon_json::{EncodeError, ToJson, Unrepresentable, Value, Writer};

type Written = Result<Value, EncodeError>;

/// A member name or an element index on the way to a value.
#[derive(Clone, Copy)]
enum Step<'a> {
    Key(&'a str),
    Index(usize),
}

/// `error` with `step` in front of its path.
fn below(error: EncodeError, step: Step<'_>) -> EncodeError {
    match error {
        EncodeError::NotRepresentable { at, what } => {
            let mut path = JsonPath::new();
            match step {
                Step::Key(key) => path.push(key),
                Step::Index(index) => path.push_index(index),
            }
            path.append(&at);
            EncodeError::not_representable(path, what)
        }
        other => other,
    }
}

/// `value` by the writer's rules for geometry: a whole float is an integer, and the zero of the
/// file keeps its sign.
pub(crate) fn whole<T: ToJson + ?Sized>(value: &T) -> Written {
    write_value_with(value, Writing::WHOLE)
}

// ---- the newest shape ------------------------------------------------------------------------

/// A file of 1.12.0 or later: `format_version`, `debug`, `minecraft:geometry`.
struct Modern<'a> {
    format_version: FormatVersion,
    debug: Option<bool>,
    geometries: &'a Vec<Geometry>,
}

impl ToJson for Modern<'_> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.begin_object()?;
        w.member("format_version", &self.format_version)?;
        w.member_opt("debug", &self.debug)?;
        w.member("minecraft:geometry", self.geometries)?;
        w.end_object()
    }
}

pub(crate) fn modern(
    format_version: FormatVersion,
    debug: Option<bool>,
    geometries: &Vec<Geometry>,
) -> Written {
    whole(&Modern {
        format_version,
        debug,
        geometries,
    })
}

impl GeometryFile {
    /// The file as JSON ([`ToJson`]).
    pub(crate) fn to_value(&self) -> Written {
        whole(self)
    }
}

/// The file in the newest shape, with `format_version` 1.26.40 for a file read from an older
/// version (its members were upgraded to that schema), with two exceptions. A file one of whose
/// geometries or bones carries a legacy side-car is written in the shape and at the
/// version it was read in ([`legacy`]): no schema from 1.12.0 declares those members. So
/// is a file below 1.8.0 with a locator object that has no `rotation`: only the shape
/// older than 1.8 declares such a locator. From 1.8.0 on a rotation-less locator object
/// has no shape at all (the 1.8 shape has no locator object, the shapes from 1.12 require
/// the member) and the write is refused with `NotRepresentable` at the locator's
/// `rotation`. A legacy-shape write reads back equal, except that a cube whose `pivot`
/// is `None` reads back with its centre, and it refuses a value its shape cannot hold at the
/// member (a cube without any member).
impl ToJson for GeometryFile {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        if self.has_legacy_members() {
            return legacy(self, w);
        }
        if let Some(at) = self.locator_without_rotation() {
            // Only the shape older than 1.8 declares a locator object without `rotation`.
            if self.format_version < known::V1_8_0 {
                return legacy(self, w);
            }
            return Err(at);
        }
        if self.geometries.is_empty() {
            return self.no_geometry(w);
        }
        w.write(&Modern {
            format_version: self.format_version.max(LATEST),
            debug: self.debug,
            geometries: &self.geometries,
        })
    }
}

impl GeometryFile {
    /// A file without a geometry: one below 1.19.30 whose every element of
    /// `minecraft:geometry` was left out as no geometry. It is written at the
    /// version it was read in, with ONE element that is no geometry, `null`: the text loads
    /// to the same file (the element is left out again, with its warning) and is written
    /// the same. No schema has a file of no geometry, and the elements themselves are
    /// not held. From 1.19.30 no file loads without a geometry, and none is written.
    fn no_geometry(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.begin_object()?;
        w.member("format_version", &self.format_version)?;
        w.member_opt("debug", &self.debug)?;
        w.key("minecraft:geometry")?;
        if self.format_version >= crate::read::V1_19_30 {
            return Err(w.refuse(Unrepresentable::Unsupported));
        }
        w.begin_array()?;
        w.null()?;
        w.end_array()?;
        w.end_object()
    }

    /// The refusal of the first locator object without `rotation`, at that member: every schema
    /// from 1.12.0 requires it, and the 1.8 schema has no locator object.
    fn locator_without_rotation(&self) -> Option<EncodeError> {
        for (g, geometry) in self.geometries.iter().enumerate() {
            for (b, bone) in geometry.bones().iter().enumerate() {
                for (name, locator) in bone.locators.iter().flatten() {
                    if matches!(locator, Locator::Placed { rotation: None, .. }) {
                        let mut error = no_place("rotation");
                        for step in [
                            Step::Key(name),
                            Step::Key("locators"),
                            Step::Index(b),
                            Step::Key("bones"),
                            Step::Index(g),
                            Step::Key("minecraft:geometry"),
                        ] {
                            error = below(error, step);
                        }
                        return Some(error);
                    }
                }
            }
        }
        None
    }

    /// A geometry or a bone of the file carries a legacy side-car.
    fn has_legacy_members(&self) -> bool {
        self.geometries
            .iter()
            .any(|g| !g.legacy.is_empty() || g.bones().iter().any(|bone| !bone.legacy.is_empty()))
    }
}

// ---- a file with legacy members, in the shape it was read in --------------------------------------

/// The refusal of the member `member`: the shape being written has no place for its value.
fn no_place(member: &str) -> EncodeError {
    below(EncodeError::unsupported(JsonPath::new()), Step::Key(member))
}

/// Refuses the member `member` of the open object when `present`: the shape being written has
/// no place for its value.
fn absent(w: &mut Writer, present: bool, member: &str) -> Result<(), EncodeError> {
    if present {
        w.key(member)?;
        return Err(w.refuse(Unrepresentable::Unsupported));
    }
    Ok(())
}

/// [`absent`] for a member of the side-car `__legacy` of the open object.
fn absent_in_side_car(w: &mut Writer, present: bool, member: &str) -> Result<(), EncodeError> {
    if present {
        w.key("__legacy")?;
        w.begin_object()?;
        return absent(w, true, member);
    }
    Ok(())
}

/// A file with legacy members as the root object of the shape older than 1.12.0: the 1.8 shape
/// for a file read at 1.8.0 or later, the one before it otherwise. A member the shape cannot
/// hold, or would not give back as it is, is refused at its path in the file as held
/// (`minecraft:geometry/<i>/…`): the file never becomes text that reads back as something else.
fn legacy(file: &GeometryFile, w: &mut Writer) -> Result<(), EncodeError> {
    if file.format_version >= FormatVersion::new(1, 12, 0) {
        return Err(first_side_car(file));
    }
    let v1_8 = file.format_version >= known::V1_8_0;
    w.begin_object()?;
    w.member("format_version", &file.format_version)?;
    w.member_opt("debug", &file.debug)?;
    let mut previous: Option<String> = None;
    for (index, g) in file.geometries.iter().enumerate() {
        let here = |e| {
            below(
                below(e, Step::Index(index)),
                Step::Key("minecraft:geometry"),
            )
        };
        let key = legacy_key(g, previous.as_deref()).map_err(here)?;
        // Written alone, so a refusal is at the member as held and not at the key it is written under.
        let value = whole(&LegacyGeometry(g, v1_8)).map_err(here)?;
        w.member(&key, &value)?;
        previous = Some(key);
    }
    w.end_object()
}

/// The refusal of a file of 1.12.0 or later that carries a side-car, which no shape from 1.12.0
/// holds: at the first geometry's or bone's `__legacy`.
fn first_side_car(file: &GeometryFile) -> EncodeError {
    let mut error = no_place("__legacy");
    for (index, g) in file.geometries.iter().enumerate() {
        let bone = g.bones().iter().position(|bone| !bone.legacy.is_empty());
        if g.legacy.is_empty() && bone.is_none() {
            continue;
        }
        if let (true, Some(bone)) = (g.legacy.is_empty(), bone) {
            error = below(below(error, Step::Index(bone)), Step::Key("bones"));
        }
        error = below(error, Step::Index(index));
        break;
    }
    below(error, Step::Key("minecraft:geometry"))
}

/// The root member name of a geometry, `identifier[:parent]`. The reader splits it at its last
/// `:`, takes only names holding `geometry.<name>` and puts the geometries in key order, so an
/// identifier or parent that would be split elsewhere, a key the pattern refuses and a key out
/// of order are refused.
fn legacy_key(g: &Geometry, previous: Option<&str>) -> Result<String, EncodeError> {
    let identifier = &g.description.identifier;
    let at_identifier = || below(no_place("identifier"), Step::Key("description"));
    let key = match &g.legacy.parent {
        Some(parent) if parent.contains(':') => {
            return Err(below(no_place("parent"), Step::Key("__legacy")));
        }
        Some(parent) => format!("{identifier}:{parent}"),
        None if identifier.contains(':') => return Err(at_identifier()),
        None => identifier.clone(),
    };
    if !has_geometry_name(&key) || previous.is_some_and(|previous| previous >= key.as_str()) {
        return Err(at_identifier());
    }
    Ok(key)
}

/// A geometry of the older shapes.
struct LegacyGeometry<'a>(&'a Geometry, bool);

impl ToJson for LegacyGeometry<'_> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        let Self(g, v1_8) = *self;
        w.begin_object()?;
        // No shape before 1.12.0 holds the newer members.
        absent(w, g.cape.is_some(), "cape")?;
        absent(
            w,
            g.item_display_transforms.is_some(),
            "item_display_transforms",
        )?;
        if v1_8 {
            absent_in_side_car(
                w,
                g.legacy.preserve_model_pose.is_some(),
                "preserve_model_pose",
            )?;
            w.member_opt("debug", &g.legacy.debug)?;
        } else {
            absent_in_side_car(w, g.legacy.debug.is_some(), "debug")?;
        }
        let d = &g.description;
        bounds(
            w,
            d.visible_bounds_width,
            d.visible_bounds_height,
            d.visible_bounds_offset,
        )
        .map_err(|e| below(e, Step::Key("description")))?;
        w.member_opt("texturewidth", &d.texture_width)?;
        w.member_opt("textureheight", &d.texture_height)?;
        w.member_opt("preserve_model_pose", &g.legacy.preserve_model_pose)?;
        if let Some(bones) = &g.bones {
            w.key("bones")?;
            w.begin_array()?;
            for bone in bones {
                w.write(&LegacyBone(bone, v1_8))?;
            }
            w.end_array()?;
        }
        w.end_object()
    }
}

/// A bone of the older shapes.
struct LegacyBone<'a>(&'a Bone, bool);

impl ToJson for LegacyBone<'_> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        let Self(b, v1_8) = *self;
        w.begin_object()?;
        absent(w, b.binding.is_some(), "binding")?;
        if !v1_8 {
            absent(w, b.parent.is_some(), "parent")?;
            absent(w, b.poly_mesh.is_some(), "poly_mesh")?;
            absent(w, b.texture_meshes.is_some(), "texture_meshes")?;
            // The step from this shape removes a `reset` that is not `true`.
            absent_in_side_car(w, b.legacy.reset == Some(false), "reset")?;
            absent_in_side_car(
                w,
                b.legacy.bind_pose_rotation.is_some(),
                "bind_pose_rotation",
            )?;
        }
        w.member("name", &b.name)?;
        w.member_opt("reset", &b.legacy.reset)?;
        w.member_opt("neverRender", &b.legacy.never_render)?;
        w.member_opt("parent", &b.parent)?;
        w.member_opt("pivot", &b.pivot)?;
        w.member_opt("rotation", &b.rotation)?;
        w.member_opt("bind_pose_rotation", &b.legacy.bind_pose_rotation)?;
        w.member_opt("mirror", &b.mirror)?;
        w.member_opt("inflate", &b.inflate)?;
        w.member_opt("debug", &b.debug)?;
        w.member_opt("render_group_id", &b.render_group_id)?;
        if let Some(cubes) = &b.cubes {
            w.key("cubes")?;
            w.begin_array()?;
            for cube in cubes {
                w.write(&LegacyCube(cube, v1_8))?;
            }
            w.end_array()?;
        }
        if let Some(locators) = &b.locators {
            w.key("locators")?;
            w.begin_object()?;
            for (name, locator) in locators {
                w.key(name)?;
                // The 1.8 schema declares the vector alone.
                if v1_8 && matches!(locator, Locator::Placed { .. }) {
                    return Err(w.refuse(Unrepresentable::Unsupported));
                }
                w.write(locator)?;
            }
            w.end_object()?;
        }
        w.member_opt("poly_mesh", &b.poly_mesh)?;
        w.member_opt("texture_meshes", &b.texture_meshes)?;
        w.end_object()
    }
}

/// A cube of the older shapes: `origin`, `size`, a box `uv`, `inflate`, `mirror`. The upgrade
/// writes the cube's centre as its `pivot`, so that pivot (or none) is the one the shape gives
/// back; the step from the oldest shape removes a cube without members.
struct LegacyCube<'a>(&'a Cube, bool);

impl ToJson for LegacyCube<'_> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        let Self(c, v1_8) = *self;
        w.begin_object()?;
        absent(w, c.rotation.is_some(), "rotation")?;
        let centre = c.centre().map(f32::to_bits);
        absent(
            w,
            c.pivot
                .is_some_and(|pivot| pivot.map(f32::to_bits) != centre),
            "pivot",
        )?;
        w.member_opt("origin", &c.origin)?;
        w.member_opt("size", &c.size)?;
        match &c.uv {
            Some(CubeUv::Box(uv)) => w.member("uv", uv)?,
            Some(CubeUv::Faces(_)) => {
                w.key("uv")?;
                return Err(w.refuse(Unrepresentable::Unsupported));
            }
            None => {}
        }
        w.member_opt("inflate", &c.inflate)?;
        w.member_opt("mirror", &c.mirror)?;
        let empty = c.origin.is_none()
            && c.size.is_none()
            && c.uv.is_none()
            && c.inflate.is_none()
            && c.mirror.is_none();
        if empty && !v1_8 {
            // The oldest step removes a cube without members. The one cube the reader leaves
            // without one is a cube whose only member was a `mirror` that is a string it does
            // not read (any other value of another type takes the cube with it); it has the
            // pivot the upgrade gave it. It is written with the member it had, as a string
            // that is not read either, the empty one: the text loads to the same cube and adds
            // no member the author did not write. A cube built without
            // anything is no cube of this shape.
            if c.pivot.is_none() {
                return Err(w.refuse(Unrepresentable::Unsupported));
            }
            w.member("mirror", "")?;
        }
        w.end_object()
    }
}

fn bounds(
    w: &mut Writer,
    width: Option<f32>,
    height: Option<f32>,
    offset: Option<[f32; 3]>,
) -> Result<(), EncodeError> {
    w.member_opt("visible_bounds_width", &width)?;
    w.member_opt("visible_bounds_height", &height)?;
    w.member_opt("visible_bounds_offset", &offset)
}

// ---- the two shapes older than 1.12.0 ----------------------------------------------------------

/// A file older than 1.12.0: `format_version`, `debug` and the geometries under their keys.
fn old_file<'a, G: ToJson + 'a>(
    w: &mut Writer,
    format_version: FormatVersion,
    debug: Option<bool>,
    geometries: impl IntoIterator<Item = (&'a String, &'a G)>,
) -> Result<(), EncodeError> {
    w.begin_object()?;
    w.member("format_version", &format_version)?;
    w.member_opt("debug", &debug)?;
    for (key, geometry) in geometries {
        w.member(key, geometry)?;
    }
    w.end_object()
}

/// The file in the shape older than 1.8.0.
impl ToJson for v0_0_0::GeometryFile {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        old_file(w, self.format_version, self.debug, &self.geometries)
    }
}

/// The file in the 1.8 shape.
impl ToJson for v1_8_0::GeometryFile {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        old_file(w, self.format_version, self.debug, &self.geometries)
    }
}
