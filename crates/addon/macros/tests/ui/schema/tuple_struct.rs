use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[schema(arity = codes::DROPPED_FIELD)]
struct Named {
    a: Option<i32>,
}

#[derive(Schema)]
#[schema(arity = codes::DROPPED_FIELD)]
struct Lacking(i32, Option<i32>);

#[derive(Schema)]
struct Moved(#[schema(skip)] i32, i32);

#[derive(Schema)]
struct Member(#[schema(rename = "a")] i32, #[schema(required)] Option<i32>);

#[derive(Schema)]
struct OnAField(#[schema(arity = codes::DROPPED_FIELD)] i32);

fn main() {}
