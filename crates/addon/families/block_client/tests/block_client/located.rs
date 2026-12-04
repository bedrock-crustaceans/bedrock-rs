//! Every finding of a `blocks.json` read on its own, loaded or rejected, is in the file's pack
//! and file.

use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_block_client::BlocksClient;
use bedrock_addon_test_support::assert_located;

const PATH: &str = "blocks.json";

fn parse(text: &str) -> Result<Document<BlocksClient>, Rejected> {
    BlocksClient::parse(
        &PackPath::from_static(PATH),
        text.as_bytes(),
        &LoadContext::detached(),
    )
}

#[test]
fn block_client_findings_carry_the_file_and_pack() {
    let loaded = parse(r#"{"stone": {"textures": 5}}"#).expect("it loads");
    assert_located(loaded.diagnostics().iter(), PATH);
    let rejected = parse("[]").expect_err("no object");
    assert_located(rejected.diagnostics.iter(), PATH);
}
