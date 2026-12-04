//! Reading the `set_banner_details` function: types, colours and patterns.

use crate::common::{Banner, banners, findings, load, texts, with_functions};
use bedrock_addon_family_loot::{BannerPattern, BannerType, ItemColor};
use bedrock_addon_json::UnknownMembers;

/// The `type` each of the `set_banner_details` functions of `functions` reads as.
fn banner_types(functions: &str) -> Vec<Option<BannerType>> {
    banners(&load(&with_functions(functions)))
        .into_iter()
        .map(|b| b.0)
        .collect()
}

#[test]
fn a_banner_type_is_a_name_or_0_or_1() {
    let types = banner_types(
        r#"{"function": "set_banner_details", "type": "default"},
           {"function": "set_banner_details", "type": "illager_captain"},
           {"function": "set_banner_details", "type": 0},
           {"function": "set_banner_details", "type": 1}"#,
    );
    assert_eq!(
        types,
        [
            Some(BannerType::Default),
            Some(BannerType::IllagerCaptain),
            Some(BannerType::Default),
            Some(BannerType::IllagerCaptain),
        ]
    );
}

#[test]
fn a_banner_type_that_is_no_type_reads_as_absent() {
    let types = banner_types(
        r#"{"function": "set_banner_details", "type": 2},
           {"function": "set_banner_details", "type": -1},
           {"function": "set_banner_details", "type": 1.0},
           {"function": "set_banner_details", "type": "captain"},
           {"function": "set_banner_details", "type": {"a": [true]}}"#,
    );
    assert_eq!(types, [None; 5]);
}

#[test]
fn a_colour_is_one_of_16_names_or_0_to_15() {
    let names = [
        "black",
        "red",
        "green",
        "brown",
        "blue",
        "purple",
        "cyan",
        "silver",
        "gray",
        "pink",
        "lime",
        "yellow",
        "light_blue",
        "magenta",
        "orange",
        "white",
    ];
    for (index, name) in names.iter().enumerate() {
        let table = load(&with_functions(&format!(
            r#"{{"function": "set_banner_details", "base_color": "{name}"}},
               {{"function": "set_banner_details", "base_color": {index}}}"#
        )));
        assert!(findings(&table).is_empty(), "{name}");
        let read = banners(&table);
        assert_eq!(read[0].1, read[1].1, "{name}");
        let color = read[0].1.unwrap();
        assert_eq!(color, ItemColor::ALL[index]);
        assert_eq!((color.name(), usize::from(color.index())), (*name, index));
        assert_eq!(ItemColor::from_name(name), Some(color));
    }
}

#[test]
fn a_colour_name_that_is_no_colour_is_none() {
    assert_eq!(ItemColor::from_name("plaid"), None);
}

#[test]
fn the_default_colour_is_white() {
    assert_eq!(ItemColor::default(), ItemColor::White);
}

/// How many patterns the one banner with `count` patterns keeps, and the texts it is told with.
fn kept_patterns(count: usize) -> (Option<usize>, Vec<String>) {
    let list: Vec<String> = (0..count)
        .map(|i| format!(r#"{{"pattern": "p{i}"}}"#))
        .collect();
    let table = load(&with_functions(&format!(
        r#"{{"function": "set_banner_details", "patterns": [{}]}}"#,
        list.join(", ")
    )));
    (
        banners(&table)[0].2.as_ref().map(Vec::len),
        texts(&findings(&table)),
    )
}

#[test]
fn up_to_six_patterns_fit_on_a_banner() {
    assert_eq!(kept_patterns(0), (Some(0), vec![]));
    assert_eq!(kept_patterns(6), (Some(6), vec![]));
}

#[test]
fn patterns_past_the_sixth_are_dropped_with_the_game_s_text() {
    assert_eq!(
        kept_patterns(7),
        (
            Some(6),
            vec!["Banner exceeds maximum number of 6 patterns! Patterns given: 7".to_owned()]
        )
    );
    assert_eq!(
        kept_patterns(9),
        (
            Some(6),
            vec!["Banner exceeds maximum number of 6 patterns! Patterns given: 9".to_owned()]
        )
    );
}

/// The banners of the four functions of the pattern and type cases.
fn typed_banners() -> Vec<Banner> {
    banners(&load(&with_functions(
        r#"{"function": "set_banner_details", "type": 0, "patterns": {"pattern": "bo", "color": 3}},
           {"function": "set_banner_details", "type": 1, "patterns": []},
           {"function": "set_banner_details", "type": "nope", "patterns": [{"pattern": "bo"}]},
           {"function": "set_banner_details", "type": 1}"#,
    )))
}

#[test]
fn a_single_pattern_object_is_one_pattern() {
    // The type given as 0 is the default, which takes patterns.
    assert_eq!(
        typed_banners()[0].2,
        Some(vec![BannerPattern {
            pattern: "bo".to_owned(),
            color: Some(ItemColor::Brown),
            extra: UnknownMembers::default()
        }])
    );
}

#[test]
fn a_captain_banner_takes_no_patterns_not_even_none() {
    let read = typed_banners();
    assert_eq!(read[1].2, None);
    assert_eq!(read[3], (Some(BannerType::IllagerCaptain), None, None));
}

#[test]
fn a_banner_of_an_unknown_type_is_the_default_type_and_takes_patterns() {
    assert_eq!(typed_banners()[2].2.as_ref().map(Vec::len), Some(1));
}

#[test]
fn a_pattern_with_a_name_is_kept_with_its_extra_members() {
    let table = load(&with_functions(
        r#"{"function": "set_banner_details", "patterns": [
            {"pattern": ""}, {}, 5, {"pattern": null}, {"pattern": 5}, {"pattern": "bo", "tint": 1}]}"#,
    ));
    let read = banners(&table);
    let patterns = read[0].2.as_ref().unwrap();
    assert_eq!(patterns.len(), 1);
    assert_eq!(patterns[0].pattern, "bo");
    assert!(patterns[0].extra.get("tint").is_some());
}
