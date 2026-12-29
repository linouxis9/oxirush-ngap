# Changelog

Update oxirush-aper, oxirush-ngap and oxirush-s1ap together. Both protocol
crates require an exact version of oxirush-aper.

## 0.9.0 - unreleased

### Security

- `Debug` shows only the length of opaque octets, including unexpected key IEs.
  Errors for malformed hexadecimal values omit the supplied bytes.
- Earlier releases could print keys in debug output or tree errors. Check logs
  for exposed data if you used these features. Keep raw PDUs and trees private.

### Added

- `answer()` at the crate root selects a cause and a rejection flag from all
  deviations in a message.
- `check()` reports nested extension errors as `Deviation::InExtensions`.
  It checks membership, criticality, duplicates, the relative order of known IDs
  and the value type assigned by the enclosing extension set.
  Use `Deviation::inner()` to inspect the cause inside a list or extension.
- `answer()` gives a transfer syntax error priority over abstract syntax errors,
  even when the affected IE has criticality `ignore`.
- `put_ie::<T>()` changes the first matching IE or inserts one in specification
  order. It works on PDUs, messages and transfers containing protocol IEs.
- `OPT Name(option)` in `build_ngap!` includes an IE only for `Some`.
- `TransportLayerAddress` converts from IPv4, IPv6 or both.
  Use `ip_addresses()` to retrieve the addresses.
- With the feature `tree`, `NGAPPDU` implements `tree::Tree`. The functions
  `paths::select`, `set`, `insert`, `remove` and `open` accept a parsed
  `tree::Path` or a string.
- `NGAPPDU::select_at()` and `set_at()` accept a parsed `tree::Path`.
  Naming an IE lets the decoder skip unrelated values. Enable `tree`.
- `NgapPduKind::initiating()` identifies the request associated with an outcome.
- `ErrorKind::Limit` identifies local decoder limits separately from wire errors.
- The feature `sctp` adds the module `connection`. A `Connection` sends and receives PDUs over
  SCTP on Linux, and a `Listener` accepts the associations of gNBs. Both take a socket of your own with
  `new()`.
- `PPID` and `PORT` are the SCTP numbers of NGAP. `stream()` of a PDU returns its SCTP stream:
  stream 0, or the stream of its UE.
- `ue_ids()` returns the AMF UE NGAP ID and the RAN UE NGAP ID of a PDU, and
  `is_ue_associated()` whether it uses UE-associated signalling. In a PATH SWITCH REQUEST, the first
  one is the Source AMF UE NGAP ID. The text of the PDU shows it too.
- `Error::is_of_later_version()` identifies values added beyond this version's definitions.
- Each message's documentation lists its IEs and their types.
- `new()` of a struct takes its mandatory fields. Write `GTPTunnel::new(address, 1)` instead of a literal
  with `ie_extensions: None`, and `X { field: Some(value), ..X::new(mandatory) }` to set an optional
  field. A list takes an array, a `Vec` or its own type: `BroadcastPLMNItem::new(network, [slice])`.
  Two arguments that take the same values, such as two numbers, need their types, as in
  `UENGAPIDPair::new(AMFUENGAPID(42), RANUENGAPID(7))`. A struct with two mandatory fields of one
  type, or with two plain numbers, has no `new()`.
- `build_ngap!` builds a transfer that is a list of IEs, such as
  `build_ngap!(PDUSessionResourceSetupRequestTransfer, PDUSessionType(kind), ..)?`. It returns the
  `Containing` that the field of a session takes. Before, the transfer was a `ProtocolIEContainer` of
  `ie::PDUSessionType::field_of::<PDUSessionResourceSetupRequestTransfer>(kind)?`.
- `TAI`, `FiveGSTMSI` and `GUAMI` convert from `Tai5gs`, `STmsi5g` and `Guami` of `identity`, and
  back with `try_from()`. An IE of `build_ngap!` takes these types too.
- `PDUSessionID` converts from and to the `PduSessionId` of `identity`, and `ERABID` from
  `EpsBearerId` and back with `try_from()`. `new()` of an item takes a `PduSessionId`.
