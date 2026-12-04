//! The `lang` family (`texts/*.lang`): the grammar of a file, the findings on it, lookup
//! formatting, the keyword helpers, the translations table, the write-back, the locale overlay
//! and the file as loaded content.

mod common;
mod content;
mod format;
mod keywords;
mod overlay;
mod parse;
mod rules;
mod translations;
mod write;
