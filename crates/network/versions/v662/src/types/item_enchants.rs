use bedrock_network_version_traits::ProtoVersion;
use bedrock_network_macros::ProtoCodec;

#[derive(ProtoCodec, Clone, Debug)]
pub struct ItemEnchants<V: ProtoVersion> {
    #[endianness(le)]
    pub slot: i32,

    pub equip_enchantments: Vec<ItemEnchant<V>>,
    pub held_enchantments: Vec<ItemEnchant<V>>,
    pub self_enchantments: Vec<ItemEnchant<V>>,
}

#[derive(ProtoCodec, Clone, Debug)]
pub struct ItemEnchant<V: ProtoVersion> {
    pub enchant_type: V::EnchantType,
    pub enchant_level: i8,
}