- `GTPTEID` and `FiveGTMSI` convert from and to `u32`, and `SST` from and to `u8`. Write
  `GTPTEID::from(1)` instead of `GTPTEID([0, 0, 0, 1])`, and `u32::from(teid)` instead of
  `u32::from_be_bytes(teid.0)`.

### Changed

- **Breaking.** `build_ngap!` and `Ie::field_of` check IE membership at compile time.
  To send an unexpected IE deliberately, supply its criticality with `IGNORE`,
  `REJECT`, `NOTIFY` or `Ie::field`.
- **Breaking.** `ie::<T>()` returns the value, or an error of the kind `MissingIe` that names
  the message and the IE. For an IE that can be absent, `opt_ie::<T>()` returns an `Option`.
  Write `pdu.ie::<T>()?` instead of `pdu.ie::<T>().ok_or(..)??`, and `pdu.opt_ie::<T>()?`
  instead of `pdu.ie::<T>().transpose()?`.
- **Breaking.** `extract_ngap_ies!` checks the message or transfer definition at
  compile time. Use `opt_ie::<T>()` to look for an IE outside the definition.
- **Breaking.** The fields and IEs that contain a transfer are a `Containing<'a, X>` instead
  of an `Octets<'a>`. Write `Containing::of(&transfer)?` instead of `encode(&transfer)?.into()`, and
  `item.transfer.decode()?` instead of `decode::<X>(&item.transfer)?`. A `Containing` holds the
  octets, and octets that are already encoded convert with `into()`.
- **Breaking.** `helpers` has no `plmn` and no `tai`. Write `Plmn::new("208", "93")?`, with the `Plmn` of
  `identity`, instead of `plmn("208", "93")?`, and `TAI::new(network, [0, 0, 1])` instead of
  `tai(network, [0, 0, 1])`. The other helpers take a `Plmn` or a `PLMNIdentity`.
- **Breaking.** `helpers` has no `guami`. Write `Guami::new(network, 1, 1, 0)?.into()`, with the `Guami` of
  `identity`, instead of `guami(network, 1, 1, 0)?`. An IE takes the `Guami` itself.
- **Breaking.** `PLMNIdentity` does not convert from `[u8; 3]`, because the octets of a TAC would convert
  too. Write `PLMNIdentity(octets)` instead of `PLMNIdentity::from(octets)`.
- **Breaking.** The feature `inspect` is `tree`, and the module `inspect` is `paths`.
  Write `features = ["tree"]` and `paths::select`.
- **Breaking.** The functions of trees and paths return `tree::Error`. `kind()` says what is
  wrong, `at()` where, and `member()` the name.
- **Breaking.** `ErrorKind` has no `Path`, `Value`, `UnknownMessage` and `UnknownIe`.
  Match on `tree::ErrorKind`.
- `paths::set` and `insert` take any value that converts to a tree, such as a number. `set` with
  `-` or the index after the last item adds to a list, as `insert` does.
- **Breaking.** `aper::Reader::finish` takes `&mut self` and returns `()`.
  Check `rest()` first to reject remaining octets.
- **Breaking.** Identities, trees and paths use oxirush-utils 0.6.
- **Breaking.** Types such as `NRFrequencyInfo` and `DRBStatusDL` now own their
  data. Omit their lifetimes and calls to `into_owned()`.
- **Breaking.** Ordinary decoding ignores trailing bytes. Use
  `NGAPPDU::decode_with_faults()` to report them or `aper::decode_strict` to reject them.
- `to_tree()` omits an extension's assigned criticality.
  It preserves overrides and unknown extension criticalities.
- The independent decoder tests require actual comparisons. The TShark check
  runs explicitly with `--ignored`. See [CONTRIBUTING.md](CONTRIBUTING.md).
- Helper errors report invalid gNB ID widths and cell numbers directly.

### Fixed

- `helpers::eutra_cgi` rejects ng-eNB IDs with the wrong bit length.
  They could produce an incorrect cell identity or panic in debug builds.
- `from_tree()` accepts the raw bytes of an S1AP handover container before
  registration of the S1AP tables.
- The MBS intended service area list belongs to `MBS-ServiceAreaInformation`.
  The enclosing list item has an empty extension set.
