//! Writing one material file or list back. A member the value does not hold is not written,
//! and a value the loader would refuse or read differently is refused.

use bedrock_addon_json::Object;

use super::file::{Listed, MaterialDef, MaterialFile, MaterialFileForm, MaterialKey, Variant};
use super::list::MaterialList;
use super::read::{MATERIALS, path_in_file, read_list, read_root};
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::schema::{write_value, write_value_with};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::UnknownMembers;
use bedrock_addon_json::{EncodeError, MAX_JSON_DEPTH, ToJson, Value, Writing};

/// Appends the members of `extra`.
fn put_extra(object: &mut Object, extra: &UnknownMembers) {
    for (key, value) in extra.iter() {
        object.insert(key, value.clone());
    }
}

/// Inserts `value` when there is one.
fn put(object: &mut Object, key: &str, value: Option<impl Into<Value>>) {
    if let Some(value) = value {
        object.insert(key, value);
    }
}

/// Inserts what the derived writer makes of `value`, when there is one.
fn put_written<T: ToJson + ?Sized>(
    object: &mut Object,
    at: &JsonPath,
    key: &str,
    value: Option<&T>,
) -> Result<(), EncodeError> {
    if let Some(value) = value {
        let written = write_value(value).map_err(|error| error.below(&at.child(key)))?;
        object.insert(key, written);
    }
    Ok(())
}

/// The three spellings of a list member, each written when it is there.
fn put_listed<T>(
    object: &mut Object,
    key: &str,
    listed: &Listed<T>,
    mut write: impl FnMut(&str, &[T]) -> Result<Value, EncodeError>,
) -> Result<(), EncodeError> {
    let spellings = [
        (String::from(key), &listed.replace),
        (format!("+{key}"), &listed.add),
        (format!("-{key}"), &listed.sub),
    ];
    for (key, list) in spellings {
        if let Some(list) = list {
            let value = write(&key, list)?;
            object.insert(key, value);
        }
    }
    Ok(())
}

/// A float as JSON: a whole number as an integer, anything else in the shortest decimal that
/// reads back to the same float, the zero of the file with its sign. One that is not finite has
/// no JSON spelling and is refused at `key` below `at`.
fn float_json(at: &JsonPath, key: &str, value: f32) -> Result<Value, EncodeError> {
    write_value_with(&value, Writing::WHOLE).map_err(|error| error.below(&at.child(key)))
}

/// Writes materials and variant bodies, keeping track of the place.
struct Writer {
    path: JsonPath,
}

impl Writer {
    /// A `variants` array; `depth` is its JSON nesting depth.
    fn variants(
        &mut self,
        key: &str,
        list: &[Variant],
        depth: usize,
    ) -> Result<Value, EncodeError> {
        self.path.push(key);
        let mut array = Vec::new();
        for (index, variant) in list.iter().enumerate() {
            self.path.push_index(index);
            let mut object = Object::new();
            for (name, body) in &variant.0 {
                self.path.push(name);
                let body = self.def(body, depth + 2)?;
                self.path.pop();
                object.insert(name.as_str(), Value::from(body));
            }
            self.path.pop();
            array.push(Value::from(object));
        }
        self.path.pop();
        Ok(Value::Array(array))
    }

