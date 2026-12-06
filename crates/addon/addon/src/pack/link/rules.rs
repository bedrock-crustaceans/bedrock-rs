//! `rules!`, the one way a link group lists its rule files and the order their entries run.
//!
//! A group writes each of its modules once, with what it needs, and then its runs, each a
//! function calling entries `module::function` in the order written:
//!
//! ```text
//! rules! {
//!     mod block_client needs ["block_client", any["block_server", "sound_bindings"]];
//!     mod told needs any[["block_server", "block_client"], ["block_client", "sound_bindings"]];
//!     mod biome_client_biome needs ["biome_server", "biome_client"];
//!     /// The rules of the client biomes.
//!     run biomes() = biome_client_biome::run, biome_client_biome::water + ["biome_client_legacy"];
//!     run checks(users: &[User<'_>]) for user in users = user_geometry::check;
//! }
//! ```
//!
//! A list in brackets needs every one of its members, `any[..]` one of them, and a member is
//! a feature name, an `any[..]` of feature names, or (as a member of `any[..]`) a list of
//! feature names. A module is compiled under its needs, and an entry under its module's needs
//! and the features after its `+`, so a rule's features are written once, on its module. An
//! entry calls `module::function(cx, out, <the run's parameters>)`; in a run with
//! `for x in xs` it calls `module::function(cx, out, x)` for every `x` of `xs`, entry by
//! entry. The runs are compiled whatever is on; with no module of an entry they call nothing.
//!
//! Rules that share a state built once per pass sit in a `with` block, after the modules and
//! before the runs:
//!
//! ```text
//! with entities = walk::Entities::new(cx) needs ["entity_server"] {
//!     mod entity_block needs ["block_server"];
//!     mod entity_entity needs [];
//!     /// The rules over the entities' references.
//!     run references = entity_block::run, entity_entity::run;
//! }
//! ```
//!
//! Its first path segment, `walk`, is a module compiled under the block's needs. Every module
//! of the block needs those too, on top of its own (`entity_block` needs `entity_server`
//! and `block_server`). The block's one run is a function of `cx` and `out` alone. Under the block's
//! needs it builds the state with the path called on `cx` and calls each entry as
//! `module::function(cx, out, &entities)`, in the order written. The block's own needs are a
//! plain list of at least one feature (no `any[..]`, not empty), and the block holds one run,
//! written without a parameter list.
//!
//! For each module the macro also defines a macro of the module's name: `name! { .. }` is
//! its argument under the module's needs, for a group that calls a rule by hand.

