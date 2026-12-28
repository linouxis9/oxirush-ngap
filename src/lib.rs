/*
   OxiRush
   Copyright 2025 Valentin D'Emmanuele

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

   http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
*/

//! Decode, build and check NGAP messages between a 5G base station (gNB) and the core
//! network's Access and Mobility Management Function (AMF). The codec implements aligned
//! PER for the ASN.1 types in 3GPP TS 38.413 V19.4.0.
//!
//! Each protocol data unit (PDU) carries one message. Its information elements (IEs)
//! have names and a criticality. For an unknown IE the criticality tells the receiver
//! to reject the message, ignore the IE, or ignore it and notify the sender.
//!
//! ```rust
//! use oxirush_ngap::{build_ngap, extract_ngap_ies, ngap::*};
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Decode a UE CONTEXT RELEASE REQUEST
//!     let bytes = hex::decode("002a4015000003000a0002002a005500020007000f40020500")?;
//!     let pdu = NGAPPDU::decode(&bytes)?;
//!     assert_eq!(
//!         pdu.to_string(),
//!         "UEContextReleaseRequest (procedure 42, initiating message), AMF-UE-NGAP-ID 42, \
//!          RAN-UE-NGAP-ID 7",
//!     );
//!
//!     // Check the message, then read the required IEs by name.
//!     assert!(pdu.check()?.is_empty());
//!     extract_ngap_ies!(pdu, UEContextReleaseRequest,
//!         req amf_id: u64 = AMF_UE_NGAP_ID(id),
//!         req ran_id: u32 = RAN_UE_NGAP_ID(id),
//!         req cause: Cause = Cause(cause),
//!     );
//!     assert_eq!((amf_id, ran_id), (42, 7));
//!     assert_eq!(cause, Cause::radioNetwork(CauseRadioNetwork::user_inactivity));
//!
//!     // Build the same message with another cause, and encode it
//!     let pdu = build_ngap!(UEContextReleaseRequest,
//!         AMF_UE_NGAP_ID(amf_id),
//!         RAN_UE_NGAP_ID(ran_id),
//!         Cause(CauseRadioNetwork::radio_connection_with_ue_lost),
//!     )?;
//!     let octets = "002a4015000003000a0002002a005500020007000f40020540";
//!     assert_eq!(hex::encode(pdu.encode()?), octets);
//!     Ok(())
//! }
//! ```
//!
//! The [README](https://github.com/linouxis9/oxirush-ngap#readme) follows a UE through NG
//! setup, registration and initial context setup.
//!
//! # Which function to use
//!
//! | Task | API |
//! |---|---|
//! | Read some IEs | [`extract_ngap_ies!`], or [`NGAPPDU::ie`](ngap::NGAPPDU::ie) for one, and [`NGAPPDU::opt_ie`](ngap::NGAPPDU::opt_ie) if it can be absent |
//! | Decode the message and leave IE values as octets | [`NGAPPDU::decode_value`](ngap::NGAPPDU::decode_value) |
//! | Read every IE, including unknown ones | [`NGAPPDU::protocol_ies`](ngap::NGAPPDU::protocol_ies) |
//! | Build a message, or a transfer that is a list of IEs | [`build_ngap!`] |
//! | Create the identity of a node or a cell, or convert one of [`identity`] | [`helpers`] |
//! | Change or add an IE | [`NGAPPDU::put_ie`](ngap::NGAPPDU::put_ie) |
//! | Decode or encode a transfer | [`Containing`], the type of its field |
//! | Decode the octets of a handover container | [`decode`] and [`encode`] |
//! | Check the IEs and choose the cause to answer | [`NGAPPDU::check`](ngap::NGAPPDU::check) and [`answer`] |
//! | Detect octets after the message | [`NGAPPDU::decode_with_faults`](ngap::NGAPPDU::decode_with_faults) |
//! | Connect to an AMF, or listen as one (feature `sctp`) | [`connection`] |
//! | Send a PDU over an SCTP socket of your own | [`PPID`], [`PORT`] and [`NGAPPDU::stream`](ngap::NGAPPDU::stream) |
//! | Find the UE of a PDU | [`NGAPPDU::ue_ids`](ngap::NGAPPDU::ue_ids) |
//! | Read or edit a message as JSON (feature `tree`) | [`NGAPPDU::to_tree`](ngap::NGAPPDU::to_tree) and [`paths`] |
//!
//! # Errors
//!
//! Match on [`ErrorKind`]. [`Error::ie`] identifies the affected IE, when it is known.
//! [`ErrorKind::Limit`] means that the decoder reached a local limit. It does not show that
//! the sender made an error.
//!
//! ```
//! use oxirush_ngap::{ErrorKind, ngap::*};
//!
//! // Read a UE CONTEXT RELEASE REQUEST as an NG SETUP REQUEST
//! let bytes = hex::decode("002a4015000003000a0002002a005500020007000f40020500")?;
//! let pdu = NGAPPDU::decode(&bytes)?;
//! let wrong = pdu.decode_value::<NGSetupRequest>().unwrap_err();
//! assert_eq!(wrong.kind(), ErrorKind::WrongMessage);
//! assert_eq!(
//!     wrong.to_string(),
//!     "the message of this PDU is UEContextReleaseRequest, not NGSetupRequest: \
//!      kind() says which message a PDU holds",
//! );
//!
//! // The octets end too early
//! let short = NGAPPDU::decode(&bytes[..10]).unwrap_err();
//! assert_eq!(short.kind(), ErrorKind::Decode);
//! assert_eq!(
//!     short.to_string(),
//!     "these octets do not decode as NGAP-PDU: the octets end before the value does, in its field `value`",
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! A message that decodes can still lack a mandatory IE or have an invalid value.
//! [`NGAPPDU::check`](ngap::NGAPPDU::check) returns a list of [`Deviation`]s. Pass all of them to
//! [`answer`] to choose a cause. The application checks the rules of the procedure.
//!
//! # Borrowed and owned values
//!
//! A decoded PDU normally borrows your receive buffer. Fragmented open types require a copy.
//! The type of a value with octets has a lifetime, such as `NASPDU<'a>`.
//!
//! | To | Write |
//! |---|---|
//! | Read a message | `let pdu = NGAPPDU::decode(&octets)?;`, then `pdu.decode_value()?`. The message borrows from `pdu`, so keep `pdu` in a variable |
//! | Keep a value after the PDU is dropped | `value.into_owned()`. In a struct, the type is `NASPDU<'static>` |
//! | Keep a PDU after the buffer is dropped | `pdu.into_owned()`, an `NGAPPDU<'static>` |
//! | Create a value that owns its octets | `NASPDU::from(vec)`, a `NASPDU<'static>` |
//!
//! ```
//! use oxirush_ngap::{Error, build_ngap, extract_ngap_ies, ngap::*};
//!
//! // Keep the RAN ID and NAS payload after releasing the PDU.
//! struct Ue {
//!     ran_id: u32,
//!     // `'static`: the struct owns the octets
//!     nas: NASPDU<'static>,
//! }
//!
//! fn admit(pdu: &NGAPPDU<'_>) -> Result<Ue, Error> {
//!     // `nas` borrows from `pdu`
//!     extract_ngap_ies!(pdu, InitialUEMessage,
//!         req ran_id: u32 = RAN_UE_NGAP_ID(id),
//!         req nas: NASPDU = NAS_PDU(nas),
//!     );
//!     // Copy the octets
//!     Ok(Ue { ran_id, nas: nas.into_owned() })
//! }
//!
//! // This fragment contains only the two fields used by admit.
//! let pdu = build_ngap!(InitialUEMessage,
//!     RAN_UE_NGAP_ID(7),
//!     NAS_PDU(vec![0x7e, 0x00, 0x41]),
//! )?;
//! let ue = admit(&pdu)?;
//! drop(pdu);
//! assert_eq!((ue.ran_id, &ue.nas.0[..]), (7, &[0x7e, 0x00, 0x41][..]));
//! # Ok::<(), Error>(())
//! ```
//!
//! The message types implement `Send`, so you can keep a message across `.await`.
//!
//! # Names
//!
//! The bindings use the ASN.1 names from TS 38.413.
//!
//! | ASN.1 | Rust |
//! |---|---|
//! | `id-AMF-UE-NGAP-ID` (an IE) | [`ie::AMF_UE_NGAP_ID`] |
//! | `Pre-emptionCapability` (a type) | `PreEmptionCapability` |
//! | `pLMNIdentity`, `iE-Extensions`, `gNB-ID`, `nRCellIdentity` (fields) | `plmn_identity`, `ie_extensions`, `gnb_id`, `nr_cell_identity` |
//! | `radioNetwork` (an alternative) | `radioNetwork` |
//! | `user-inactivity` (a value) | `user_inactivity` |
//!
//! In the name of a field, an abbreviation is one word: `uERLFReportContainer` is
//! `ue_rlf_report_container`, and `globalgNB-ID` is `global_gnb_id`. A tree has the
//! names of the ASN.1.
//!
//! The documentation of a type shows its ASN.1. That of a message lists its IEs.
//!
//! A later version of the specification can add alternatives and values to some types.
//! These enums are `#[non_exhaustive]`, so a `match` needs a `_` arm.
//!
//! # Types
//!
//! | ASN.1 | Rust |
//! |---|---|
//! | `INTEGER` | The smallest unsigned or signed integer that fits: `RANUENGAPID(pub u32)` |
//! | `INTEGER` with an extension marker | `u64` or `i64`: `BitRate(pub u64)` |
//! | `OCTET STRING` of one size | An array: `PLMNIdentity(pub [u8; 3])` |
//! | `OCTET STRING` that contains a type | [`Containing`]: the transfer of a PDU session |
//! | Another `OCTET STRING`, and an open type | [`Octets`]: `NASPDU<'a>(pub Octets<'a>)` |
//! | `BIT STRING` of up to 64 bits | [`Bits`], a number with a length: `AMFSetID::new(1)?` |
//! | Another `BIT STRING`, or one with an extension marker | [`BitString`]: `SecurityKey`, `TransportLayerAddress`, `NRencryptionAlgorithms` |
//! | A character string | `Cow<'a, str>`: `AMFName<'a>` |
//! | `ENUMERATED`, `CHOICE` | An enum |
//! | `SEQUENCE` | A struct. `new` takes its mandatory fields: `GTPTunnel::new(address, 1)` |
//! | `SEQUENCE OF` | A struct with a `Vec` |
//!
//! The bindings support integers up to 64 bits. A wider value in an extensible type does not
//! decode. `check()` reports it as a value of a later version. Other IEs remain readable.
//!
//! [`aper`] is the crate oxirush-aper, in the version that this crate uses. Take its types
//! from there instead of adding a dependency.
//!
//! # Related crates
//!
//! [oxirush-sctp](https://docs.rs/oxirush-sctp) has the SCTP sockets of [`connection`].
//! [oxirush-nas](https://docs.rs/oxirush-nas) decodes NAS payloads.
//! Use [oxirush-s1ap](https://docs.rs/oxirush-s1ap) for LTE signalling.
// The links to the items of a feature are checked in a build with the features.
#![cfg_attr(
    not(all(feature = "tree", feature = "sctp")),
    allow(rustdoc::broken_intra_doc_links)
)]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

