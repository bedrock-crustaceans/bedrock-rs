//! Molang of a one-version family: `impl_no_molang!` and the walk of a `Single` struct.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::document::NoBeta;
use bedrock_addon_core::id::kind;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    Family, NoComponents, ParseCx, VersionStruct, Versioned, load, read_payload, write_payload,
};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

use super::common::*;

#[test]
fn impl_no_molang_states_a_struct_without_molang_fields() {
    use bedrock_addon_core::molang::count_sources;
    let mut ember = Ember {
        heat: 1,
        read_at: None,
    };
    assert_eq!(count_sources(&mut ember), 0);
    let read = <Ember as Content>::parse(
        &PackPath::from_static("embers.json"),
        br#"{"format_version": "1.2.0", "demo:ember": {"heat": 1}}"#,
        &LoadContext::detached(),
    )
    .expect("loads");
    assert!(
        !read
            .diagnostics()
            .iter()
            .any(|d| d.code.id() == "core/molang_not_checked"),
        "nothing to check"
    );
}

/// A one-version struct with a Molang field.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(molang_with = beam_molang)]
pub struct Beam {
    pub condition: bedrock_addon_core::molang::Molang,
}

impl Versioned for Beam {
    const VERSION: FormatVersion = FormatVersion::new(1, 0, 0);
}

impl VersionStruct for Beam {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        read_payload(payload, cx, d)
    }
    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

/// `Beam`'s Molang walk: its condition, by the default spec.
fn beam_molang(beam: &mut Beam, visitor: &mut bedrock_addon_core::molang::MolangVisitor<'_>) {
    visitor.field(
        "condition",
        &bedrock_addon_core::molang::MolangFieldSpec::DEFAULT,
        &mut beam.condition,
    );
}

/// The beam family twice: by `version_chain!` and on `Single`.
mod beam {
    use super::*;

    pub struct ByMacro;

    bedrock_addon_core::version_chain! {
        family = ByMacro;
        pub enum History {
            V1_0_0(Beam),
        }
    }

    pub struct OnSingle;

    macro_rules! family {
        ($family:ty, $any:ty) => {
            impl Family for $family {
                const NAME: &'static str = "beam";
                const PAYLOAD_KEY: &'static str = "demo:beam";
                const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
                type Latest = Beam;
                type Beta = NoBeta<kind::Block>;
                type Component = NoComponents;
                type History = $any;
            }
        };
    }

    family!(ByMacro, History);
    family!(OnSingle, bedrock_addon_core::versioning::Single<Self>);
}

const BEAM: &str = r#"{"format_version": "1.0.0", "demo:beam": {"condition": "q.is_baby"}}"#;

#[test]
fn single_walks_its_struct_for_molang_pass_two_as_a_chain_of_one_does() {
    let cx = LoadContext::detached();
    let single = load::<beam::OnSingle>(JsonSlice::new(BEAM), &cx);
    let generated = load::<beam::ByMacro>(JsonSlice::new(BEAM), &cx);
    assert!(
        single
            .diagnostics
            .iter()
            .any(|d| d.code.id() == "core/molang_not_checked"),
        "pass 2 reached the condition: {:?}",
        single.diagnostics
    );
    assert_eq!(single.diagnostics, generated.diagnostics);
}

/// The walk itself: the struct, once.
#[test]
fn single_s_molang_walk_visits_its_struct_once() {
    use bedrock_addon_core::versioning::{Single, VersionChain};
    let single = load::<beam::OnSingle>(JsonSlice::new(BEAM), &LoadContext::detached());
    let Some(mut loaded) = single.value else {
        panic!("loads")
    };
    let mut visits = 0;
    let mut sources = 0;
    <Single<beam::OnSingle> as VersionChain<beam::OnSingle>>::with_molang(&mut loaded, &mut |f| {
        visits += 1;
        sources += bedrock_addon_core::molang::count_sources(f);
    });
    assert_eq!((visits, sources), (1, 1));
}
