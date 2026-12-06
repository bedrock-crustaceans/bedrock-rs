use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::Schema;

fn rule(_: &mut Wrapped, _: &Node<'_>, _: &mut Read<'_>) {}
fn guard(_: &Node<'_>, _: &mut Read<'_>) -> bool {
    true
}

#[derive(Schema)]
#[schema(transparent, after_read = rule, after_members = rule, guard = guard, quiet = "a")]
struct Wrapped(i32);

fn main() {}