/// The modules and runs of a link group: see the module documentation.
macro_rules! rules {
    (
        $(mod $name:ident needs $($any:ident)? [$($needs:tt)*];)*
        $(
            with $state:ident = $home:ident $(:: $make:ident)+ ($state_cx:ident)
                needs $state_needs:tt {
                $(mod $with_name:ident needs $($with_any:ident)? $with_needs:tt;)*
                $(#[$with_attr:meta])*
                run $with_vis:vis $with_run:ident =
                    $($with_module:ident::$with_entry:ident
                        $(+ [$($with_extra:literal),+ $(,)?])?),+ $(,)?;
            }
        )*
        $(
            $(#[$attr:meta])*
            run $vis:vis $run:ident($($param:ident: $type:ty),* $(,)?)
                $(for $each:ident in $list:ident)? =
                $($module:ident::$entry:ident $(+ [$($extra:literal),+ $(,)?])?),+ $(,)?;
        )*
    ) => {
        $(rule_module! { ($) $name $($any)? [$($needs)*] })*
        $(
            rule_module! { ($) @with $state_needs $home [] }
            $(rule_module! { ($) @with $state_needs $with_name $($with_any)? $with_needs })*
            rule_state_run! {
                [$(#[$with_attr])*] $with_vis $with_run [$state_cx out]
                $state ($home $(:: $make)+)
                [$($with_module::$with_entry [$($($with_extra),+)?])+]
            }
        )*
        $(
            rule_run! {
                [$(#[$attr])*] $vis $run [cx out] [$($param: $type),*] (cx, out $(, $param)*)
                [$(for $each in $list)?] [$($module::$entry [$($($extra),+)?])+]
            }
        )*
    };
}

/// One module of [`rules!`]: `mod name;` under the module's needs and the macro `name!`.
/// The needs are turned into a `cfg` predicate a member at a time.
macro_rules! rule_module {
    (($d:tt) @with [$($state:tt)*] $name:ident any [$($alternatives:tt)*]) => {
        rule_module! { ($d) $name [$($state)*, any[$($alternatives)*]] }
    };
    (($d:tt) @with [$($state:tt)*] $name:ident [$($members:tt)*]) => {
        rule_module! { ($d) $name [$($state)*, $($members)*] }
    };
    (($d:tt) $name:ident any [$($alternatives:tt)*]) => {
        rule_module! { @any $d $name [$($alternatives)*] }
    };
    (($d:tt) $name:ident [$($members:tt)*]) => {
        rule_module! { @all $d $name [] [$($members)*] }
    };
    (@any $d:tt $name:ident [$($feature:literal),+ $(,)?]) => {
        rule_module! { @emit $d $name [any($(feature = $feature),+)] }
    };
    (@any $d:tt $name:ident [$([$($feature:literal),+ $(,)?]),+ $(,)?]) => {
        rule_module! { @emit $d $name [any($(all($(feature = $feature),+)),+)] }
    };
    (@all $d:tt $name:ident [$($cfg:tt)*] []) => {
        rule_module! { @emit $d $name [all($($cfg)*)] }
    };
    (@all $d:tt $name:ident [$($cfg:tt)*] [$feature:literal $(, $($rest:tt)*)?]) => {
        rule_module! { @all $d $name [$($cfg)* feature = $feature,] [$($($rest)*)?] }
    };
    (@all $d:tt $name:ident [$($cfg:tt)*]
        [any [$($feature:literal),+ $(,)?] $(, $($rest:tt)*)?]) => {
        rule_module! {
            @all $d $name [$($cfg)* any($(feature = $feature),+),] [$($($rest)*)?]
        }
    };
    (@all $d:tt $name:ident [$($cfg:tt)*]
        [any [$([$($feature:literal),+ $(,)?]),+ $(,)?] $(, $($rest:tt)*)?]) => {
        rule_module! {
            @all $d $name [$($cfg)* any($(all($(feature = $feature),+)),+),] [$($($rest)*)?]
        }
    };
    (@emit $d:tt $name:ident [$cfg:meta]) => {
        #[cfg($cfg)]
        mod $name;

        #[allow(unused_macros, reason = "a helper module has no entry and no call by hand")]
        macro_rules! $name {
            ($d($d body:tt)*) => {
                #[cfg($cfg)]
                {
                    $d($d body)*
                }
            };
        }
    };
}

/// One run of [`rules!`]: a function calling its entries in order, each under its module's
/// needs and its own.
macro_rules! rule_run {
    (
        [$(#[$attr:meta])*] $vis:vis $run:ident [$cx:ident $out:ident]
        [$($param:ident: $type:ty),*] $arguments:tt []
        [$($module:ident::$entry:ident [$($extra:literal),*])+]
    ) => {
        $(#[$attr])*
        $vis fn $run(
            $cx: &$crate::pack::link::LinkCx<'_>,
            $out: &mut $crate::pack::link::Findings
            $(, $param: $type)*
        ) {
            let _ = ($cx, &*$out $(, $param)*);
            $(
                $module! {
                    #[cfg(all($(feature = $extra),*))]
                    $module::$entry $arguments;
                }
            )+
        }
    };
    (
        [$(#[$attr:meta])*] $vis:vis $run:ident [$cx:ident $out:ident]
        [$($param:ident: $type:ty),*] $arguments:tt [for $each:ident in $list:ident]
        [$($module:ident::$entry:ident [$($extra:literal),*])+]
    ) => {
        $(#[$attr])*
        $vis fn $run(
            $cx: &$crate::pack::link::LinkCx<'_>,
            $out: &mut $crate::pack::link::Findings
            $(, $param: $type)*
        ) {
            let _ = ($cx, &*$out $(, $param)*);
            $(
                $module! {
                    #[cfg(all($(feature = $extra),*))]
                    for $each in $list {
                        $module::$entry($cx, $out, $each);
                    }
                }
            )+
        }
    };
}

/// The run of a `with` block of [`rules!`]: a function that builds the state once, under the
/// needs of the state's module, and calls its entries with it in order, each under its
/// module's needs and its own.
macro_rules! rule_state_run {
    (
        [$(#[$attr:meta])*] $vis:vis $run:ident [$cx:ident $out:ident]
        $state:ident ($home:ident $(:: $make:ident)+)
        [$($module:ident::$entry:ident [$($extra:literal),*])+]
    ) => {
        $(#[$attr])*
        $vis fn $run(
            $cx: &$crate::pack::link::LinkCx<'_>,
            $out: &mut $crate::pack::link::Findings,
        ) {
            let _ = ($cx, &*$out);
            $home! {
                let $state = $home $(:: $make)+($cx);
                let _ = &$state;
                $(
                    $module! {
                        #[cfg(all($(feature = $extra),*))]
                        $module::$entry($cx, $out, &$state);
                    }
                )+
            }
        }
    };
}
