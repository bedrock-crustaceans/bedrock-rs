use bedrock_addon_core::diagnostic::{Code, codes};
use bedrock_addon_core::schema::Schema;

fn low() -> Code {
    Code::from(&codes::INVALID_VALUE)
}

#[derive(Schema)]
struct NoBound {
    #[json(low_code = low())]
    a: Option<u8>,
    #[json(max = 5, low_code = low())]
    b: Option<u8>,
    #[json(kept)]
    c: Option<u8>,
}

fn main() {}
