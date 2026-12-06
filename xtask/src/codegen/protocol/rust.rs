//! The Rust files the generator writes: the traits, the packet enum of a version with its
//! impls, the facade's re-exports, and the `lib.rs` a new version crate starts from.

use crate::codegen::protocol::diff::{Item, crate_name};
use crate::codegen::protocol::{Definition, Version};
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use syn::LitStr;

/// The tokens as the text of a file.
fn unparse(tokens: TokenStream) -> syn::Result<String> {
    Ok(prettyplease::unparse(&syn::parse2(tokens)?))
}

/// The `type X: ...;` declarations of one `ProtoVersion*` trait.
fn assoc_type_decls(names: &BTreeSet<Ident>) -> Vec<TokenStream> {
    names
        .iter()
        .map(|p| quote!(type #p: bedrock_network_core::ProtoCodec + Clone + std::fmt::Debug + Send + Sync + 'static;))
        .collect()
}

/// The `type X = ...;` definitions of one `ProtoVersion*` impl in the crate of the version
/// `module`; items the version does not have yet are `()`.
fn assoc_type_impls(
    names: &BTreeSet<Ident>,
    current: &BTreeMap<Ident, Item>,
    module: &Ident,
) -> Vec<TokenStream> {
    names
        .iter()
        .map(|k| {
            if let Some(item) = current.get(k) {
                let path = item.path_in(module);
                quote!(type #k = #path;)
            } else {
                quote!(type #k = ();)
            }
        })
        .collect()
}

/// `src/generated.rs` of the traits crate: the four `ProtoVersion*` traits, with one associated
/// type for every item some version adds.
pub fn traits(definition: &Definition) -> syn::Result<String> {
    let proto_version_packets = assoc_type_decls(&definition.packets);
    let proto_version_types = assoc_type_decls(&definition.types);
    let proto_version_enums = assoc_type_decls(&definition.enums);

    unparse(quote! {
        pub trait ProtoVersionPackets {
            #(#proto_version_packets)*
        }

        pub trait ProtoVersionTypes {
            #(#proto_version_types)*
        }

        pub trait ProtoVersionEnums {
            #(#proto_version_enums)*
        }

        pub trait ProtoVersion: ProtoVersionPackets + ProtoVersionTypes + ProtoVersionEnums + std::fmt::Debug + Send + Sync + 'static {
            const PROTOCOL_VERSION: u32;
            const PROTOCOL_BRANCH: &str;
            const GAME_VERSION: &str;
            const RAKNET_VERSION: u8;
        }
    })
}

/// Renders the `Packets` impl of one version: one match arm per packet.
fn packets_trait_tokens(
    struct_ident: &Ident,
    previous_packets: &BTreeMap<Ident, Item>,
) -> TokenStream {
    let packet_serialize = previous_packets.keys().map(|name| {
        quote! {
            #struct_ident::#name(pk) => {
                match <<#struct_ident as ProtoVersionPackets>::#name as bedrock_network_core::ProtoCodec>::serialize(pk.as_ref(), stream) {
                    Ok(()) => {},
                    Err(err) => return Err(bedrock_network_core::error::PacketCodecError::InvalidPacket {
                        packet_name: stringify!(#name),
                        packet_id: <<#struct_ident as ProtoVersionPackets>::#name as bedrock_network_core::Packet>::ID,
                        error: err
                    }),
                }
            },
        }
    });

    let packet_deserialize = previous_packets.keys().map(|name| {
        quote! {
            <<#struct_ident as ProtoVersionPackets>::#name as bedrock_network_core::Packet>::ID => {
                match <<#struct_ident as ProtoVersionPackets>::#name as bedrock_network_core::ProtoCodec>::deserialize(stream) {
                    Ok(pk) => #struct_ident::#name(Box::new(pk)),
                    Err(err) => return Err(bedrock_network_core::error::PacketCodecError::InvalidPacket {
                        packet_name: stringify!(#name),
                        packet_id: <<#struct_ident as ProtoVersionPackets>::#name as bedrock_network_core::Packet>::ID,
                        error: err
                    }),
                }
            },
        }
    });

    let packet_id = previous_packets.keys().map(|name| {
        quote! {
            #struct_ident::#name(_) => <<#struct_ident as ProtoVersionPackets>::#name as bedrock_network_core::Packet>::ID,
        }
    });

    let packet_size_hint = previous_packets.keys().map(|name| {
        quote! { #struct_ident::#name(pk) => <<#struct_ident as ProtoVersionPackets>::#name as bedrock_network_core::ProtoCodec>::size_hint(pk.as_ref()), }
    });

    quote! {
        impl bedrock_network_core::Packets for #struct_ident {
            #[inline]
            fn serialize<W: std::io::Write>(&self, header: &bedrock_network_core::PacketHeader, stream: &mut W) -> Result<(), bedrock_network_core::error::PacketCodecError> {
                <bedrock_network_core::PacketHeader as bedrock_network_core::ProtoCodec>::serialize(header, stream)
                    .map_err(bedrock_network_core::error::PacketCodecError::InvalidHeader)?;

                match self {
                    #(#packet_serialize)*
                    #struct_ident::Unknown(pk) => {
                        stream.write_all(pk.buf.as_ref())
                        .map_err(|e| bedrock_network_core::error::PacketCodecError::InvalidPacket {
                            packet_name: "Unknown",
                            packet_id: header.packet_id,
                            error: e.into()
                        })?;
                    }
                }

                Ok(())
            }

            #[inline]
            fn deserialize<R: std::io::Read>(stream: &mut R) -> Result<(Self, bedrock_network_core::PacketHeader), bedrock_network_core::error::PacketCodecError> {
                let header = <bedrock_network_core::PacketHeader as bedrock_network_core::ProtoCodec>::deserialize(stream)
                    .map_err(bedrock_network_core::error::PacketCodecError::InvalidHeader)?;

                let packet = match header.packet_id {
                    #(#packet_deserialize)*
                    unknown => {
                        let mut buf = Vec::new();
                        stream.read_to_end(&mut buf)
                            .map_err(|e| bedrock_network_core::error::PacketCodecError::InvalidPacket {
                                packet_name: "Unknown",
                                packet_id: header.packet_id,
                                error: e.into(),
                            })?;
                        #struct_ident::Unknown(Box::new(bedrock_network_core::UnknownPacket {
                            id: unknown,
                            buf: buf.into_boxed_slice()
                        }))
                    },
                };
                Ok((packet, header))
            }

            #[inline]
            fn size_hint(&self, header: &bedrock_network_core::PacketHeader) -> usize {
                <bedrock_network_core::PacketHeader as bedrock_network_core::ProtoCodec>::size_hint(header) + match self {
                    #(#packet_size_hint)*
                    #struct_ident::Unknown(pk) => pk.buf.len(),
                }
            }

            #[inline]
            fn id(&self) -> u16 {
                match self {
                    #(#packet_id)*
                    #struct_ident::Unknown(pk) => pk.id,
                }
            }
        }
    }
}

