//! The server's fog stack behind `/fog`: push, pop and remove by user, the limit, and the
//! saved form.

use bedrock_addon_family_fog::{
    FOG_STACK_LIMIT, FogCommandError, FogStack, is_valid_fog_identifier,
};

fn pairs(stack: &FogStack) -> Vec<(&str, &str)> {
    stack
        .iter()
        .map(|(fog, user)| (fog.as_str(), user.as_str()))
        .collect()
}

/// A stack of sixteen fogs of user `u`, the most it holds.
fn full_stack() -> FogStack {
    let mut stack = FogStack::new();
    for n in 0..16 {
        stack.push(&format!("a:f{n}"), "u").unwrap();
    }
    stack
}

#[test]
fn a_push_of_an_invalid_fog_identifier_is_refused() {
    let mut stack = FogStack::new();
    for id in ["Bad!Id", "noname", ":x", "a:", "a:b:c", "a b:c", ""] {
        let error = stack.push(id, "u1").unwrap_err();
        assert_eq!(error, FogCommandError::InvalidFogId, "{id}");
        assert_eq!(error.lang_key(), Some("commands.fog.invalidFogId"));
    }
    assert!(stack.is_empty());
}

/// The check is on the lower-cased identifier; it is stored as given.
#[test]
fn a_fog_identifier_is_checked_lower_cased_and_stored_as_given() {
    let mut stack = FogStack::new();
    stack.push("Demo:Fog_1.x", "u1").unwrap();
    assert_eq!(pairs(&stack), [("Demo:Fog_1.x", "u1")]);
    assert!(is_valid_fog_identifier("minecraft:fog_default"));
    assert!(!is_valid_fog_identifier("minecraft"));
}

#[test]
fn a_push_onto_sixteen_fogs_is_refused() {
    assert_eq!(FOG_STACK_LIMIT, 16);
    let mut stack = full_stack();
    let error = stack.push("a:f16", "u").unwrap_err();
    assert_eq!(error, FogCommandError::LimitReached);
    assert_eq!(error.lang_key(), Some("commands.fog.limitReached"));
    assert_eq!(stack.len(), 16);
}

#[test]
fn an_invalid_identifier_is_reported_before_the_limit() {
    let mut stack = full_stack();
    assert_eq!(stack.push("bad", "u"), Err(FogCommandError::InvalidFogId));
}

#[test]
fn a_pop_makes_room_on_a_full_stack() {
    let mut stack = full_stack();
    stack.pop("u").unwrap();
    stack.push("a:f16", "u").unwrap();
    assert_eq!(stack.fog_ids().last(), Some(&"a:f16"));
}

/// The packet lists the fog identifiers, bottom to top.
#[test]
fn a_pop_takes_the_user_s_top_most_fog() {
    let mut stack = FogStack::new();
    stack.push("a:x", "u").unwrap();
    stack.push("a:y", "u").unwrap();
    stack.push("a:z", "v").unwrap();
    stack.pop("u").unwrap();
    assert_eq!(pairs(&stack), [("a:x", "u"), ("a:z", "v")]);
    stack.pop("v").unwrap();
    assert_eq!(pairs(&stack), [("a:x", "u")]);
    assert_eq!(stack.fog_ids(), ["a:x"]);
}

#[test]
fn a_remove_takes_every_fog_of_the_user() {
    let mut stack = FogStack::new();
    stack.push("a:x", "u").unwrap();
    stack.push("a:y", "v").unwrap();
    stack.push("a:z", "u").unwrap();
    stack.remove("u").unwrap();
    assert_eq!(pairs(&stack), [("a:y", "v")]);
    assert_eq!(stack.fog_ids(), ["a:y"]);
}

#[test]
fn a_pop_or_a_remove_of_an_unknown_user_is_refused() {
    let mut stack = FogStack::new();
    stack.push("a:x", "u").unwrap();
    for error in [
        stack.pop("nope").unwrap_err(),
        stack.remove("nope").unwrap_err(),
    ] {
        assert_eq!(error, FogCommandError::InvalidUserId);
        assert_eq!(error.lang_key(), Some("commands.fog.invalidUserId"));
    }
}

#[test]
fn a_user_id_is_compared_as_written() {
    let mut stack = FogStack::new();
    stack.push("a:x", "u").unwrap();
    assert_eq!(stack.pop("U"), Err(FogCommandError::InvalidUserId));
    assert_eq!(pairs(&stack), [("a:x", "u")]);
}

#[test]
fn a_saved_stack_round_trips() {
    let saved = ["a:x", "u", "a:y", "v"];
    let stack = FogStack::from_saved(&saved).unwrap();
    assert_eq!(pairs(&stack), [("a:x", "u"), ("a:y", "v")]);
    assert_eq!(stack.to_saved(), saved);
    assert_eq!(FogStack::from_saved(&stack.to_saved()).unwrap(), stack);
}

#[test]
fn a_saved_stack_of_odd_length_is_refused() {
    let odd = FogStack::from_saved(&["a:x", "u", "a:y"]).unwrap_err();
    assert_eq!(odd, FogCommandError::OddSavedStack);
    assert_eq!(odd.lang_key(), None);
}

#[test]
fn a_saved_pair_with_an_invalid_fog_identifier_is_left_out() {
    let stack = FogStack::from_saved(&["Bad!Id", "u", "a:y", "v"]).unwrap();
    assert_eq!(pairs(&stack), [("a:y", "v")]);
}

#[test]
fn an_empty_saved_stack_is_an_empty_stack() {
    assert!(FogStack::from_saved::<&str>(&[]).unwrap().is_empty());
}

#[test]
fn iter_walks_the_entries_bottom_first() {
    let mut stack = FogStack::new();
    stack.push("a:x", "u1").unwrap();
    stack.push("b:y", "u2").unwrap();
    let walked: Vec<(&str, &str)> = stack
        .iter()
        .map(|(fog, user)| (fog.as_str(), user.as_str()))
        .collect();
    assert_eq!(walked, [("a:x", "u1"), ("b:y", "u2")]);
    assert_eq!(stack.len(), 2);
    assert_eq!((&stack).into_iter().count(), 2);
}