- Strict encoding checks UTF-8 node names in characters. The wire length
  remains a count of UTF-8 octets.
- A later-release ENUMERATED or CHOICE value produces `Deviation::OutsideRoot`.
  The receiver applies the IE's criticality.
- An extension integer that does not fit in its `u64` or `i64` is a value of a later version.
  `check()` reports `Deviation::OutsideRoot`, and the criticality of the IE decides.
- `check()` reports a mandatory extension that is missing.
- The session setup examples include the bit rate required for a non-GBR flow.
  The registration example forwards only the UE's advertised algorithms.

## 0.8.0 - 2026-11-16

Built with oxirush-aper 0.4.0 and oxirush-utils 0.3.

### Added

- `inspect::at(path)`: the type of the value at a path, and what its tree takes.
  `inspect::tree_at(path, octets)` returns the tree of octets of that type.
- `inspect::value_tree` and `inspect::value_from_tree`: the tree of one value.
- `encode_into` of a PDU: it appends the octets to a buffer. `encode` allocates once.

### Changed

- **Breaking:** `helpers::ue_security_capabilities` takes the octets of the NAS IE UE security
  capability (TS 24.501 §9.11.3.54), and keeps all algorithms, also those of E-UTRA.
- **Breaking:** the types of the messages and the IEs do not implement `tree::Tree`. Use
  `inspect::value_tree` and `inspect::value_from_tree`.

### Removed

- **Breaking:** the feature `serde`. A tree implements `Serialize` and `Deserialize`.

### Migration from 0.7

| 0.7 | 0.8 |
|-----|-----|
| `ue_security_capabilities(0xe0, 0xe0)` | `ue_security_capabilities(&[0xf0, 0xf0])` |
| `value.to_tree()`, `T::from_tree(&tree)` for a type without a lifetime | `inspect::value_tree(&value)?`, `inspect::value_from_tree::<T>(&tree)?` |
| `Message::from_tree(&tree)` | `NGAPPDU::from_tree(&tree)?`, then `decode_value::<Message>()?` |
| `features = ["serde"]`, `serde_json::to_string(&pdu)` | `serde_json::to_string(&pdu.to_tree())` |

## 0.7.0 - 2026-11-09

Built with oxirush-aper 0.3.0.

### Added

- `aper::check::answer` and `Deviation::rejects`: the cause to answer a message with, and whether
  to reject the message.
- `TimeToWait::seconds()` (TS 38.413 §9.3.1.56).

### Changed

- **Breaking:** `value` after the name of an IE is an error in a path of `inspect`. Write
  `/ngap/AMF-UE-NGAP-ID`. A bit string can still have a `value` member.

## 0.6.1 - 2026-11-08

Built with oxirush-aper 0.2.1.

### Added

- `Deviation::ExtensionAdditions`: a message has additions of a later version after its IEs.

### Fixed

- `set_protocol_ies()` keeps the extension additions of the message. It removed them.
- Every path of `inspect::paths` selects its value. Two did not: an IE without a name inside a
  value, and an IE inside a list with the same name.

## 0.6.0 - 2026-11-08

Built with oxirush-aper 0.2.0 and oxirush-utils 0.2.0. A PDU has one form as JSON, its tree.

### Added

- The handover containers of a handover to EPS (TS 38.413 §9.3.1.20 and §9.3.1.21), in a tree. Call
  `oxirush_s1ap::inspect::register()` first.
- `message.set_ie::<ie::X>(value)` changes an IE. `ie::X::field` and `ie::X::field_of` create one.
- `Ngap::object_sets()`, `object_set(direction, code)` and `object_set_named(name)`: the messages of
  the specification with their IEs. `Ngap::ie_names()` and `Ngap::item_criticality(id)`.
- `oxirush_ngap::decode` and `encode`, for any type of the specification.

### Changed

- **Breaking:** `build_ngap!` takes only the message. A criticality before it is that of the PDU.
- **Breaking:** a variant of `NgapPduKind` has the name of its message.
- **Breaking:** a path of `inspect` goes into the tree of a PDU, not into its view.
- **Breaking:** `Criticality` is the type of oxirush-aper: `Criticality::Reject`. The direction of a
  PDU is a `Direction`.
