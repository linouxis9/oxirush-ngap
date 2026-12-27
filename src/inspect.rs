//! Read and edit PDUs as JSON trees.
//!
//! [`to_tree`] converts a PDU to a tree: the name of its message, and its IEs in order.
//! [`from_tree`] converts a tree to a PDU.
//!
//! ```json
//! {"message": "UEContextReleaseRequest",
//!  "ies": [{"AMF-UE-NGAP-ID": 42}, {"RAN-UE-NGAP-ID": 7}, {"Cause": {"radioNetwork": "user-inactivity"}}]}
//! ```
//!
//! Each value of a tree has a path. The functions of this module take one:
//!
//! | To | Use |
//! |---|---|
//! | Read values | [`select`], [`paths`] |
//! | Edit a tree | [`set`], [`insert`], [`remove`] |
//! | Check a path before you have a message | [`check_path`] |
//! | Find the type at a path, or the names of its values | [`at`], [`enumerated_at`] |
//! | Decode the octets of a handover container in a tree | [`open`] |
//! | Convert one value instead of a PDU | [`value_tree`], [`value_from_tree`], [`tree_at`] |
//!
//! A tree is a [`Value`], and the macro [`tree!`](crate::tree!) writes one. It
//! implements `Serialize` and `Deserialize` of serde.
//!
//! Keep trees out of logs. They can contain keys, raw NAS payloads and private UE data.
//!
//! # Examples
//!
//! ## Edit a message
//!
//! This edit deliberately removes a mandatory IE and adds an unexpected one.
//!
//! ```
//! use oxirush_ngap::{build_ngap, inspect, ngap::*};
//! use oxirush_ngap::tree;
//!
//! let pdu = build_ngap!(UEContextReleaseRequest,
//!     AMF_UE_NGAP_ID(1),
//!     RAN_UE_NGAP_ID(7),
//!     Cause(CauseRadioNetwork::user_inactivity),
//! )?;
//! let mut tree = pdu.to_tree();
//! let id = tree::Path::new("/ngap/RAN-UE-NGAP-ID").unwrap();
//! assert_eq!(inspect::select(&tree, &id)?, [&tree!(7)]);
//! inspect::set(&mut tree, &id, tree!(9))?;
//! assert_eq!(inspect::select(&tree, &id)?, [&tree!(9)]);
//!
//! inspect::set(&mut tree, "/ngap/Cause", tree!({"nas": "normal-release"}))?;
//! inspect::remove(&mut tree, "/ngap/AMF-UE-NGAP-ID")?;
//! let name = tree!({"RANNodeName": "gnb-1", "criticality": "ignore"});
//! inspect::insert(&mut tree, "/ngap/-", name)?;
//! let edited = NGAPPDU::from_tree(&tree)?.to_tree();
//! assert_eq!(
//!     edited["ies"],
//!     tree!([
//!         {"RAN-UE-NGAP-ID": 9},
//!         {"Cause": {"nas": "normal-release"}},
//!         {"RANNodeName": "gnb-1", "criticality": "ignore"},
//!     ])
//! );
//! # Ok::<(), oxirush_ngap::Error>(())
//! ```
//!
//! The other values of the PDU keep their octets.
//!
//! ## Add an IE at a position
//!
//! ```
//! # use std::fmt::Write as _;
//! # let mut printed = String::new();
//! # macro_rules! println { ($($argument:tt)*) => { writeln!(printed, $($argument)*).unwrap() } }
//! use oxirush_ngap::{inspect, ngap::NGAPPDU};
//! use oxirush_ngap::tree;
//!
//! let bytes = hex::decode("002a4015000003000a0002002a005500020007000f40020500").unwrap();
//! let mut tree = NGAPPDU::decode(&bytes).unwrap().to_tree();
//!
//! // Add an IE at the end
//! let name = tree!({"RANNodeName": "gnb-1", "criticality": "ignore"});
//! inspect::insert(&mut tree, "/ngap/-", name).unwrap();
//!
//! // Add an unknown IE before another IE, by its number and its octets
//! let unknown = tree!({"60000": {"octets": "c0ffee"}, "criticality": "ignore"});
//! inspect::insert(&mut tree, "/ngap/Cause", unknown).unwrap();
//!
//! // Remove an IE
//! inspect::remove(&mut tree, "/ngap/AMF-UE-NGAP-ID").unwrap();
//!
//! let edited = NGAPPDU::from_tree(&tree).unwrap();
//! println!("{}", edited.to_tree()["ies"]);
//! # assert_eq!(printed, r##"[{"RAN-UE-NGAP-ID":7},{"60000":{"octets":"c0ffee"},"criticality":"ignore"},{"Cause":{"radioNetwork":"user-inactivity"}},{"RANNodeName":"gnb-1","criticality":"ignore"}]
//! # "##);
//! ```
//!
//! ```text
//! [{"RAN-UE-NGAP-ID":7},{"60000":{"octets":"c0ffee"},"criticality":"ignore"},{"Cause":{"radioNetwork":"user-inactivity"}},{"RANNodeName":"gnb-1","criticality":"ignore"}]
//! ```
//!
//! ## Read a repeated IE
//!
//! ```
//! # use std::fmt::Write as _;
//! # let mut printed = String::new();
//! # macro_rules! println { ($($argument:tt)*) => { writeln!(printed, $($argument)*).unwrap() } }
//! use oxirush_ngap::{inspect, ngap::NGAPPDU};
//! use oxirush_ngap::tree;
//!
//! // A message that has one IE twice
//! let mut tree = tree!({"message": "UEContextReleaseRequest", "ies": [
//!     {"AMF-UE-NGAP-ID": 1},
//!     {"RAN-UE-NGAP-ID": 7},
//!     {"AMF-UE-NGAP-ID": 2},
//! ]});
//!
//! // The name selects both, in order
//! let both = inspect::select(&tree, "/ngap/AMF-UE-NGAP-ID").unwrap();
//! assert_eq!(both, [&tree!(1), &tree!(2)]);
//!
//! // A position selects one. Its name can follow
//! inspect::set(&mut tree, "/ngap/2/AMF-UE-NGAP-ID", tree!(3)).unwrap();
//!
//! // The name of another IE is an error
//! println!("{}", inspect::select(&tree, "/ngap/2/RAN-UE-NGAP-ID").unwrap_err());
//!
//! // `paths` uses positions for the repeated IE
//! for (path, value) in inspect::paths(&tree) {
//!     println!("{path} = {value}");
//! }
//! # assert_eq!(printed, r##"this IE is AMF-UE-NGAP-ID, not RAN-UE-NGAP-ID: this value has no members, found "RAN-UE-NGAP-ID" at /ngap/2/RAN-UE-NGAP-ID
//! # /ngap/0 = 1
//! # /ngap/RAN-UE-NGAP-ID = 7
//! # /ngap/2 = 3
//! # "##);
//! ```
//!
//! ```text
//! this IE is AMF-UE-NGAP-ID, not RAN-UE-NGAP-ID: this value has no members, found "RAN-UE-NGAP-ID" at /ngap/2/RAN-UE-NGAP-ID
//! /ngap/0 = 1
//! /ngap/RAN-UE-NGAP-ID = 7
//! /ngap/2 = 3
//! ```
//!
//! ## Edit a list
//!
//! ```
//! # use std::fmt::Write as _;
//! # let mut printed = String::new();
//! # macro_rules! println { ($($argument:tt)*) => { writeln!(printed, $($argument)*).unwrap() } }
//! use oxirush_ngap::{inspect, ngap::NGAPPDU};
//! use oxirush_ngap::{tree, tree::Value};
//!
//! // An IE that is a list of two items
//! let mut tree = tree!({"message": "InitialContextSetupRequest", "ies": [
//!     {"AllowedNSSAI": [{"s-NSSAI": {"sST": 1}}, {"s-NSSAI": {"sST": 2, "sD": "000001"}}]},
//! ]});
//!
//! // Read one item, then every item
//! let select = |tree, path| -> Vec<Value> {
//!     let selected = inspect::select(tree, path).unwrap();
//!     selected.into_iter().cloned().collect()
//! };
//! assert_eq!(select(&tree, "/ngap/AllowedNSSAI/1/s-NSSAI/sD"), [tree!("000001")]);
//! assert_eq!(select(&tree, "/ngap/AllowedNSSAI/*/s-NSSAI/sST"), [tree!(1), tree!(2)]);
//!
//! // The first item does not have the optional member
//! assert!(select(&tree, "/ngap/AllowedNSSAI/0/s-NSSAI/sD").is_empty());
//!
//! // Add an item at the end, and remove the first one
//! inspect::insert(&mut tree, "/ngap/AllowedNSSAI/-", tree!({"s-NSSAI": {"sST": 3}})).unwrap();
//! inspect::remove(&mut tree, "/ngap/AllowedNSSAI/0").unwrap();
//!
//! // `null` removes an optional member
//! inspect::set(&mut tree, "/ngap/AllowedNSSAI/0/s-NSSAI/sD", Value::Null).unwrap();
//!
//! let edited = NGAPPDU::from_tree(&tree).unwrap();
//! println!("{}", edited.to_tree());
//! # assert_eq!(printed, r##"{"message":"InitialContextSetupRequest","ies":[{"AllowedNSSAI":[{"s-NSSAI":{"sST":2}},{"s-NSSAI":{"sST":3}}]}]}
//! # "##);
//! ```
//!
//! ```text
//! {"message":"InitialContextSetupRequest","ies":[{"AllowedNSSAI":[{"s-NSSAI":{"sST":2}},{"s-NSSAI":{"sST":3}}]}]}
//! ```
//!
//! ## Edit a transfer
//!
//! A tree shows the decoded value of a transfer. Its IEs have names, as those of a
//! message do.
//!
//! ```
//! # use std::fmt::Write as _;
//! # let mut printed = String::new();
//! # macro_rules! println { ($($argument:tt)*) => { writeln!(printed, $($argument)*).unwrap() } }
//! use oxirush_ngap::{inspect, ngap::NGAPPDU};
//! use oxirush_ngap::tree;
//!
//! // A message with a transfer
//! let mut tree = tree!({"message": "PDUSessionResourceSetupRequest", "ies": [
//!     {"AMF-UE-NGAP-ID": 42},
//!     {"RAN-UE-NGAP-ID": 7},
//!     {"PDUSessionResourceSetupListSUReq": [{
//!         "pDUSessionID": 5,
//!         "s-NSSAI": {"sST": 1},
//!         "pDUSessionResourceSetupRequestTransfer": {"protocolIEs": [
//!             {"PDUSessionType": "ipv4"},
//!         ]},
//!     }]},
//! ]});
//!
//! // The name of an IE follows the name of the transfer
//! let transfer = "/ngap/PDUSessionResourceSetupListSUReq/0/pDUSessionResourceSetupRequestTransfer";
//! let kind = format!("{transfer}/PDUSessionType");
//! assert_eq!(inspect::select(&tree, &kind).unwrap(), [&tree!("ipv4")]);
//!
//! // The full path of the tree also works
//! let joined = format!("{transfer}/protocolIEs/0/PDUSessionType");
//! assert_eq!(inspect::select(&tree, &joined), inspect::select(&tree, &kind));
//!
//! // Edit the IE
//! inspect::set(&mut tree, &kind, tree!("ipv6")).unwrap();
//! let edited = NGAPPDU::from_tree(&tree).unwrap();
//! println!("{}", edited.to_tree()["ies"][2]);
//! # assert_eq!(printed, r##"{"PDUSessionResourceSetupListSUReq":[{"pDUSessionID":5,"s-NSSAI":{"sST":1},"pDUSessionResourceSetupRequestTransfer":{"protocolIEs":[{"PDUSessionType":"ipv6"}]}}]}
//! # "##);
//! ```
//!
//! ```text
//! {"PDUSessionResourceSetupListSUReq":[{"pDUSessionID":5,"s-NSSAI":{"sST":1},"pDUSessionResourceSetupRequestTransfer":{"protocolIEs":[{"PDUSessionType":"ipv6"}]}}]}
//! ```
//!
//! ## Find the type at a path
//!
//! [`at`] returns the name of the type, and what its tree takes. For a transfer or an
//! extension container, it also returns the IEs that it can have.
//!
//! ```
//! use oxirush_ngap::tree::Takes;
//! use oxirush_ngap::{Criticality, Presence, inspect, ngap::*, tree};
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // The transfer of an item of a PDU SESSION RESOURCE SETUP REQUEST, and its IEs
//!     let item = "/ngap/PDUSessionResourceSetupListSUReq/0";
//!     let transfer = format!("{item}/pDUSessionResourceSetupRequestTransfer");
//!     let at = inspect::at(&transfer)?;
//!     assert_eq!(at.name, "PDUSessionResourceSetupRequestTransfer");
//!     let ies = at.ies.ok_or("a transfer has IEs")?;
//!     assert!(ies.contains(&(139, Criticality::Reject, Presence::Mandatory)));
//!
//!     // One IE of the transfer, and a member of its value
//!     let path = format!("{transfer}/PDUSessionAggregateMaximumBitRate");
//!     let rate = inspect::at(&path)?;
//!     assert_eq!((rate.name, rate.ie), ("PDUSessionAggregateMaximumBitRate", Some(130)));
//!     let downlink = inspect::at(&format!("{path}/pDUSessionAggregateMaximumBitRateDL"))?;
//!     let bound = Takes::Number(4_000_000_000_000);
//!     assert_eq!((downlink.name, downlink.takes), ("BitRate", bound));
//!
//!     // Convert a tree to a value, and its octets to a tree
//!     let tree = tree!({
//!         "pDUSessionAggregateMaximumBitRateDL": 1000,
//!         "pDUSessionAggregateMaximumBitRateUL": 2000,
//!     });
//!     let value: PDUSessionAggregateMaximumBitRate = inspect::value_from_tree(&tree)?;
//!     let octets = oxirush_ngap::encode(&value)?;
//!     assert_eq!(hex::encode(&octets), "0403e81007d0");
//!     assert_eq!(inspect::tree_at(&path, &octets)?, tree);
//!     Ok(())
//! }
//! ```
//!
//! ## List the names of an ENUMERATED
//!
//! ```
//! # use std::fmt::Write as _;
//! # let mut printed = String::new();
//! # macro_rules! println { ($($argument:tt)*) => { writeln!(printed, $($argument)*).unwrap() } }
//! use oxirush_ngap::inspect;
//!
//! // The names that the value can have
//! let names = inspect::enumerated_at("UEContextReleaseRequest", "/ngap/Cause/nas").unwrap();
//! println!("{:?}", names.unwrap());
//!
//! // This value is a CHOICE
//! let choice = inspect::enumerated_at("UEContextReleaseRequest", "/ngap/Cause");
//! assert_eq!(choice, Ok(None));
//! # assert_eq!(printed, r##"["normal-release", "authentication-failure", "deregister", "unspecified", "uE-not-in-PLMN-serving-area", "mobile-IAB-not-authorized", "iAB-not-authorized", "no-aiot-NAS-response"]
//! # "##);
//! ```
//!
//! ```text
//! ["normal-release", "authentication-failure", "deregister", "unspecified", "uE-not-in-PLMN-serving-area", "mobile-IAB-not-authorized", "iAB-not-authorized", "no-aiot-NAS-response"]
//! ```
//!
//! ## Check a path
//!
//! ```
//! # use std::fmt::Write as _;
//! # let mut printed = String::new();
//! # macro_rules! println { ($($argument:tt)*) => { writeln!(printed, $($argument)*).unwrap() } }
//! use oxirush_ngap::inspect;
//!
//! // Paths that can select a value
//! let check = |path| inspect::check_path("UEContextReleaseRequest", path);
//! assert_eq!(check("/ngap/Cause/nas"), Ok(()));
//! assert_eq!(check("/ngap/*/radioNetwork"), Ok(()));
//!
//! // A misspelt name, the segment `value`, and an IE that the message cannot have
//! for wrong in ["/ngap/Cause/radioNetwrok", "/ngap/RAN-UE-NGAP-ID/value", "/ngap/GUAMI"] {
//!     println!("{}", check(wrong).unwrap_err());
//! }
//! # assert_eq!(printed, r##""radioNetwrok" is not a member of Cause, which has radioNetwork, transport, nas, protocol, misc, choice-Extensions at /ngap/Cause/radioNetwrok
//! # a path is the tree's names joined: write `/ngap/RAN-UE-NGAP-ID` at /ngap/RAN-UE-NGAP-ID/value
//! # "GUAMI" is not an IE of UEContextReleaseRequest, which has AMF-UE-NGAP-ID, RAN-UE-NGAP-ID, PDUSessionResourceListCxtRelReq, Cause, GW-Context-Release-Indication at /ngap/GUAMI
//! # "##);
//! ```
//!
//! ```text
//! "radioNetwrok" is not a member of Cause, which has radioNetwork, transport, nas, protocol, misc, choice-Extensions at /ngap/Cause/radioNetwrok
//! a path is the tree's names joined: write `/ngap/RAN-UE-NGAP-ID` at /ngap/RAN-UE-NGAP-ID/value
//! "GUAMI" is not an IE of UEContextReleaseRequest, which has AMF-UE-NGAP-ID, RAN-UE-NGAP-ID, PDUSessionResourceListCxtRelReq, Cause, GW-Context-Release-Indication at /ngap/GUAMI
//! ```
//!
//! [`Ngap::object_set`](crate::Ngap::object_set) returns the IEs that a message can
//! have.
//!
//! ## Edit a handover container
//!
//! [Octets that contain a type](#octets-that-contain-a-type) explains the names in this
//! example.
//!
//! ```
//! # use std::fmt::Write as _;
//! # let mut printed = String::new();
//! # macro_rules! println { ($($argument:tt)*) => { writeln!(printed, $($argument)*).unwrap() } }
//! use oxirush_ngap::{ErrorKind, inspect, ngap::NGAPPDU};
//! use oxirush_ngap::tree;
//!
//! // Write the container as a value, under the name of its type
//! let name = "SourceNGRANNode-ToTargetNGRANNode-TransparentContainer";
//! let required = tree!({"message": "HandoverRequired", "ies": [
//!     {"AMF-UE-NGAP-ID": 42},
//!     {"RAN-UE-NGAP-ID": 7},
//!     {"SourceToTarget-TransparentContainer": {name: {
//!         "rRCContainer": "0102",
//!         "targetCell-ID": {"nR-CGI": {"pLMNIdentity": "208-93", "nRCellIdentity": 4660}},
//!         "uEHistoryInformation": [{"lastVisitedCellInformation": {"eUTRANCell": "00"}}],
//!     }}},
//! ]});
//!
//! // The tree of the PDU shows its octets
//! let mut tree = NGAPPDU::from_tree(&required).unwrap().to_tree();
//! println!("{}", tree["ies"][2]);
//!
//! // The path of a value in the container has the name of the type
//! let container = format!("/ngap/SourceToTarget-TransparentContainer/{name}");
//! let cell = format!("{container}/targetCell-ID/nR-CGI/nRCellIdentity");
//! assert_eq!(inspect::check_path("HandoverRequired", &cell), Ok(()));
//!
//! // The path is an error until `open` decodes the octets
//! assert_eq!(inspect::select(&tree, &cell).unwrap_err().kind(), ErrorKind::Path);
//! inspect::open(&mut tree, &cell).unwrap();
//! assert_eq!(inspect::select(&tree, &cell).unwrap(), [&tree!(4660)]);
//! println!("{}", inspect::select(&tree, &container).unwrap()[0]);
//!
//! // Edit the container
//! inspect::set(&mut tree, &cell, tree!(7)).unwrap();
//! let edited = NGAPPDU::from_tree(&tree).unwrap();
//! println!("{}", edited.to_tree()["ies"][2]);
//! # assert_eq!(printed, r##"{"SourceToTarget-TransparentContainer":"000201020002f8390000012340080100"}
//! # {"rRCContainer":"0102","targetCell-ID":{"nR-CGI":{"pLMNIdentity":"208-93","nRCellIdentity":4660}},"uEHistoryInformation":[{"lastVisitedCellInformation":{"eUTRANCell":"00"}}]}
//! # {"SourceToTarget-TransparentContainer":"000201020002f8390000000070080100"}
//! # "##);
//! ```
//!
//! ```text
//! {"SourceToTarget-TransparentContainer":"000201020002f8390000012340080100"}
//! {"rRCContainer":"0102","targetCell-ID":{"nR-CGI":{"pLMNIdentity":"208-93","nRCellIdentity":4660}},"uEHistoryInformation":[{"lastVisitedCellInformation":{"eUTRANCell":"00"}}]}
//! {"SourceToTarget-TransparentContainer":"000201020002f8390000000070080100"}
//! ```
//!
//! # Paths
//!
//! A path starts with `/ngap`. Then it has the names and the positions of the tree:
//!
//! ```text
//! /ngap/AMF-UE-NGAP-ID = 1
//! /ngap/Cause/radioNetwork = "user-inactivity"
//! /ngap/Cause/criticality = "reject"
//! ```
//!
//! The first segment after `/ngap` selects IEs of the message:
//!
//! | Segment | Selects |
//! |---|---|
//! | `RAN-UE-NGAP-ID` | The IE with this name. If the message has it twice, both |
//! | `0` | The IE at this position. The first one is 0 |
//! | `@id=85` | The IEs with this number |
//! | `*` | Every IE |
//! | `-` | The end of the message, for [`insert`] |
//!
//! The next segments go into the value:
//!
//! | Segment | Selects |
//! |---|---|
//! | A name | A member of a SEQUENCE, or an alternative of a CHOICE |
//! | `0`, `*` | An item of a list, or every item |
//! | The name of an IE | In a list of IEs, the IEs with this name |
//! | `criticality` | After an IE, its criticality. A tree has it only if it is not that of the specification |
//!
//! The name of an IE can follow its position: `/ngap/0/AMF-UE-NGAP-ID`. This is an error
//! if another IE is at this position. If the value has a member with the same name, the
//! path selects the member.
//!
//! The IEs of a transfer or of an extension container can follow it directly. If
//! PDUSessionType is the first IE of the transfer, these two paths are the same:
//!
//! ```text
//! /ngap/PDUSessionResourceSetupListSUReq/0/pDUSessionResourceSetupRequestTransfer/PDUSessionType
//! /ngap/PDUSessionResourceSetupListSUReq/0/pDUSessionResourceSetupRequestTransfer/protocolIEs/0/PDUSessionType
//! ```
//!
//! The JSON Encoding Rules have a segment `value` after an IE. A path here does not: write
//! `/ngap/Cause/radioNetwork`, not `/ngap/Cause/value/radioNetwork`.
//!
//! ## Names
//!
//! In a name, only letters and digits count, and case does not matter.
//! `/ngap/RAN-UE-NGAP-ID`, `/NGAP/ran_ue_ngap_id` and `/ngap/ranuengapid` are the same
//! path. This is true for IEs, members, messages and the values of an ENUMERATED.
//!
//! ## Missing values and wrong names
//!
//! A path selects nothing in these cases:
//!
//! - The message does not have the IE. `select` does not say whether the message could
//!   have it: [`check_path`] does.
//! - The value does not have the optional member.
//! - The CHOICE has another alternative. For example, `/ngap/Cause/nas` selects nothing
//!   if the cause is a `radioNetwork`.
//!
//! A name that the type cannot have is an error. The error lists the names that it can
//! have. After `*`, a name is an error only if no selected value can have it.
//!
//! # Values
//!
//! The form of a value depends on its ASN.1 type:
//!
//! | ASN.1 | JSON |
//! |---|---|
//! | `BOOLEAN` | `true` or `false` |
//! | `NULL` | `null` |
//! | `INTEGER` | A number of up to 64 bits |
//! | `ENUMERATED` | The name of the value |
//! | `OCTET STRING` | Hexadecimal digits |
//! | `BIT STRING` of one size | Hexadecimal digits. The last octet ends with zero bits |
//! | `BIT STRING` of several sizes | `{"value": "000004", "length": 22}`, with the length in bits |
//! | `BIT STRING` of one size with an extension marker | Hexadecimal digits for this size, and `value` and `length` for others |
//! | A character string | A string |
//! | `OBJECT IDENTIFIER` | A string, such as `"1.2.840"` |
//! | `SEQUENCE` | An object with the members that are present |
//! | `SEQUENCE OF` | A list |
//! | `CHOICE` | An object with one member, the alternative: `{"radioNetwork": "unspecified"}` |
//! | An open type | Hexadecimal digits. In the tree of a PDU, the decoded value |
//!
//! An optional `BIT STRING` whose size stands in the SEQUENCE always has `value` and
//! `length`, such as `dayofWeek` of `ScheduledCommunicationTime`.
//!
//! A tree is read strictly. Unknown members, integers outside their constraint, numbers
//! written as strings and bit strings with wrong octets are errors.
//!
//! ## Readable forms
//!
//! Some types have a shorter form in a tree:
//!
//! | Type | Form | Also read |
//! |---|---|---|
//! | `PLMNIdentity` | `"208-93"`, the MCC and the MNC | The octets: `"02f839"` or `"0x134001"` |
//! | `TransportLayerAddress` | `"10.0.0.1"`, `"2001:db8::1"`, or both with a comma | |
//! | `TAC`, `EPS-TAC`, `LAC`, `GTP-TEID`, `FiveG-TMSI`, `SST`, `PortNumber`, `AMFRegionID`, `AMFSetID`, `AMFPointer`, `NRCellIdentity`, `EUTRACellIdentity`, `UL-NAS-Count` | A number | Hexadecimal: `"0x1a"` |
//!
//! The form of the ASN.1 type is also read. A value without a readable form, such as an
//! address of 5 octets, is shown in that form.
//!
//! A PLMN or a number in a string of only decimal digits is an error, because the digits
//! could also be octets. For example, `"310410"` could be PLMN 310-410 or the octets
//! `31 04 10`. Write `"310-410"` or `"0x310410"`.
//!
//! # Errors
//!
//! | Kind | Cause |
//! |---|---|
//! | `UnknownMessage` | NGAP has no message with this name, or with this direction and procedure code |
//! | `UnknownIe` | NGAP has no IE with this name, or the IE has no type here. Write its octets instead |
//! | `Path` | The path has a wrong syntax or a name that the type cannot have, or an edit selects nothing |
//! | `Value` | The JSON is not a value of the type, is not a tree or has more than 256 levels, or an edit removes something that is always present |
//! | `UndecodableIe` | The path goes into a value that is shown as octets |
//! | `Decode` | The octets that you give to [`tree_at`] do not decode |
//!
//! The kind is also `Path` if the path goes through octets that [`open`] has not
//! decoded, or is over a limit: 64 segments, 4096 octets or 65,536 selected values.
//!
//! After an error, the tree is unchanged.
//!
//! # Octets that contain a type
//!
//! For some IEs, the ASN.1 has only an `OCTET STRING`, and the text of TS 38.413 says
//! what the octets contain. At a handover between NG-RAN nodes:
//!
//! | IE | Its octets contain | Clause |
//! |---|---|---|
//! | `SourceToTarget-TransparentContainer` | `SourceNGRANNode-ToTargetNGRANNode-TransparentContainer` | 9.3.1.20 |
//! | `TargetToSource-TransparentContainer` | `TargetNGRANNode-ToSourceNGRANNode-TransparentContainer` | 9.3.1.21 |
//! | `TargettoSource-Failure-TransparentContainer` | `TargetNGRANNode-ToSourceNGRANNode-FailureTransparentContainer` | 9.3.1.186 |
//!
//! At a handover to EPS, they contain types of TS 36.413. Call
//! `oxirush_s1ap::inspect::register()` once. Without it, the values inside
//! them cannot be read (`Value`):
//!
//! | IE | Its octets contain | Clause |
//! |---|---|---|
//! | `SourceToTarget-TransparentContainer` | `SourceeNB-ToTargeteNB-TransparentContainer` | 9.3.1.20 |
//! | `TargetToSource-TransparentContainer` | `TargeteNB-ToSourceeNB-TransparentContainer` | 9.3.1.21 |
//!
//! A message does not say which type its container has. So a tree shows the octets, and
//! you name the type:
//!
//! - **To write one**, write the name of the type with its value, in place of the
//!   octets: `{"SourceNGRANNode-ToTargetNGRANNode-TransparentContainer":
//!   {"rRCContainer": "…", …}}`.
//! - **To read one**, write the name of the type after the IE:
//!   `/ngap/SourceToTarget-TransparentContainer/SourceNGRANNode-ToTargetNGRANNode-TransparentContainer/targetCell-ID`. First call [`open`] with this path, which decodes the octets in the tree. [`check_path`] and [`enumerated_at`] do not need this. [`at`]
//!   does not take such a path.
//!
//! Octets that do not decode are `{"octets": "…"}` under the name of the type. The
//! `rRCContainer` stays octets, because it contains an RRC message.
//!
//! [`to_tree`]: NGAPPDU::to_tree
//! [`from_tree`]: NGAPPDU::from_tree

