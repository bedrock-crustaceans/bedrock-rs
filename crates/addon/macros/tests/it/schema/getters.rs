//! The `Default` a struct with no required field gets, and the getters of its optional members
//! with a `fallback`.

use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::shared::{FloatRange, RangeForm};

use super::BreakDoor;

/// A text and a range with fallbacks: their getters lend the text and resolve the ends.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Sounded {
    #[schema(fallback = "attack.strong")]
    pub sound: Option<String>,
    #[schema(fallback = (2.0, 6.0))]
    pub cooldown: Option<FloatRange>,
}

#[test]
fn a_text_fallback_getter_lends_the_fallback_or_the_written_text() {
    assert_eq!(Sounded::default().sound(), "attack.strong");
    let written = Sounded {
        sound: Some("mob.cow.say".to_owned()),
        cooldown: None,
    };
    assert_eq!(written.sound(), "mob.cow.say");
}

#[test]
fn a_pair_fallback_getter_resolves_a_range() {
    assert_eq!(Sounded::default().cooldown(), (2.0, 6.0));
    let mut half = FloatRange::new(1.0, 0.0, RangeForm::MinMax);
    half.missing_max = true;
    let written = Sounded {
        sound: None,
        cooldown: Some(half),
    };
    assert_eq!(
        written.cooldown(),
        (1.0, 6.0),
        "a missing end is the fallback's"
    );
}

#[test]
fn a_struct_with_no_required_field_gets_default() {
    assert_eq!(
        BreakDoor::default(),
        BreakDoor {
            priority: None,
            control_flags: None,
            speed: None,
            slot: None,
        }
    );
}

#[test]
fn a_getter_answers_the_fallback_of_an_absent_member_and_the_value_of_a_written_one() {
    let door = BreakDoor::default();
    assert_eq!(door.priority(), 0);
    assert_eq!(door.speed(), 1.0);
    let set = BreakDoor {
        priority: Some(3),
        speed: Some(0.5),
        ..door
    };
    assert_eq!((set.priority(), set.speed()), (3, 0.5));
}
