use bedrock_addon_derive::Json;

// The add-on's keys are `Schema`'s: `Json` refuses each at the key, and takes the JSON-level
// `min` beside them.
#[derive(Json)]
#[schema(since_format = "1.20.0")]
pub struct Shape {
    #[schema(min = 0, molang)]
    pub size: Option<i32>,
    #[schema(fallback = 1, getter = "speed")]
    pub speed: Option<i32>,
}

fn main() {}