#[cfg(feature = "sctp")]
pub mod connection;
pub mod helpers;
pub mod macros;
#[cfg(feature = "tree")]
pub mod paths;
#[cfg(feature = "tree")]
mod tree_registry;
// The bindings are formatted where they are generated, by the rustfmt of the toolchain
// that the generator runs with: a later one breaks some of their long lines otherwise.
/// The types of TS 38.413, generated from its ASN.1 modules.
///
/// Start at [`NGAPPDU`](ngap::NGAPPDU). [`decode`] and [`encode`] also work on each type
/// alone:
///
/// ```
/// use oxirush_ngap::{decode, encode, ngap::AMFUENGAPID};
///
/// // `AMF-UE-NGAP-ID ::= INTEGER (0..1099511627775)`
/// let octets = encode(&AMFUENGAPID(42))?;
/// assert_eq!(octets, [0x00, 0x2a]);
/// assert_eq!(decode::<AMFUENGAPID>(&octets)?, AMFUENGAPID(42));
/// # Ok::<(), oxirush_ngap::Error>(())
/// ```
#[rustfmt::skip]
pub mod ngap;
#[doc(hidden)]
pub mod registry;
mod transport;

oxirush_aper::__pdu! {
    pdu NGAPPDU, protocol Ngap, name oxirush_ngap, bindings ngap,
    specification "TS 38.413", construction "9.4.1", diagnostics "9.3.1.3",
    release "002a4015000003000a0002002a005500020007000f40020500",
    display "UEContextReleaseRequest (procedure 42, initiating message), AMF-UE-NGAP-ID 42, RAN-UE-NGAP-ID 7",
    ue AMF_UE_NGAP_ID or SourceAMF_UE_NGAP_ID, RAN_UE_NGAP_ID,
    pair UE_NGAP_IDs UENGAPIDs uE_NGAP_ID_pair(amf_ue_ngap_id, ran_ue_ngap_id) aMF_UE_NGAP_ID,
    contained "It does not look into the transfers of a PDU: a PDU without deviations can have a \
        transfer that does not decode. A transfer that is a list of IEs has its own check, such as \
        [`PDUSessionResourceSetupRequestTransfer::check`]\
        (crate::ngap::PDUSessionResourceSetupRequestTransfer::check). For another transfer, and for a \
        handover container, decoding it is the check."
}

