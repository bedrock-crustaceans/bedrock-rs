use bedrock_addon_derive::Json;

// A transparent newtype is its field: a field the writer leaves out leaves it no value.
#[derive(Json)]
#[json(transparent)]
pub struct Skipped(#[json(skip_write)] u8);

fn main() {}