/// Renders the `packet-dyn` conversions of one version.
fn dyn_impl_tokens(struct_ident: &Ident, previous_packets: &BTreeMap<Ident, Item>) -> TokenStream {
    let packet_dyn_as_ref = previous_packets.keys().map(|name| {
        quote! { #struct_ident::#name(pk) => pk.as_ref(), }
    });

    let packet_dyn_into = previous_packets.keys().map(|name| {
        quote! { #struct_ident::#name(pk) => pk, }
    });

    quote! {
        #[cfg(feature = "packet-dyn")]
        impl AsRef<dyn bedrock_network_core::PacketDyn> for #struct_ident {
            fn as_ref(&self) -> &dyn bedrock_network_core::PacketDyn {
                match self {
                    #(#packet_dyn_as_ref)*
                    #struct_ident::Unknown(pk) => pk.as_ref(),
                }
            }
        }

        #[cfg(feature = "packet-dyn")]
        impl From<#struct_ident> for Box<dyn bedrock_network_core::PacketDyn> {
            fn from(val: #struct_ident) -> Box<dyn bedrock_network_core::PacketDyn> {
                match val {
                    #(#packet_dyn_into)*
                    #struct_ident::Unknown(pk) => pk,
                }
            }
        }
    }
}

/// `src/generated.rs` of one version crate: the packet enum and its trait impls. The crate's
/// `lib.rs` puts the module behind the `version` feature.
pub fn version(definition: &Definition, version: &Version) -> syn::Result<String> {
    let Version {
        module,
        enum_ident: struct_ident,
        number,
        branch,
        game_version,
        raknet_version,
        packets,
        types,
        enums,
        ..
    } = version;

    let packet_variants = packets
        .keys()
        .map(|k| {
            quote! { #k(Box<<Self as ProtoVersionPackets>::#k>), }
        })
        .collect::<Vec<_>>();

    let packets_trait = packets_trait_tokens(struct_ident, packets);
    let dyn_impls = dyn_impl_tokens(struct_ident, packets);

    let proto_version_packets_impl = assoc_type_impls(&definition.packets, packets, module);
    let proto_version_types_impl = assoc_type_impls(&definition.types, types, module);
    let proto_version_enums_impl = assoc_type_impls(&definition.enums, enums, module);

    // The generated modules hold one giant match arm per packet, so `too_many_lines`
    // cannot apply to them.
    unparse(quote! {
        #![allow(unused, clippy::too_many_lines)]

        use bedrock_network_version_traits::ProtoVersion;
        use bedrock_network_version_traits::ProtoVersionPackets;
        use bedrock_network_version_traits::ProtoVersionTypes;
        use bedrock_network_version_traits::ProtoVersionEnums;

        #[derive(Clone, std::fmt::Debug)]
        pub enum #struct_ident {
            #(#packet_variants)*
            Unknown(Box<bedrock_network_core::UnknownPacket>),
        }

        #packets_trait

        impl ProtoVersionPackets for #struct_ident {
            #(#proto_version_packets_impl)*
        }

        impl ProtoVersionTypes for #struct_ident {
            #(#proto_version_types_impl)*
        }

        impl ProtoVersionEnums for #struct_ident {
            #(#proto_version_enums_impl)*
        }

        impl ProtoVersion for #struct_ident {
            const PROTOCOL_VERSION: u32 = #number;
            const PROTOCOL_BRANCH: &str = #branch;
            const GAME_VERSION: &str = #game_version;
            const RAKNET_VERSION: u8 = #raknet_version;
        }

        #dyn_impls
    })
}

