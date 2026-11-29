//! Writing what the derived writer cannot spell by the types: the events of a `timeline` are the
//! texts the game splits.

use indexmap::IndexMap;

use super::{EventString, OneOrMany};
use bedrock_addon_json::{EncodeError, Writer};

/// `timeline`: the event, or the events, of each time key, as text.
pub(crate) fn write_timeline(
    timeline: &IndexMap<String, OneOrMany<EventString>>,
    w: &mut Writer,
) -> Result<(), EncodeError> {
    w.begin_object()?;
    for (time, events) in timeline {
        w.key(time)?;
        match events {
            OneOrMany::One(event) => w.str(&event.to_text())?,
            OneOrMany::Many(events) => {
                w.begin_array()?;
                for event in events {
                    w.str(&event.to_text())?;
                }
                w.end_array()?;
            }
        }
    }
    w.end_object()
}
