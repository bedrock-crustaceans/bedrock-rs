//! The derives of `bedrock_addon_derive`, expanded on toys: what each emits, and the malformed
//! input each refuses (`compile_fail`, over the cases in `tests/ui/`).
//!
//! A module that declares a toy family is public: the family is a type the derived impls name and
//! nothing builds, which the dead-code lint takes for unused inside a private module.

mod compile_fail;
pub mod components;
mod descriptor;
mod molang_fields;
mod schema;
mod to_json;