/// `src/generated.rs` of the facade: the traits, every version crate under its module ident,
/// and the packet enum of each behind the feature of its version.
pub fn facade(definition: &Definition) -> syn::Result<String> {
    let versions = definition.versions.iter().map(|version| {
        let Version {
            module, enum_ident, ..
        } = version;
        let name = format_ident!("{}", crate_name(module));
        let feature = LitStr::new(&module.to_string(), module.span());
        // Inlined: rustdoc then documents the crate as a module of the facade, not as one
        // line of re-export.
        quote! {
            #[doc(inline)]
            pub use #name as #module;
            #[cfg(feature = #feature)]
            pub use #name::#enum_ident;
        }
    });

    unparse(quote! {
        pub use bedrock_network_version_traits::*;

        #(#versions)*
    })
}

/// The `src/lib.rs` a version crate without one starts from: the branch as its doc line, the
/// modules the definition puts its items in, and the generated module behind `version`.
pub fn lib_scaffold(version: &Version) -> String {
    let mut out = format!(
        "//! `{}`\n\n#![cfg_attr(docsrs, feature(doc_cfg))]\n\n",
        version.branch.value()
    );
    for module in &version.modules {
        let _ = writeln!(out, "pub mod {module};");
    }
    if !version.modules.is_empty() {
        out.push('\n');
    }
    out.push_str(
        "#[cfg(feature = \"version\")]\nmod generated;\n#[cfg(feature = \"version\")]\npub use generated::*;\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::protocol::testing::{
        HOTFIX, THREE_VERSIONS, assert_has, definition, version_of,
    };

    /// A version that removes a packet of the version before it.
    const REMOVAL: &str = r#"versions![
    (1, "r/1", "1.0.0"): {
        raknet_version: 10,
        packets: [
            + LoginPacket: LoginPacket,
            + TextPacket: TextPacket,
        ] in v1::packets,
    },
    (2, "r/2", "2.0.0"): {
        packets: [
            - LoginPacket,
        ] in v2::packets,
    },
];"#;

    /// The `src/generated.rs` of the version `module` of `text`.
    fn generated(text: &str, module: &str) -> String {
        let definition = definition(text);
        version(&definition, version_of(&definition, module)).unwrap()
    }

    /// What a rendered file says, however it is laid out: `text` without its whitespace and
    /// without the trailing comma of a wrapped argument list.
    fn squeezed(text: &str) -> String {
        let unspaced: String = text.split_whitespace().collect();
        unspaced.replace(",)", ")")
    }

    #[test]
    fn an_item_a_version_does_not_have_yet_is_the_unit_type() {
        assert_has(&generated(THREE_VERSIONS, "v1"), "type Vec3 = ();");
    }

    #[test]
    fn the_packet_enum_implements_the_traits_of_the_traits_crate() {
        let v2 = generated(THREE_VERSIONS, "v2");
        assert_has(&v2, "use bedrock_network_version_traits::ProtoVersion;");
        assert_has(&v2, "pub enum V2 {");
        assert_has(&v2, "impl bedrock_network_core::Packets for V2 {");
        assert_has(&v2, "impl ProtoVersionPackets for V2 {");
    }

    #[test]
    fn the_impl_of_a_version_states_its_number_branch_and_raknet_version() {
        let v2 = generated(THREE_VERSIONS, "v2");
        assert_has(&v2, "const PROTOCOL_VERSION: u32 = 2u32;");
        assert_has(&v2, "const PROTOCOL_BRANCH: &str = \"r/2\";");
        // A version without a `raknet_version` of its own keeps that of the version before it.
        assert_has(&v2, "const RAKNET_VERSION: u8 = 10u8;");
    }

    #[test]
    fn the_packet_enum_is_not_behind_a_feature_of_its_version() {
        let v2 = generated(THREE_VERSIONS, "v2");
        assert!(
            !v2.contains("cfg(feature = \"v2\")"),
            "the feature gate is the crate's `version` feature, in its lib.rs"
        );
    }

    #[test]
    fn a_version_named_with_as_has_that_packet_enum_and_the_number_of_its_protocol() {
        let hotfix = generated(HOTFIX, "v5hotfix");
        assert_has(&hotfix, "pub enum V5Hotfix {");
        assert_has(&hotfix, "const PROTOCOL_VERSION: u32 = 5u32;");
    }

    #[test]
    fn the_traits_name_every_item_some_version_adds() {
        let traits = traits(&definition(THREE_VERSIONS)).unwrap();
        let packets = traits.find("pub trait ProtoVersionPackets {").unwrap();
        let types = traits.find("pub trait ProtoVersionTypes {").unwrap();
        let enums = traits.find("pub trait ProtoVersionEnums {").unwrap();
        assert_has(&traits[packets..types], "type LoginPacket:");
        assert_has(&traits[packets..types], "type TextPacket:");
        assert_has(&traits[types..enums], "type Vec3:");
        assert_has(&traits[enums..], "type Difficulty:");
        assert_has(&traits, "pub trait ProtoVersion:");
    }

    #[test]
    fn a_removed_item_is_the_unit_type_and_no_variant_from_then_on() {
        // It is a variant before it is removed.
        let v1 = generated(REMOVAL, "v1");
        assert_has(&v1, "LoginPacket(Box<");
        assert_has(&v1, "V1::LoginPacket(pk) =>");

        let v2 = generated(REMOVAL, "v2");
        assert_has(&v2, "type LoginPacket = ();");
        assert!(
            !v2.contains("LoginPacket("),
            "a variant or an arm is left:\n{v2}"
        );
    }

    #[test]
    fn what_a_version_does_not_remove_is_carried_forward_as_before() {
        let v2 = generated(REMOVAL, "v2");
        assert_has(
            &v2,
            "type TextPacket = bedrock_network_version_v1::packets::TextPacket;",
        );
        assert_has(&v2, "TextPacket(Box<");
    }

    #[test]
    fn the_size_hint_of_a_packet_counts_its_header() {
        assert_has(
            &squeezed(&generated(THREE_VERSIONS, "v1")),
            &squeezed(
                "fn size_hint(&self, header: &bedrock_network_core::PacketHeader) -> usize {
                    <bedrock_network_core::PacketHeader as bedrock_network_core::ProtoCodec>::size_hint(header)
                        + match self {",
            ),
        );
    }

    #[test]
    fn the_dyn_conversions_are_behind_packet_dyn() {
        let text = generated(THREE_VERSIONS, "v1");
        let v1 = squeezed(&text);
        for conversion in [
            "impl AsRef<dyn bedrock_network_core::PacketDyn> for V1 {",
            "impl From<V1> for Box<dyn bedrock_network_core::PacketDyn> {",
        ] {
            let gated = format!("#[cfg(feature = \"packet-dyn\")] {conversion}");
            assert_has(&v1, &squeezed(&gated));
        }
        // Nothing else of the file is behind a feature: the packet enum and its codec always are.
        assert_eq!(text.matches("#[cfg(").count(), 2);
    }

    #[test]
    fn the_facade_re_exports_the_traits_crate() {
        let facade = facade(&definition(THREE_VERSIONS)).unwrap();
        assert_has(&facade, "pub use bedrock_network_version_traits::*;");
    }

    #[test]
    fn the_facade_exports_each_packet_enum_behind_the_feature_of_its_version() {
        let facade = facade(&definition(THREE_VERSIONS)).unwrap();
        // Inlined, so that rustdoc gives the version a module page and not a one-line re-export.
        assert_has(
            &facade,
            "#[doc(inline)]\npub use bedrock_network_version_v2 as v2;",
        );
        assert_has(
            &facade,
            "#[cfg(feature = \"v2\")]\npub use bedrock_network_version_v2::V2;",
        );
    }

    #[test]
    fn a_lib_rs_to_start_from_declares_the_modules_the_definition_puts_items_in() {
        let definition = definition(THREE_VERSIONS);
        // The modules are those the definition puts the crate's items in.
        let v2 = "//! `r/2`\n\n#![cfg_attr(docsrs, feature(doc_cfg))]\n\npub mod packets;\npub mod types;\n\n#[cfg(feature = \"version\")]\nmod generated;\n#[cfg(feature = \"version\")]\npub use generated::*;\n";
        let v3 = "//! `r/3`\n\n#![cfg_attr(docsrs, feature(doc_cfg))]\n\npub mod enums;\npub mod packets;\n\n#[cfg(feature = \"version\")]\nmod generated;\n#[cfg(feature = \"version\")]\npub use generated::*;\n";
        assert_eq!(lib_scaffold(version_of(&definition, "v2")), v2);
        assert_eq!(lib_scaffold(version_of(&definition, "v3")), v3);
    }

    #[test]
    fn a_version_that_owns_no_item_starts_from_a_lib_rs_without_modules() {
        // The last version of `HOTFIX` only goes back to an item of the first.
        let definition = definition(HOTFIX);
        assert_eq!(
            lib_scaffold(version_of(&definition, "v6")),
            "//! `r/6`\n\n#![cfg_attr(docsrs, feature(doc_cfg))]\n\n#[cfg(feature = \"version\")]\nmod generated;\n#[cfg(feature = \"version\")]\npub use generated::*;\n"
        );
    }
}
