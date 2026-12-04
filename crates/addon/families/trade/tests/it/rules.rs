//! The validation findings of a trade table: the legacy parser's messages and what each one
//! drops, the cereal constraints from 1.21.30 on, `weight` and `num_to_select`, quantities,
//! and the file and pack every finding carries.

mod legacy;

mod located;

mod quantity;

mod selection;

mod stamped;

mod tiers;
