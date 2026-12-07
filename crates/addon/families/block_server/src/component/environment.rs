//! `environment_attribute_notification`: the block's states follow environment attributes.

use bedrock_addon_core::schema::Schema;
use bedrock_addon_json::Value;

/// `minecraft:environment_attribute_notification` (beta document, base-game packs, base
/// components only): states of the block that follow environment attributes.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct EnvironmentAttributeNotification {
    /// JSON `notifications`; required.
    pub notifications: Vec<AttributeNotification>,
}

/// One entry of `notifications`: an environment attribute and the states it sets.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct AttributeNotification {
    /// JSON `environment_attribute`: the attribute's identifier; required.
    pub environment_attribute: String,
    /// JSON `states`.
    pub states: Option<Vec<StateMapping>>,
}

/// One entry of `states`: a block state and the value it takes for each attribute value.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct StateMapping {
    /// JSON `state`: the state's name; required.
    pub state: String,
    /// JSON `values`; required.
    pub values: Vec<StateValueMapping>,
}

/// One entry of `values`. Both members are required; the game binds them as a bool or a
/// string, which the crate keeps as written.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct StateValueMapping {
    /// JSON `environment_attribute_value`.
    pub environment_attribute_value: Value,
    /// JSON `state_value`.
    pub state_value: Value,
}
