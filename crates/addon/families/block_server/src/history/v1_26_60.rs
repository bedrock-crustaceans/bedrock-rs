//! Format 1.26.60 (`[1.26.60, 1.26.70)`): the cereal document whose collision boxes are still
//! `origin`/`size`. Its step is `upgradeCollisionBoxToMinMax_1_26_70`: every `minecraft:collision_box`
//! box, of the base and of each permutation, becomes `min`/`max`.

use crate::component::{CollisionBoundingBox, CollisionBox};
use crate::read::parse_document;
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::ComponentMap;
use bedrock_addon_core::molang::MolangFields;
use bedrock_addon_core::version::{FormatVersion, known};
use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct, Versioned};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

/// A block document of `[1.26.60, 1.26.70)`: the newest block's members, each collision box held
/// as 1.26.60 reads it (`origin`/`size`).
#[derive(Clone, Debug, PartialEq, MolangFields)]
pub struct Block {
    /// The document. Its `minecraft:collision_box` values hold the boxes as written.
    #[schema(flatten)]
    pub block: crate::Block,
}

impl Versioned for Block {
    const VERSION: FormatVersion = known::V1_26_60;
}

impl VersionStruct for Block {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        parse_document(payload, cx, d).map(|(block, _)| Block { block })
    }

    fn write(&self) -> Result<Value, EncodeError> {
        self.block.write_at(known::V1_26_60)
    }
}

/// `upgradeCollisionBoxToMinMax_1_26_70`: converts the base's and each permutation's
/// `minecraft:collision_box`; `true`/`false` stay, each box becomes `min`/`max` (see
/// [`CollisionBoundingBox::from_origin_size`](crate::component::CollisionBoundingBox::from_origin_size)),
/// the x axis mirrored. Silent: the game's step logs nothing.
impl Upgrade for Block {
    type Next = crate::Block;

    fn upgrade(self, _: &mut UpgradeCx<'_>) -> Self::Next {
        let mut block = self.block;
        upgrade_section(&mut block.components);
        for permutation in &mut block.permutations {
            upgrade_section(&mut permutation.components);
        }
        block
    }
}

/// One section's collision box, upgraded.
fn upgrade_section(map: &mut ComponentMap<crate::component::BlockComponent>) {
    let Some(CollisionBox::Boxes(boxes)) = map.get_mut::<CollisionBox>() else {
        return;
    };
    for b in boxes.iter_mut() {
        // (The box's unknown members stay in the document's table at its path.)
        *b = CollisionBoundingBox::from_origin_size(b.origin(), b.size());
    }
}
