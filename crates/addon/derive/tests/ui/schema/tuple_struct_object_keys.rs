use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{Schema, UnknownRule};

fn rule(_: &mut Pair, _: &Node<'_>, _: &mut Read<'_>) {}
fn guard(_: &Node<'_>, _: &mut Read<'_>) -> bool {
    true
}
fn unknown(_: &str, _: &Node<'_>, _: &mut Read<'_>) -> UnknownRule {
    UnknownRule::Silent
}
fn absent(_: &Node<'_>, _: &mut Read<'_>) -> Option<i32> {
    None
}

#[derive(Schema)]
#[json(after_members = rule, guard = guard, quiet = "a")]
#[json(unknown = "silent", unknown_with = unknown)]
struct Pair(i32, i32);

#[derive(Schema)]
struct Fields(
    #[json(guard = guard)] i32,
    #[json(ends)] i32,
    #[json(scope)] i32,
    #[json(if_kind)] Option<i32>,
    #[json(reads_absent)] Option<i32>,
    #[json(absent_with = absent)] Option<i32>,
);

fn main() {}