    /// One material or variant body, an object at the JSON nesting depth `depth`. Deeper than
    /// the loader reads is refused before anything recurses further.
    fn def(&mut self, def: &MaterialDef, depth: usize) -> Result<Object, EncodeError> {
        if depth > MAX_JSON_DEPTH {
            return Err(EncodeError::unsupported(self.path.clone()));
        }
        let mut object = Object::new();
        put_listed(&mut object, "states", &def.states, |_, list| {
            write_value(list)
        })?;
        put_listed(&mut object, "defines", &def.defines, |_, list| {
            write_value(list)
        })?;
        put(&mut object, "vertexShader", def.vertex_shader.as_deref());
        put(
            &mut object,
            "fragmentShader",
            def.fragment_shader.as_deref(),
        );
        put(
            &mut object,
            "geometryShader",
            def.geometry_shader.as_deref(),
        );
        put_written(
            &mut object,
            &self.path,
            "vertexFields",
            def.vertex_fields.as_ref(),
        )?;
        put_listed(&mut object, "variants", &def.variants, |key, list| {
            self.variants(key, list, depth + 1)
        })?;
        put(&mut object, "depthFunc", def.depth_func.as_deref());
        put_written(
            &mut object,
            &self.path,
            "frontFace",
            def.front_face.as_ref(),
        )?;
        put_written(&mut object, &self.path, "backFace", def.back_face.as_ref())?;
        put_written(
            &mut object,
            &self.path,
            "stencilRefOverride",
            def.stencil_ref_override.as_ref(),
        )?;
        put(&mut object, "stencilRef", def.stencil_ref.map(i64::from));
        put(
            &mut object,
            "stencilReadMask",
            def.stencil_read_mask.map(i64::from),
        );
        put(
            &mut object,
            "stencilWriteMask",
            def.stencil_write_mask.map(i64::from),
        );
        put(&mut object, "blendSrc", def.blend_src.as_deref());
        put(&mut object, "blendDst", def.blend_dst.as_deref());
        put(&mut object, "alphaSrc", def.alpha_src.as_deref());
        put(&mut object, "alphaDst", def.alpha_dst.as_deref());
        put_listed(
            &mut object,
            "samplerStates",
            &def.sampler_states,
            |_, list| write_value(list),
        )?;
        if let Some(bias) = def.depth_bias {
            object.insert("depthBias", float_json(&self.path, "depthBias", bias)?);
        }
        if let Some(bias) = def.slope_scaled_depth_bias {
            let key = "slopeScaledDepthBias";
            object.insert(key, float_json(&self.path, key, bias)?);
        }
        put(&mut object, "msaaSupport", def.msaa_support.as_deref());
        put(&mut object, "primitiveMode", def.primitive_mode.as_deref());
        put_written(
            &mut object,
            &self.path,
            "renderTargetFormats",
            def.render_target_formats.as_ref(),
        )?;
        put(
            &mut object,
            "isAnimatedTexture",
            def.is_animated_texture.clone(),
        );
        put_extra(&mut object, &def.extra);
        Ok(object)
    }

    /// The material map of `file` at the JSON nesting depth `depth`.
    fn map(
        &mut self,
        file: &MaterialFile,
        into: &mut Object,
        depth: usize,
    ) -> Result<(), EncodeError> {
        for (key, def) in &file.materials {
            let text = key.to_string();
            self.path.push(&text);
            // A key that splits at another colon on the way back is another key.
            if MaterialKey::parse(&text) != *key {
                return Err(EncodeError::unsupported(self.path.clone()));
            }
            let def = self.def(def, depth + 1)?;
            self.path.pop();
            into.insert(text, Value::from(def));
        }
        Ok(())
    }
}

/// Whether the client unwraps a wrapper of `version`.
fn passes_gate(version: &bedrock_addon_core::version::SemVersion) -> bool {
    (version.major, version.minor, version.patch) == (1, 0, 0)
        && version.pre_release.is_empty()
        && !version.is_any()
}

