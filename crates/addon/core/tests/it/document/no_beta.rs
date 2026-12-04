//! `NoBeta`, the beta document of a family without a beta struct.

use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::document::{Content, NoBeta};
use bedrock_addon_core::id::kind;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;

#[test]
fn no_beta_refuses_every_file_as_an_unsupported_version() {
    let path = PackPath::from_static("blocks/ruby.json");
    let rejected = NoBeta::<kind::Block>::parse(&path, b"{}", &LoadContext::detached())
        .expect_err("a family without a beta struct parses no beta file");
    assert_eq!(rejected.origin.path, path);
    assert!(
        rejected
            .diagnostics
            .first_error()
            .is_some_and(|d| d.is(&codes::UNSUPPORTED_VERSION))
    );
    assert!(NoBeta::<kind::Block>::SIDES.is_empty());
}
