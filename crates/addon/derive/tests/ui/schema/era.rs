use bedrock_addon_core::diagnostic::{Class, CodeDef, Kind};
use bedrock_addon_json::UnknownMembers;
use bedrock_addon_core::schema::{Schema, VersionRange};
use bedrock_addon_core::version::FormatVersion;

const OLD: VersionRange = VersionRange::below(FormatVersion::new(1, 20, 80));
static LINE: CodeDef<0> = CodeDef::new("test/line", Kind::InvalidValue, Class::KeptError, "line");

#[derive(Schema)]
struct Inner {
    v: Option<u8>,
}

#[derive(Schema)]
struct Gated {
    #[schema(flatten, era(OLD, wrong_type = LINE))]
    inner: Inner,
    #[schema(era(OLD, colour = LINE))]
    unknown_key: Option<u8>,
    #[schema(era(OLD))]
    no_key: Option<u8>,
    #[schema(era(OLD, missing = LINE, missing = LINE))]
    twice: Option<u8>,
    #[schema(era(OLD, wrong_type = LINE))]
    extra: UnknownMembers,
    #[schema(era(OLD, molang = bedrock_addon_core::molang::MolangFieldSpec::KEPT))]
    plain_molang: Option<u8>,
}

fn main() {}
