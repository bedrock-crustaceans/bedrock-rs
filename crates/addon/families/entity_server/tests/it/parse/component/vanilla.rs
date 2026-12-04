//! The vanilla 1.26.60 entities: the components 1.26.60 types first, read typed.

use bedrock_addon_family_entity_server::component::{
    Attack, Buoyant, DashAction, DismountMode, Healable, Inventory, MovementBasic, MovementSway,
    PushableByBlock, Rideable, Shareables, Strength,
};

use crate::common::component::*;

/// The entity files of vanilla's `vanilla_1.26.60` pack (copied from the 1.26.60 game files)
/// read the components 1.26.60 types first as their typed values.
#[test]
fn the_vanilla_1_26_60_entities_read_their_new_components_typed() {
    let cushion = vanilla_1_26_60("cushion");
    let rideable = cushion
        .components
        .get::<Rideable>()
        .expect("cushion rideable");
    assert_eq!(rideable.dismount_mode, DismountMode::OnTopCenter);
    assert_eq!(
        rideable.seats[0].rotate_rider_by,
        bedrock_addon_core::molang::Molang::Const(-90.0)
    );
    assert!(somewhere::<PushableByBlock>(&vanilla_1_26_60("fireball")));
    let fox = vanilla_1_26_60("fox");
    assert!(somewhere::<MovementBasic>(&fox) && somewhere::<Shareables>(&fox));
    assert!(somewhere::<Attack>(&fox));
    let horse = vanilla_1_26_60("horse");
    assert!(somewhere::<Buoyant>(&horse) && somewhere::<Healable>(&horse));
    assert!(somewhere::<Inventory>(&horse));
    assert!(somewhere::<Strength>(&vanilla_1_26_60("llama")));
    let nautilus = vanilla_1_26_60("zombie_nautilus");
    assert!(somewhere::<MovementSway>(&nautilus) && somewhere::<Attack>(&nautilus));
    assert!(somewhere::<DashAction>(&nautilus) && somewhere::<Inventory>(&nautilus));
}
