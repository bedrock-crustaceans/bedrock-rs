//! The curves of an effect.

use bedrock_addon_family_particle::Curve;

use crate::common::{LEGACY, effect_with, findings, loaded, object};

/// 1.15.0 is no gate: a `bezier_chain` curve loads at 1.10.0.
#[test]
fn a_bezier_chain_curve_reads_at_1_10_0() {
    let text = effect_with(
        LEGACY,
        r#""curves": {"variable.fade": {"type": "bezier_chain", "input": "variable.particle_age", "nodes": {"0.0": {"value": 1, "slope": 0}, "1.0": {"value": 0, "slope": -1}}}}"#,
    );
    let effect = loaded(&text);
    assert_eq!(findings(effect.diagnostics()), [] as [&str; 0]);
    let curves = effect.curves.as_ref().expect("curves");
    let Some(Curve::BezierChain(curve)) = curves.get("variable.fade") else {
        panic!("{curves:?}");
    };
    assert_eq!(curve.input, object("variable.particle_age", 13));
    assert_eq!(curve.nodes.len(), 2);
    assert_eq!(curve.nodes["1.0"].values(), (0.0, 0.0));
    assert_eq!(curve.nodes["1.0"].slopes(), (-1.0, -1.0));
}
