use bedrock_addon_macros::Json;

fn hand(_: &u8, _: &mut bedrock_addon_json::Writer) -> Result<(), bedrock_addon_json::EncodeError> {
    Ok(())
}

// Every key of `#[schema(..)]` is one of the derive's: an unknown one, one written with a path, a
// flag given a value, a name that is no string and a key out of its place are each refused at
// the key.
#[derive(Json)]
#[schema(skip, colour = "red")]
pub struct Keys {
    #[schema(opaque, schema::min = 0)]
    pub a: Option<i32>,
    #[schema(flatten = true, rename = name)]
    pub b: u8,
    #[schema(transparent, rename_all = "camelCase")]
    pub c: u8,
    #[schema(via = String, write_with = hand)]
    pub d: u8,
    #[schema(omit_empty, skip_write_if = Vec::is_empty)]
    pub e: Vec<u8>,
    #[schema]
    pub f: u8,
}

#[derive(Json)]
#[schema(rename = "kind")]
pub enum Kind {
    #[schema(skip, via = String)]
    A,
}

fn main() {}