// The tables, the paths and the functions of the module, which oxirush-aper writes for
// both protocols.
oxirush_aper::__inspect! {
    bindings ngap, pdu NGAPPDU, any crate::ngap::ErrorIndication<'a>
}

use crate::ngap::NGAPPDU;
use oxirush_aper::Octets;
use oxirush_aper::json::{self, Tree};
use oxirush_aper::protocol::Pdu;

/// The tree of a PDU (feature `inspect`).
impl NGAPPDU<'_> {
    /// Converts this PDU to a tree: the name of its message, and its IEs in order.
    ///
    /// ```json
    /// {"message": "UEContextReleaseRequest",
    ///  "ies": [{"AMF-UE-NGAP-ID": 42}, {"RAN-UE-NGAP-ID": 7}, {"Cause": {"radioNetwork": "user-inactivity"}}]}
    /// ```
    ///
    /// ```
    /// use oxirush_ngap::{inspect, ngap::NGAPPDU};
    /// use oxirush_ngap::tree;
    ///
    /// // A UE CONTEXT RELEASE REQUEST
    /// let octets = hex::decode("002a4015000003000a0002002a005500020007000f40020500").unwrap();
    /// let pdu = NGAPPDU::decode(&octets)?;
    /// let tree = pdu.to_tree();
    /// assert_eq!(tree["message"], tree!("UEContextReleaseRequest"));
    /// assert_eq!(inspect::select(&tree, "/ngap/Cause/radioNetwork")?, [&tree!("user-inactivity")]);
    ///
    /// // Convert it back
    /// assert_eq!(NGAPPDU::from_tree(&tree)?.encode()?, octets);
    /// # Ok::<(), oxirush_ngap::Error>(())
    /// ```
    ///
    /// # IEs
    ///
    /// - An IE is an object with its name and its value. An unknown IE has its number
    ///   and its octets: `{"60000": {"octets": "c0ffee"}}`.
    /// - [Values](crate::inspect#values) describes the forms of the values.
    /// - An IE is `{"octets": "…"}` if its value does not decode, has additions of a
    ///   later version or is not in the canonical form. [`from_tree`](Self::from_tree)
    ///   then writes the same octets again.
    /// - `"criticality"` stands beside an IE only if it is not that of the
    ///   specification.
    /// - A transfer is the decoded value of its octets. IEs inside a value have the same
    ///   form as those of the message:
    ///
    /// ```json
    /// {"PDUSessionResourceSetupListSUReq": [{"pDUSessionID": 5, "s-NSSAI": {"sST": 1},
    ///   "pDUSessionResourceSetupRequestTransfer": {"protocolIEs": [
    ///     {"PDUSessionType": "ipv4"}]}}]}
    /// ```
    ///
    /// IEs beyond 64 levels of nesting remain opaque.
    ///
    /// # Unusual messages
    ///
    /// An unknown procedure has its code, its direction and its criticality:
    ///
    /// ```json
    /// {"procedure_code": 200, "direction": "InitiatingMessage", "ies": [], "criticality": "ignore"}
    /// ```
    ///
    /// A message without a list of IEs, such as the private message, has its octets:
    /// `{"message": "PrivateMessage", "octets": "…"}`. So has a message that does not
    /// decode.
    ///
    /// # Memory
    ///
    /// Bound the size of received PDUs before building trees. A measurement
    /// with 65,535 empty unknown IEs used 142 bytes of tree memory per input byte.
    /// The ratio depends on the message.
    pub fn to_tree(&self) -> Value {
        let (direction, code) = (self.direction(), self.procedure_code());
        let criticality = self.criticality().to_tree();
        shared::tree(&TABLES, direction, code, criticality, self.value())
    }

    /// Creates a PDU from a tree, as [`to_tree`](Self::to_tree) returns one.
    ///
    /// The IEs are encoded in the order of the tree.
    ///
    /// ```
    /// use oxirush_ngap::ngap::NGAPPDU;
    /// use oxirush_ngap::tree;
    ///
    /// let request = tree!({"message": "UEContextReleaseRequest", "ies": [
    ///     {"AMF-UE-NGAP-ID": 42},
    ///     {"RAN-UE-NGAP-ID": 7},
    ///     {"Cause": {"radioNetwork": "user-inactivity"}},
    /// ]});
    /// let octets = NGAPPDU::from_tree(&request)?.encode()?;
    /// assert_eq!(hex::encode(octets), "002a4015000003000a0002002a005500020007000f40020500");
    /// # Ok::<(), oxirush_ngap::Error>(())
    /// ```
    ///
    /// The specification gives the procedure code, the direction and the criticalities.
    /// You can also write:
    ///
    /// | Write | To |
    /// |---|---|
    /// | `"criticality"` beside the message or an IE | Replace that of the specification |
    /// | `{"octets": "…"}` as the value of an IE | Send these octets, right or wrong |
    /// | `"octets"` in place of `"ies"` | Send these octets as the message |
    /// | `"procedure_code"` and `"direction"` in place of `"message"` | Send an unknown procedure |
    ///
    /// `"criticality"` is required where the specification has none: for an IE that the
    /// message cannot have, for an extension that its type cannot have, and for an unknown
    /// procedure.
    ///
    /// # Errors
    ///
    /// - `UnknownMessage`: no message has this name.
    /// - `UnknownIe`: no IE has this name.
    /// - `Value`: the tree has another form, a value is not of its type, or a
    ///   criticality is missing.
    pub fn from_tree(tree: &Value) -> Result<NGAPPDU<'static>, Error> {
        let parts = shared::tree_parts(&TABLES, tree)?;
        let criticality = json::from_value(&parts.criticality)?;
        let value = Octets::owned(parts.message);
        Ok(NGAPPDU::__of(
            parts.direction,
            parts.code,
            criticality,
            value,
        ))
    }
    /// Returns the values at `path` in the [tree](Self::to_tree) of this PDU.
    ///
    /// The result is empty if the message does not decode.
    ///
    /// Naming an IE lets the decoder skip unrelated IE values. A wildcard or
    /// position at the IE level requires decoding the entire list. Each call
    /// returns owned values. For several paths, use [`select`] on one tree.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`select`].
    ///
    /// # Examples
    ///
    /// ```
    /// use oxirush_ngap::{inspect, ngap::NGAPPDU, tree};
    ///
    /// // A UE CONTEXT RELEASE REQUEST
    /// let octets = hex::decode("002a4015000003000a0002002a005500020007000f40020500").unwrap();
    /// let mut pdu = NGAPPDU::decode(&octets)?;
    /// let cause = tree::Path::new("/ngap/Cause/radioNetwork").unwrap();
    /// assert_eq!(pdu.select_at(&cause)?, [tree!("user-inactivity")]);
    ///
    /// pdu.set_at(&cause, tree!("unspecified"))?;
    /// assert_eq!(pdu.select_at(&cause)?, [tree!("unspecified")]);
    /// assert_eq!(inspect::select(&pdu.to_tree(), "/ngap/AMF-UE-NGAP-ID")?, [&tree!(42)]);
    /// # Ok::<(), oxirush_ngap::Error>(())
    /// ```
    pub fn select_at(&self, path: &crate::tree::Path) -> Result<Vec<Value>, Error> {
        let (direction, code) = (self.direction(), self.procedure_code());
        let criticality = self.criticality().to_tree();
        let tree = match shared::named_ie(&TABLES, path) {
            Some(ie) => {
                shared::tree_with_ie_alone(&TABLES, direction, code, criticality, self.value(), ie)
            }
            None => shared::tree(&TABLES, direction, code, criticality, self.value()),
        };
        Ok(shared::select(&TABLES, &tree, path)?
            .into_iter()
            .cloned()
            .collect())
    }

    /// Sets the value at `path` in the [tree](Self::to_tree) of this PDU.
    ///
    /// A named IE can be edited without decoding unrelated values. The other
    /// IEs keep their value octets, order and criticality. See [`set`] for the
    /// accepted values.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`set`] and [`from_tree`](Self::from_tree).
    /// On error the PDU remains unchanged.
    pub fn set_at(&mut self, path: &crate::tree::Path, value: Value) -> Result<(), Error> {
        let mut tree = self.tree_for(path);
        shared::set(&TABLES, &mut tree, path, value)?;
        *self = NGAPPDU::from_tree(&tree)?;
        Ok(())
    }

    // The tree of this PDU for an edit at `path`. Only the IE that `path` names is
    // decoded, or every IE if it names none.
    fn tree_for(&self, path: &crate::tree::Path) -> Value {
        let (direction, code) = (self.direction(), self.procedure_code());
        let criticality = self.criticality().to_tree();
        match shared::named_ie(&TABLES, path) {
            Some(ie) => shared::tree_of_ie(&TABLES, direction, code, criticality, self.value(), ie),
            None => shared::tree(&TABLES, direction, code, criticality, self.value()),
        }
    }
}