/// The file as JSON, checked to read back as `file`.
pub(super) fn file_json(file: &MaterialFile) -> Result<Value, EncodeError> {
    let mut writer = Writer {
        path: JsonPath::new(),
    };
    let mut root = Object::new();
    let mut stem = "";
    match &file.form {
        MaterialFileForm::Wrapped { version } => {
            writer.path.push(MATERIALS);
            let at = writer.path.child("version");
            // The wrapper's own member cannot be a material's key.
            let clash = file.materials.contains_key(&MaterialKey::new("version"));
            if !passes_gate(version) || clash {
                return Err(EncodeError::unsupported(at.clone()));
            }
            let mut inner = Object::new();
            inner.insert("version", version.to_string());
            writer.map(file, &mut inner, 2)?;
            writer.path.pop();
            // The members of the map that are no material stay in the map.
            put_extra(&mut inner, &file.extra);
            root.insert(MATERIALS, Value::from(inner));
        }
        MaterialFileForm::Flat => writer.map(file, &mut root, 1)?,
        MaterialFileForm::Single {
            stem: name,
            wrapper,
        } => {
            stem = name;
            let only = file.materials.get(&MaterialKey::new(name.as_str()));
            let Some(def) = only.filter(|_| file.materials.len() == 1) else {
                return Err(EncodeError::unsupported(writer.path.clone()));
            };
            if def.vertex_shader.is_none() {
                writer.path.push("vertexShader");
                return Err(EncodeError::unsupported(writer.path.clone()));
            }
            match wrapper {
                Some(version) => {
                    writer.path.push(MATERIALS);
                    if !passes_gate(version) {
                        writer.path.push("version");
                        return Err(EncodeError::unsupported(writer.path.clone()));
                    }
                    let mut inner = Object::new();
                    inner.insert("version", version.to_string());
                    for (key, value) in &writer.def(def, 2)? {
                        inner.insert(key.as_str(), value.clone());
                    }
                    root.insert(MATERIALS, Value::from(inner));
                }
                None => root = writer.def(def, 1)?,
            }
        }
    }
    if !matches!(file.form, MaterialFileForm::Wrapped { .. }) {
        put_extra(&mut root, &file.extra);
    }
    verify(file, &root, stem)?;
    Ok(Value::from(root))
}

/// Reads `root` back as the loader would and requires it to load as `file`: a keyword the
/// loader rejects, or a member it would read into another place, is refused where it is.
fn verify(file: &MaterialFile, root: &Object, stem: &str) -> Result<(), EncodeError> {
    let wrapped = matches!(
        file.form,
        MaterialFileForm::Wrapped { .. }
            | MaterialFileForm::Single {
                wrapper: Some(_),
                ..
            }
    );
    let placed = |inner: &JsonPath| path_in_file(inner, wrapped);
    let mut found = Diagnostics::default();
    let mut read = read_root(root, stem, &|_| None, &mut found);
    // The key rules of a merge are not written: a file read on its own has none.
    for (key, def) in &mut read.materials {
        def.key_rules = file.materials.get(key).and_then(|def| def.key_rules);
    }
    // A kept error is a line of the loader's that takes the value: no refusal.
    if let Some(error) = found.iter().find(|finding| finding.rejects()) {
        let at = placed(&error.location.json_path);
        return Err(EncodeError::unsupported(at.clone()));
    }
    if read == *file {
        return Ok(());
    }
    let mut at = JsonPath::new();
    let differs = file
        .materials
        .iter()
        .find(|(key, def)| read.materials.get(*key) != Some(*def));
    if let Some((key, _)) = differs.filter(|_| read.form == file.form) {
        at.push(&key.to_string());
        at = placed(&at);
    }
    Err(EncodeError::unsupported(at.clone()))
}

/// The list as JSON, checked to read back as `list`.
pub(super) fn list_json(list: &MaterialList) -> Result<Value, EncodeError> {
    let value = write_value(&list.entries)?;
    let mut found = Diagnostics::default();
    let read = read_list(list.kind, &value, &mut found);
    let read = read.map_or_default(|read| read.entries);
    if read == list.entries {
        return Ok(value);
    }
    let mut at = JsonPath::new();
    let differs = list
        .entries
        .iter()
        .zip(&read)
        .position(|(written, read)| written != read);
    if let Some(index) = differs.filter(|_| read.len() == list.entries.len()) {
        at.push_index(index);
    }
    Err(EncodeError::unsupported(at.clone()))
}
