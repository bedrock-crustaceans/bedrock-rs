//! Every finding of a geometry file read on its own, loaded or rejected, is in the file's pack
//! and file.

use bedrock_addon_test_support::assert_located;

use crate::common::{load, loaded, rejected, with_bone};

const PATH: &str = "models/entity/x.json";

#[test]
fn geometry_findings_carry_the_file_and_pack() {
    let document = loaded(load(&with_bone("1.12.0", r#", "unknown_member": 1"#)));
    assert_located(document.diagnostics().iter(), PATH);
    assert_located(rejected(load("{")).iter(), PATH);
}