/// The aligned PER codec behind this crate, in the version that it uses.
pub use oxirush_aper as aper;
/// 3GPP identities, from the version of `oxirush-utils` that this crate uses.
///
/// [`helpers`] lists the types that convert to and from those of the bindings.
pub use oxirush_utils::identity;
/// JSON trees, from the version of `oxirush-utils` that this crate uses.
///
/// [`tree::Value`] is a JSON value that keeps the order of its members. The macro
/// [`tree!`] writes one, as `serde_json::json!` does.
///
/// To read and edit the tree of a PDU, use [`paths`]. The functions of this module take
/// plain paths, such as `/ies/0`.
#[cfg(feature = "tree")]
pub use oxirush_utils::tree;

pub use ngap::NgapPduKind;
pub use oxirush_aper::check::answer;
pub use oxirush_aper::protocol::{Ie, Message};
pub use oxirush_aper::{
    AsnType, BitString, Bits, Containing, Criticality, Decode, Direction, Encode, Error, ErrorKind,
    Fault, Faults, ObjectSet, Octets, OwnedOctets, Presence, decode, encode,
};
/// A discrepancy reported by [`NGAPPDU::check`](ngap::NGAPPDU::check).
///
/// ```
/// use oxirush_ngap::{Deviation, build_ngap, ngap::*};
///
/// // An INITIAL UE MESSAGE with only one of its IEs
/// let pdu = build_ngap!(InitialUEMessage, RAN_UE_NGAP_ID(7))?;
/// let deviations: Vec<Deviation> = pdu.check()?;
/// assert!(matches!(deviations[0], Deviation::MissingIe { id: 38, .. }));
/// assert_eq!(deviations[0].to_string(), "NAS-PDU (IE 38) is mandatory, and the message does not have it");
/// # Ok::<(), oxirush_ngap::Error>(())
/// ```
pub use registry::Deviation;
pub use registry::Ngap;
/// The IEs of NGAP, by the names that the macros use.
///
/// Each is a type to name an IE with, such as in `pdu.ie::<ie::Cause>()`. It implements
/// [`Ie`], which has the number of the IE and the type of its value.
pub use registry::ie;
pub use transport::{PORT, PPID, Sender, UeIds};

/// Compiles and runs the examples of the README.
#[cfg(all(doctest, feature = "tree", feature = "sctp"))]
#[doc = include_str!("../README.md")]
struct Readme;
