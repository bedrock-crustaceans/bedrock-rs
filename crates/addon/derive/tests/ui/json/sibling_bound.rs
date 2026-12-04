use bedrock_addon_derive::Json;

// A bound that names a sibling field is the add-on's: `Json` takes number bounds only.
#[derive(Json)]
pub struct Range {
    pub lo: i32,
    #[schema(min = lo)]
    pub hi: i32,
}

fn main() {}
