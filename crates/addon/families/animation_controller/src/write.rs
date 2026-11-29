//! Writing the members of a controller file the derived writer cannot spell by the field names:
//! an object of one member whose key is a name the file holds.

use super::{EventString, Transition};
use bedrock_addon_json::{EncodeError, ToJson, Writer};

/// `{"<key>": value}`: an object of the one member `key`.
pub(crate) fn write_single<T: ToJson + ?Sized>(
    key: &str,
    value: &T,
    w: &mut Writer,
) -> Result<(), EncodeError> {
    w.begin_object()?;
    w.member(key, value)?;
    w.end_object()
}

/// `{"<state>": "<condition>"}`.
pub(crate) fn write_transition(transition: &Transition, w: &mut Writer) -> Result<(), EncodeError> {
    write_single(&transition.target, &transition.condition, w)
}

/// `on_entry` and `on_exit`: each event as the text the game splits.
pub(crate) fn write_events(events: &[EventString], w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_array()?;
    for event in events {
        w.str(&event.to_text())?;
    }
    w.end_array()
}
