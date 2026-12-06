use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Inner {
    v: Option<u8>,
}

#[derive(Schema)]
struct Rules {
    #[schema(finite)]
    name: Option<String>,
    #[schema(missing = codes::INVALID_VALUE)]
    optional: Option<u8>,
    #[schema(default = 1, missing = codes::INVALID_VALUE)]
    defaulted: u8,
    #[schema(flatten, wrong_type = codes::INVALID_VALUE)]
    inner: Inner,
}

#[derive(Schema)]
#[schema(string_only)]
struct NotAnEnum {
    v: u8,
}

fn main() {}
