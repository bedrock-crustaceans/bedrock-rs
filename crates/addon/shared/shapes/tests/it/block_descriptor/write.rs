//! Writing a block descriptor built in code.

use bedrock_addon_core::id::BlockId;
use bedrock_addon_shared_shapes::BlockDescriptor;
use bedrock_addon_test_support::value::compact;

#[test]
fn the_block_constructor_writes_the_plain_name() {
    let id = BlockId::new("minecraft:stone").unwrap();
    assert_eq!(compact(&BlockDescriptor::block(id)), r#""minecraft:stone""#);
}
