//! Prefixed identifiers (`geometry.`, `controller.render.`): the prefix they need and the case
//! they compare in.

use bedrock_addon_core::id::{GeometryId, Id, IdError, Kind, RenderControllerId, Syntax};

use super::common::assert_same_key;

#[test]
fn a_folding_prefixed_id_compares_without_ascii_case() {
    let written = GeometryId::new("geometry.Zombie.V2").unwrap();
    let lower = GeometryId::new("geometry.zombie.v2").unwrap();
    assert_same_key(&written, &lower);
    assert_eq!(
        written.as_str(),
        "geometry.Zombie.V2",
        "as_str keeps the case"
    );
    assert_eq!(written.namespace(), None);
    assert_eq!(written.path(), "geometry.Zombie.V2");
    assert!(!written.is_vanilla());
}

#[test]
fn the_prefix_itself_folds_when_the_kind_folds() {
    let id = GeometryId::new("Geometry.zombie").unwrap();
    assert!(id.is_well_formed());
    assert_same_key(&id, &GeometryId::new("geometry.zombie").unwrap());
}

#[test]
fn a_render_controller_needs_its_prefix() {
    assert!(RenderControllerId::new("controller.render.zombie").is_ok());
    assert!(matches!(
        RenderControllerId::new("controller.animation.zombie"),
        Err(IdError::WrongPrefix {
            expected: "controller.render."
        })
    ));
}

#[test]
fn a_wrong_prefix_is_rejected() {
    assert!(matches!(
        GeometryId::new("animation.zombie"),
        Err(IdError::WrongPrefix {
            expected: "geometry."
        })
    ));
}

#[test]
fn the_prefix_alone_is_empty() {
    assert!(matches!(GeometryId::new("geometry."), Err(IdError::Empty)));
}

/// No kind of the crate is prefixed without folding, so a test kind covers that mode.
enum CaseSensitive {}

impl Kind for CaseSensitive {
    const NAME: &'static str = "case-sensitive test kind";
    const SYNTAX: Syntax = Syntax::Prefixed {
        prefix: "controller.animation.",
        fold_case: false,
    };
    type Space = CaseSensitive;
}

type CaseSensitiveId = Id<CaseSensitive>;

#[test]
fn a_prefixed_kind_without_folding_compares_and_checks_its_prefix_exactly() {
    let lower = CaseSensitiveId::new("controller.animation.walk").unwrap();
    let upper = CaseSensitiveId::new("controller.animation.Walk").unwrap();
    assert_ne!(lower, upper);
    assert_same_key(
        &lower,
        &CaseSensitiveId::new("controller.animation.walk").unwrap(),
    );
    assert!(matches!(
        CaseSensitiveId::new("Controller.Animation.walk"),
        Err(IdError::WrongPrefix {
            expected: "controller.animation."
        })
    ));
    assert!(!CaseSensitiveId::parse("Controller.Animation.walk").is_well_formed());
    assert_ne!(
        CaseSensitiveId::parse("Controller.Animation.walk"),
        lower,
        "no folding of the prefix either"
    );
}
