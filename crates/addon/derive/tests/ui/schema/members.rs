use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Inner {
    v: Option<u8>,
}

#[derive(Schema)]
struct Fed {
    #[json(flatten, members = ["a", "b"])]
    inner: Inner,
    #[json(members = ["c", "d"])]
    no_default: u8,
    #[json(members = "e", default)]
    not_a_list: u8,
    #[json(members = ["f", "f"], default)]
    twice: u8,
    #[json(members = ["g"], reads_null)]
    one_member: Option<u8>,
}

fn main() {}
