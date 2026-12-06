use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::Schema;

fn beside(_: &Node<'_>, _: &Node<'_>, _: &mut Read<'_>) -> Option<i32> {
    None
}
fn absent(_: &Node<'_>, _: &mut Read<'_>) -> Option<i32> {
    None
}

#[derive(Schema)]
struct Beside {
    #[schema(reads_absent, read_beside = beside)]
    a: Option<i32>,
    #[schema(reads_absent, absent_with = absent)]
    b: Option<i32>,
}

fn main() {}
