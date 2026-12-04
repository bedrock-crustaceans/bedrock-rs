use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Inner {
    v: Option<u8>,
}

#[derive(Schema)]
struct Fed {
    #[schema(flatten, members = ["a", "b"])]
    inner: Inner,
    #[schema(members = ["c", "d"])]
    no_default: u8,
    #[schema(members = "e", default)]
    not_a_list: u8,
    #[schema(members = ["f", "f"], default)]
    twice: u8,
    #[schema(members = ["g"], reads_null)]
    one_member: Option<u8>,
}

fn main() {}
