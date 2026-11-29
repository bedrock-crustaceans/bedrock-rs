use bedrock_addon_derive::Json;

// The add-on's keys are `Schema`'s: `Json` refuses each at the key, and takes the JSON-level
// `min` beside them.
#[derive(Json)]
#[json(since_format = "1.20.0")]
pub struct Shape {
    #[json(min = 0, molang)]
    pub size: Option<i32>,
    #[json(fallback = 1, getter = "speed")]
    pub speed: Option<i32>,
}

fn main() {}
