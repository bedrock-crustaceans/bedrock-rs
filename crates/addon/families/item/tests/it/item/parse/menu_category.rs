//! The menu category of an item as read: the category it holds and the record of what the
//! author wrote.

use super::super::common::*;

/// `ItemDescription::menu_category` holds `none` for an absent and for a written `none`; the
/// presence record and `category_is_written` tell them apart.
#[test]
fn the_presence_record_tells_a_written_none_from_an_absent_category() {
    for (members, presence, category, written) in PRESENCE_ROWS {
        for version in ["1.21.110", "1.26.30"] {
            let json = described(version, members);
            let description = description_of(&json);
            assert_eq!(description.menu_category_presence, presence, "{json}");
            assert_eq!(description.menu_category.category, Some(category), "{json}");
            assert_eq!(description.category_is_written(), written, "{json}");
        }
    }
}