- **Breaking:** `NGAPPDU::decode` borrows from the input. Call `into_owned()` to keep the PDU.
- **Breaking:** an IE has one name in the macros and in the module `ie`: the one after its
  identifier.
- **Breaking:** a SEQUENCE has no `new`. Write a struct literal.
- **Breaking:** the kinds of an error of a tree or a path are `Value` and `Path`.
- **Breaking:** `helpers::eutra_cgi` takes an `NgENBID`.

### Removed

- **Breaking:** the view of a PDU. Use its tree.
- **Breaking:** `with_ngap_ie_mut!`, `build_ngap_ie!`, `message()`, `is_initiating()`,
  `procedure_name()`, `decode_borrowed`, `VERSION` and the lookups of `inspect`. The table has
  what to write instead.
- **Breaking:** `encode_into` of a PDU. Use `oxirush_ngap::aper::encode_into`.

### Migration from 0.5

| Before | Now |
|--------|-----|
| `pdu.to_view()?` | `pdu.to_tree()` |
| `NGAPPDU::from_view(&view)?`, `pdu.with_view(&view)?` | `NGAPPDU::from_tree(&tree)?` |
| `/ngap/AMF-UE-NGAP-ID/value`, `/ngap/Cause/value/nas` | `/ngap/AMF-UE-NGAP-ID`, `/ngap/Cause/nas` |
| `{"id": "X", "criticality": "c", "value": v}` in a view | `{"X": v, "criticality": "c"}`, the criticality only if it is not that of the specification |
| `/ngap/X/octets` set | `/ngap/X` set to `{"octets": "…"}` |
| The `decoded` of a transfer | The transfer itself |
| `Criticality::reject` | `Criticality::Reject` |
| `pdu.is_initiating()` | `pdu.direction() == Direction::Initiating` |
| `pdu.direction() == "SuccessfulOutcome"` | `pdu.direction() == Direction::Successful` |
| `NGAP_PDU::decode(&octets)?` | `NGAPPDU::decode(&octets)?.into_owned()` |
| `NGAP_PDU::decode_borrowed(&octets)?` | `NGAPPDU::decode(&octets)?` |
| `pdu.message::<M>()?` | `pdu.decode_value::<M>()?.into_owned()` |
| `pdu.procedure_name()` | `pdu.kind()`, or `pdu.to_string()` |
| `decode_open_type::<T>(&octets)`, `encode_open_type(&value)` | `oxirush_ngap::decode::<T>(&octets)`, `oxirush_ngap::encode(&value)` |
| `AMF_UE_NGAP_ID(42)` (the type) | `AMFUENGAPID(42)` |
| `ErrorKind::NoSuchMember`, `NothingSelected`, `NotOpened` | `ErrorKind::Path` |
| `ErrorKind::Form`, `Edit`, `Limit` | `ErrorKind::Value`, or `Path` for the limits of a path |
| `plmn_from(&identity)` | `Plmn::try_from(identity)` |
| `eutra_cgi(plmn, NgEnbKind::Macro, id, cell)` | `eutra_cgi(plmn, &NgENBID::macroNgENB_ID(Bits::new(id, 20)?), cell)` |
| `TAI::new(plmn, tac, None)` | `TAI { plmn_identity: plmn, tac, ie_extensions: None }` |
| `tree["message"] == "..."` | `tree["message"] == tree!("...")` |
| `build_ngap!(InitiatingMessage, Proc, Request, ...)` | `build_ngap!(Request, ...)` |
| `build_ngap!(SuccessfulOutcome, Proc, IGNORE, Response, ...)` | `build_ngap!(IGNORE Response, ...)` |
| `NgapPduKind::Initiating_Proc` | `NgapPduKind::` and the name of the message |
| `with_ngap_ie_mut!(m, M, X(id) = v)` | `m.set_ie::<ie::X>(v)` |
| `build_ngap_ie!(REJECT X(v))` | `ie::X::field(Criticality::Reject, v)` |
| `build_ngap_ie!(Message, X(v))` | `ie::X::field_of::<Message>(v)` |
| `inspect::message_ies(name)` | `Ngap::object_set_named(name)?.ies` |
| `inspect::message_names()`, `message_named(name)` | `Ngap::object_sets()`, `Ngap::object_set_named(name)` |
| `inspect::message_name(&pdu)` | `Ngap::object_set(pdu.direction(), pdu.procedure_code())?.name` |

