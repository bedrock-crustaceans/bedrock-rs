//! Format 1.26.20: the first cereal document (`[1.26.20, 1.26.60)`). Its step is
//! `upgradeCollisionBoxObjectToArray_1_26_60`: a box written as one object is an array of one.

use crate::read::{CEREAL, parse_document};
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::molang::MolangFields;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct, Versioned};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

/// A block document of `[1.26.20, 1.26.60)`, and the conversion of a legacy document: the
/// newest block's members, each collision box held as 1.26.20 reads it (`origin`/`size`).
#[derive(Clone, Debug, PartialEq, MolangFields)]
pub struct Block {
    /// The document. Its `minecraft:collision_box` values hold the boxes as written; one box
    /// written as an object is a list of one.
    #[schema(flatten)]
    pub block: crate::Block,
    /// The sections (`None` the base, `Some(i)` permutation `i`) whose collision box is one
    /// box written as an object, the 1.26.20 alternative the 1.26.60 component lacks.
    #[schema(skip)]
    pub one_box: Vec<Option<usize>>,
}

impl Versioned for Block {
    const VERSION: FormatVersion = CEREAL;
}

impl VersionStruct for Block {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        parse_document(payload, cx, d).map(|(block, one_box)| Block { block, one_box })
    }

    fn write(&self) -> Result<Value, EncodeError> {
        let mut payload = self.block.write_at(CEREAL)?;
        for section in &self.one_box {
            let components = match section {
                None => payload
                    .as_object_mut()
                    .and_then(|payload| payload.get_mut("components")),
                Some(index) => payload
                    .as_object_mut()
                    .and_then(|payload| payload.get_mut("permutations"))
                    .and_then(Value::as_array_mut)
                    .and_then(|permutations| permutations.get_mut(*index))
                    .and_then(Value::as_object_mut)
                    .and_then(|permutation| permutation.get_mut("components")),
            };
            if let Some(collision) = components
                .and_then(Value::as_object_mut)
                .and_then(|components| components.get_mut("minecraft:collision_box"))
                && let Some(first) = collision
                    .as_array()
                    .filter(|boxes| boxes.len() == 1)
                    .and_then(|boxes| boxes.first())
                    .cloned()
            {
                *collision = first;
            }
        }
        Ok(payload)
    }
}

/// `upgradeCollisionBoxObjectToArray_1_26_60`: a box written as one object is an array of one
/// (the document holds it so already: `one_box` only says how the 1.26.20 struct writes it back).
/// The boxes stay `origin`/`size`: the 1.26.70 step turns them into `min`/`max`.
impl Upgrade for Block {
    type Next = super::v1_26_60::Block;

    fn upgrade(self, _: &mut UpgradeCx<'_>) -> Self::Next {
        super::v1_26_60::Block { block: self.block }
    }
}
