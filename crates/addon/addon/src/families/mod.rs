//! One module per game document family, each behind the feature of its name: the behaviour
//! pack's definitions, the resource pack's, and the few families the game reads from elsewhere.
//! A family imports the core vocabulary and the shared crates, never another family; what one
//! family needs to know of another's loaded definitions it asks the stack.
//!
//! The families are registered once, in the list of `list.rs`; the modules here expand from it.

// The glue that names a family by hand rather than through the list is listed, one line each,
// in the module doc of `list.rs`.

mod list;
pub(crate) use list::with_families;

/// The re-export of each family's module.
macro_rules! reexports {
    ($($feature:literal $name:ident = $krate:ident $(:: $module:ident)* { $($body:tt)* } $(lookups { $($lookups:tt)* })?)*) => {
        $(
            #[cfg(feature = $feature)]
            #[cfg_attr(docsrs, doc(cfg(feature = $feature)))]
            #[doc(inline)]
            pub use $krate $(:: $module)* as $name;
        )*
    };
}

with_families!(reexports);