## 0.5.0 - 2026-10-24

The types are generated from TS 38.413 V19.4.0 (Release 19) instead of V16.6.0. The codec is
[oxirush-aper](https://github.com/linouxis9/oxirush-aper) instead of rasn.

### Added

- `check()` and `check_structure()` of a PDU: the deviations from the specification.
  `criticality_diagnostics()` creates the IE for an answer.
- The feature `inspect`: a PDU as JSON, with paths to read and edit it.
- The macros and `check` also work on the seven transfers that contain IEs, such as
  `PDUSessionResourceSetupRequestTransfer`.
- `ie::<T>()` and `ies::<T>()` read
  an IE without decoding the others.
- `protocol_ies()`, `set_protocol_ies()` and `of_message()` of a PDU.
- `extract_ngap_ies!` takes a PDU, and has `lax` fields. A field can have the type of the number
  itself: `req id: u64 = AMF_UE_NGAP_ID(id)`.
- `PLMNIdentity` converts from and to the `Plmn` of oxirush-utils.
- The feature `serde`.

### Changed

- **Breaking:** the types of the values:

  | 0.4.2 | 0.5.0 |
  | --- | --- |
  | `Integer` | `u64`, or `i64` if the lower bound is negative |
  | `FixedOctetString<N>` | `[u8; N]` |
  | `OctetString`, `Any` | `Octets<'a>`: `Octets::from(vec)`, or `.into()` |
  | `FixedBitString<N>`, and `BitString` of up to 64 bits | `Bits`: `Bits::new(1, 10)?` |
  | Other `BitString` | `BitString<'a>`: `BitString::from([0xe0, 0x00])` |
  | `PrintableString`, `VisibleString`, `Utf8String` | `Cow<'a, str>` |
  | `SequenceOf<T>` | `Vec<T>` |
  | The statics `MAXNOOF…` | `pub const … : u64` |

- **Breaking:** a type that contains octets has a lifetime, such as `NASPDU<'a>`. Call
  `into_owned()` to keep a value longer than its input.
- **Breaking:** the names of the fields have the words of the ASN.1: `p_lmnidentity` is
  `plmn_identity`, `i_e_extensions` is `ie_extensions`, `g_nb_id` is `gnb_id`.
- **Breaking:** the macros return an `oxirush_ngap::Error`. `build_ngap!` panicked for a value that
  does not encode. An `opt` field returns an error if its IE does not decode.
- **Breaking:** `decode_value::<T>()` returns an error if the PDU has another message.
- **Breaking:** the macros name an IE after its identifier.
- **Breaking:** the helpers return a `Result` instead of a panic. `nr_cgi` and `global_gnb_id` take
  the length of the gNB ID.
- **Breaking:** `int_to_bitvec` and `bytes_to_bitvec` are gone. Use `Bits::new(value, width)?` and `BitString::from(octets)`.
- **Breaking:** one type `ProtocolIEContainer` replaces the container of each message.
- **Breaking:** Rust 1.88 is needed.
- `Display` of a PDU has the name of its message and the identifiers of the UE. `Debug` does not
  show the contents of a correctly placed key IE.
- **Breaking:** the specification renamed types: `UserLocationInformationN3IWF` is
  `UserLocationInformationN3IWFWithPortNumber`, and `PagingeDRXInformation`, `PagingEDRXCycle`
  and `PagingTimeWindow` start with `EUTRA`.

### Fixed

- The octets of a PLMN identity with an MNC of three digits (TS 38.413 §9.3.3.5). 310-410
  is `13 40 01`. `helpers::plmn` wrote `13 00 14`.
- The encoding of lists with a constraint, long bit strings, strings with a length of two octets,
  and empty open types.
- Unknown extension additions are skipped, and incomplete values are refused.

Earlier releases are described by their tags.
