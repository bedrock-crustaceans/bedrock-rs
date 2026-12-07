//! Format 1.26.60: the struct and the step to 1.26.70, the newest.
//!
//! The struct is the newest struct's shape read at 1.26.60: every component that 1.26.60 types
//! is read strictly. The game's step to 1.26.70 (`upgrade_v1_26_70`) converts two components
//! of the older shape: `minecraft:trail`, which the read of the older document gives in its
//! newer shape (see `component/older.rs`), and `minecraft:projectile`, whose `impact_damage` the
//! step gives `scale_damage_with_difficulty: false`: the member 1.26.70 adds is on by default,
//! and a document below it behaves as before.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::molang::MolangFields;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::version::known;
use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct, Versioned};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

use crate::component::Projectile;
use crate::{read, write};

/// An entity document as written in format 1.26.60 (up to 1.26.70): the newest struct's shape,
/// each component read by the version the document was written in.
#[derive(Clone, Debug, PartialEq, MolangFields)]
#[schema(transparent)]
pub struct Entity(pub crate::Entity);

impl Versioned for Entity {
    const VERSION: FormatVersion = known::V1_26_60;
}

impl VersionStruct for Entity {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        read::entity(payload, cx, d).map(Self)
    }

    fn write(&self) -> Result<Value, EncodeError> {
        write::payload(&self.0, false)
    }
}

/// 1.26.60 → 1.26.70: every projectile's `impact_damage`, in `components` and in each component
/// group, stops scaling with the difficulty. The trail's conversion is done by the read of the
/// struct.
impl Upgrade for Entity {
    type Next = crate::Entity;

    fn upgrade(self, _: &mut UpgradeCx<'_>) -> Self::Next {
        let mut entity = self.0;
        let groups = entity.component_groups.values_mut();
        let groups = groups.map(|group| &mut group.components);
        for components in std::iter::once(&mut entity.components).chain(groups) {
            if let Some(damage) = components
                .get_mut::<Projectile>()
                .and_then(|projectile| projectile.on_hit.as_mut())
                .and_then(|on_hit| on_hit.impact_damage.as_mut())
            {
                damage.scale_damage_with_difficulty = false;
            }
        }
        entity
    }
}
