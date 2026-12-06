use bedrock_addon_macros::Json;

// A transparent newtype is its field: a field the writer leaves out leaves it no value.
#[derive(Json)]
#[schema(transparent)]
pub struct Skipped(#[schema(skip_write)] u8);

fn main() {}
