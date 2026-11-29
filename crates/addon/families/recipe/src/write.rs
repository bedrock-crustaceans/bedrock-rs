//! Writing a recipe back as JSON: the members the author wrote, in the order vanilla reads
//! them. The unknown members are the document's table, which its writer puts after the known
//! ones of their object.
//!
//! The payload structs write themselves, but for the three whose members are read in another
//! order than vanilla's own files write them: those are written here.

use super::{BrewingMix, Recipe, Shaped, Shapeless};
use bedrock_addon_json::Writing;
use bedrock_addon_json::{EncodeError, ToJson, WriteStyle, Writer, write_text};

impl Recipe {
    /// Writes the recipe as JSON text to `out`.
    pub(super) fn write_into(
        &self,
        out: &mut Vec<u8>,
        style: WriteStyle,
    ) -> Result<(), EncodeError> {
        write_text(&File(self), out, style, Writing::REAL)
    }
}

/// The document of a recipe: `format_version` when the recipe has one, then the payload under
/// its key.
struct File<'a>(&'a Recipe);

impl ToJson for File<'_> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        let recipe = self.0;
        w.begin_object()?;
        super::types::each!(recipe, r => {
            if let Some(version) = r.format_version {
                w.member("format_version", &version.to_string())?;
            }
        });
        w.key(recipe.kind().payload_key())?;
        super::types::each!(recipe, r => w.write(r))?;
        w.end_object()
    }
}

/// `minecraft:recipe_shaped`: the pattern and its key before the result.
pub(crate) fn shaped(r: &Shaped, w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_object()?;
    w.member("description", &r.description)?;
    w.member_opt("tags", &r.tags)?;
    w.member_opt("priority", &r.priority)?;
    w.member_opt("assume_symmetry", &r.assume_symmetry)?;
    w.member("pattern", &r.pattern)?;
    w.member("key", &r.key)?;
    w.member("result", &r.result)?;
    w.member_opt("unlock", &r.unlock)?;
    w.end_object()
}

/// `minecraft:recipe_shapeless`: the ingredients before the result.
pub(crate) fn shapeless(r: &Shapeless, w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_object()?;
    w.member("description", &r.description)?;
    w.member_opt("tags", &r.tags)?;
    w.member_opt("priority", &r.priority)?;
    w.member("ingredients", &r.ingredients)?;
    w.member("result", &r.result)?;
    w.member_opt("unlock", &r.unlock)?;
    w.end_object()
}

/// `minecraft:recipe_brewing_mix`: the input before the reagent.
pub(crate) fn brewing_mix(r: &BrewingMix, w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_object()?;
    w.member("description", &r.description)?;
    w.member_opt("tags", &r.tags)?;
    w.member("input", &r.input)?;
    w.member("reagent", &r.reagent)?;
    w.member("output", &r.output)?;
    w.end_object()
}
