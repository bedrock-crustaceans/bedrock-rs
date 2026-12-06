//! The range of a shadow file's texel size and the place of its finding.

use bedrock_addon_family_deferred_settings::ShadowSettings;

use crate::common::*;

#[test]
fn a_range_finding_has_the_place_of_its_own_value() {
    let text = shadows(r#""shadow_style": "soft_shadows", "texel_size": 4096"#);
    let d = rejects::<ShadowSettings>(&text);
    let span = d.iter().next().unwrap().location.span.expect("a span");
    let (start, end) = (span.offset as usize, (span.offset + span.len) as usize);
    assert_eq!(&text[start..end], "4096");
}
