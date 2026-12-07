//! Families that differ from the toy in one envelope or reading rule; they share its structs.

use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_core::load::{DocumentSource, Experiment, LoadContext};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    BetaPermission, ComponentTable, Envelope, EnvelopeCheck, Family, InputKind, MissingVersion,
    Reading, StructIndex,
};
use bedrock_addon_json::JsonSlice;

use crate::versioning::toy::{Toy120, ToyBeta, ToyComponent, v1_0_0, v1_1_0};

macro_rules! toy_variant {
    ($name:ident, $module:ident, { $($rule:tt)* }) => {
        pub struct $name;
        pub mod $module {
            use super::*;
            bedrock_addon_core::version_chain! {
                family = $name;
                /// The toy's chain for another family.
                pub enum History {
                    V1_0_0(v1_0_0::Toy),
                    V1_1_0(v1_1_0::Toy),
                    V1_2_0(Toy120),
                }
                beta = Beta(ToyBeta);
            }
        }
        impl Family for $name {
            const NAME: &'static str = "toy";
            const PAYLOAD_KEY: &'static str = "minecraft:toy";
            const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
            type Latest = Toy120;
            type Beta = ToyBeta;
            type Component = ToyComponent;
            type History = $module::History;
            fn components() -> &'static ComponentTable<Self> {
                &ComponentTable::EMPTY
            }
            $($rule)*
        }
    };
}

toy_variant!(Strict, strict, {
    const ENVELOPE: Envelope = Envelope {
        missing: MissingVersion::REJECT,
        ..Envelope::DEFAULT
    };
});
toy_variant!(Quiet, quiet, {
    const ENVELOPE: Envelope = Envelope {
        missing: MissingVersion::Floor {
            code: &codes::MISSING_FORMAT_VERSION,
            severity: None,
        },
        ..Envelope::DEFAULT
    };
});
toy_variant!(Texted, texted, {
    const ENVELOPE: Envelope = Envelope {
        // Client entity, attachable: the game's text, logged at level 2.
        missing: MissingVersion::Floor {
            code: &codes::NO_FORMAT_VERSION_FIELD,
            severity: Some(Severity::Warning),
        },
        ..Envelope::DEFAULT
    };
});
toy_variant!(TextedInfo, texted_info, {
    const ENVELOPE: Envelope = Envelope {
        // Entity: the crate's own text, and the game is silent.
        missing: MissingVersion::Floor {
            code: &codes::NO_FORMAT_VERSION_FIELD,
            severity: Some(Severity::Info),
        },
        ..Envelope::DEFAULT
    };
});
toy_variant!(StrictTexted, strict_texted, {
    const ENVELOPE: Envelope = Envelope {
        // Item, fog, the catalog: rejected with the family's own text.
        missing: MissingVersion::Reject {
            code: &codes::NO_FORMAT_VERSION_FIELD,
        },
        ..Envelope::DEFAULT
    };
});
toy_variant!(Open, open, {
    const BETA_PERMISSION: BetaPermission = BetaPermission::Always;
});
toy_variant!(Declaring, declaring, {
    // The beta block schema's shape: a member bound behind an experiment declares it.
    const BETA_EXPERIMENTS: &'static [Experiment] = &[
        Experiment::UpcomingCreatorFeatures,
        Experiment::TestExperiment,
    ];
});
toy_variant!(ToggleOnly, toggle_only, {
    const BETA_PERMISSION: BetaPermission = BetaPermission::BetaApis;
});
toy_variant!(Uncounted, uncounted, {
    const ENVELOPE: Envelope = Envelope {
        check: EnvelopeCheck::Uncounted,
        ..Envelope::DEFAULT
    };
});
toy_variant!(Mixed, mixed, {
    // The item's split: the whole file a `MinecraftDocumentInput`, a JsonCpp chain below
    // the first modern slice (N1: a `null` member reads as absent), cereal slices from it (N2: a
    // `null` member is rejected); the beta struct is N2.
    const ENVELOPE: Envelope = Envelope {
        input: InputKind::Document,
        ..Envelope::DEFAULT
    };
    fn reading(index: StructIndex, _: DocumentSource) -> Reading {
        match index {
            StructIndex::Stable(i) if i < 2 => Reading::NULL_ABSENT,
            _ => Reading::DOCUMENT.with_unknown(Severity::Warning),
        }
    }
});
toy_variant!(Sourced, sourced, {
    // The item's split: JSON gates on the toggle alone, MCB meets the game's own gate.
    const ENVELOPE: Envelope = Envelope {
        input: InputKind::Document,
        ..Envelope::DEFAULT
    };
    fn reading(_: StructIndex, _: DocumentSource) -> Reading {
        Reading::DOCUMENT.with_unknown(Severity::Warning)
    }
    fn beta_permission(_: JsonSlice<'_>, cx: &LoadContext) -> BetaPermission {
        match cx.source {
            DocumentSource::Mcb => BetaPermission::BetaApisOrBaseGame,
            _ => BetaPermission::BetaApis,
        }
    }
});
toy_variant!(Masked, masked, {
    // The legacy actor's split: unstrict below 1.2.0, strict from it (the strict mask turns unknown
    // members and components into errors).
    fn reading(index: StructIndex, _: DocumentSource) -> Reading {
        match index {
            StructIndex::Stable(i) if i < 2 => Reading::OWN,
            _ => Reading::OWN.with_unknown(Severity::Error),
        }
    }
});
toy_variant!(Document, document, {
    const ENVELOPE: Envelope = Envelope {
        input: InputKind::Document,
        ..Envelope::DEFAULT
    };
    fn reading(_: StructIndex, _: DocumentSource) -> Reading {
        Reading::DOCUMENT.with_unknown(Severity::Warning)
    }
});
toy_variant!(JsonCppToy, json_cpp_toy, {
    const ENVELOPE: Envelope = Envelope {
        input: InputKind::JsonCpp,
        ..Envelope::DEFAULT
    };
});
toy_variant!(DocumentStrict, document_strict, {
    const ENVELOPE: Envelope = Envelope {
        input: InputKind::Document,
        ..Envelope::DEFAULT
    };
});

/// A family without a beta struct.
pub struct Stable;
pub mod stable {
    use super::*;
    bedrock_addon_core::version_chain! {
        family = Stable;
        /// The toy's chain without the beta struct.
        pub enum History {
            V1_0_0(v1_0_0::Toy),
            V1_1_0(v1_1_0::Toy),
            V1_2_0(Toy120),
        }
    }
}
impl Family for Stable {
    const NAME: &'static str = "toy";
    const PAYLOAD_KEY: &'static str = "minecraft:toy";
    const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
    type Latest = Toy120;
    type Beta = std::convert::Infallible;
    type Component = ToyComponent;
    type History = stable::History;
    fn components() -> &'static ComponentTable<Self> {
        &ComponentTable::EMPTY
    }
}
