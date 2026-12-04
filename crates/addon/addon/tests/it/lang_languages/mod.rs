//! Stack tests of `texts/*.lang` and `texts/languages.json`, which need a `PackStack`: the
//! language list and translations of a stack, the pack keywords, and the findings `languages()`
//! reports.

mod common;

use crate::common::responder;

use crate::common::requests;

mod stack;

mod keywords;

mod rules;
