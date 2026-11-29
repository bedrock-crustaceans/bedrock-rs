use bedrock_addon_derive::Json;

fn hand(_: &u8, _: &mut bedrock_addon_json::Writer) -> Result<(), bedrock_addon_json::EncodeError> {
    Ok(())
}

// Every key of `#[json(..)]` is one of the derive's: an unknown one, one written with a path, a
// flag given a value, a name that is no string and a key out of its place are each refused at
// the key.
#[derive(Json)]
#[json(skip, colour = "red")]
pub struct Keys {
    #[json(opaque, schema::min = 0)]
    pub a: Option<i32>,
    #[json(flatten = true, rename = name)]
    pub b: u8,
    #[json(transparent, rename_all = "camelCase")]
    pub c: u8,
    #[json(via = String, write_with = hand)]
    pub d: u8,
    #[json(omit_empty, skip_write_if = Vec::is_empty)]
    pub e: Vec<u8>,
    #[json]
    pub f: u8,
}

#[derive(Json)]
#[json(rename = "kind")]
pub enum Kind {
    #[json(skip, via = String)]
    A,
}

fn main() {}
