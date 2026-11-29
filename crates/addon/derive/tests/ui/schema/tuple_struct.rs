use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[json(arity = codes::DROPPED_FIELD)]
struct Named {
    a: Option<i32>,
}

#[derive(Schema)]
#[json(arity = codes::DROPPED_FIELD)]
struct Lacking(i32, Option<i32>);

#[derive(Schema)]
struct Moved(#[json(skip)] i32, i32);

#[derive(Schema)]
struct Member(#[json(rename = "a")] i32, #[json(required)] Option<i32>);

#[derive(Schema)]
struct OnAField(#[json(arity = codes::DROPPED_FIELD)] i32);

fn main() {}
