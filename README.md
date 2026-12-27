# oxirush-ngap

[![Crates.io](https://img.shields.io/crates/v/oxirush-ngap.svg)](https://crates.io/crates/oxirush-ngap)
[![Documentation](https://docs.rs/oxirush-ngap/badge.svg)](https://docs.rs/oxirush-ngap)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

Decode, build and check NGAP messages between a 5G base station (gNB) and the core
network's Access and Mobility Management Function (AMF). The codec implements aligned
PER for the ASN.1 types in 3GPP TS 38.413 V19.4.0.

Each protocol data unit (PDU) carries one message. Its information elements (IEs)
have names and a criticality. For an unknown IE the criticality tells the receiver
to reject the message, ignore the IE, or ignore it and notify the sender.

```rust
use oxirush_ngap::{build_ngap, extract_ngap_ies, ngap::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Decode a UE CONTEXT RELEASE REQUEST
    let bytes = hex::decode("002a4015000003000a0002002a005500020007000f40020500")?;
    let pdu = NGAPPDU::decode(&bytes)?;
    assert_eq!(
        pdu.to_string(),
        "UEContextReleaseRequest (procedure 42, initiating message), AMF-UE-NGAP-ID 42, \
         RAN-UE-NGAP-ID 7",
    );

    // Check the message, then read the required IEs by name.
    assert!(pdu.check()?.is_empty());
    extract_ngap_ies!(pdu, UEContextReleaseRequest,
        req amf_id: u64 = AMF_UE_NGAP_ID(id),
        req ran_id: u32 = RAN_UE_NGAP_ID(id),
        req cause: Cause = Cause(cause),
    );
    assert_eq!((amf_id, ran_id), (42, 7));
    assert_eq!(cause, Cause::radioNetwork(CauseRadioNetwork::user_inactivity));

    // Build the same message with another cause, and encode it
    let pdu = build_ngap!(UEContextReleaseRequest,
        AMF_UE_NGAP_ID(amf_id),
        RAN_UE_NGAP_ID(ran_id),
        Cause(CauseRadioNetwork::radio_connection_with_ue_lost),
    )?;
    let octets = "002a4015000003000a0002002a005500020007000f40020540";
    assert_eq!(hex::encode(pdu.encode()?), octets);
    Ok(())
}
```

## Installation

Use Rust 1.88 or later. Version 0.9 is unreleased. The examples on this page use
these dependencies.

```toml
[dependencies]
oxirush-ngap = { git = "https://github.com/linouxis9/oxirush-ngap", features = ["inspect"] }
hex = "0.4"
```

The optional `inspect` feature enables JSON trees and path-based edits. Omit
`features` for the default typed API. Use `oxirush_ngap::aper` for the matching
aligned PER codec and `oxirush_ngap::identity` for PLMN identities. With
`inspect`, `oxirush_ngap::tree` provides the same path and value types as the
NGAP API.

Parsed paths in `inspect` and the `tree::Tree` implementation require the
matching `oxirush-aper` 0.5 checkout. If your application depends directly on
a shared Git crate, use the same URL and revision as
[`Cargo.toml`](Cargo.toml) so Cargo uses one copy of its types.

## Choose an API

| Task | API |
|---|---|
| Identify the direction and procedure | `NGAPPDU::decode`, then `pdu.kind()` |
| Read one IE or every occurrence | `pdu.ie::<ie::Cause>()` or `pdu.ies::<ie::Cause>()` |
| Read several named IEs | `extract_ngap_ies!` |
| Decode a particular message | `pdu.decode_value::<InitialUEMessage>()` |
| Inspect the raw protocol IE list | `pdu.protocol_ies()` |
| Check a message and interpret deviations | `pdu.check()` and `answer()` |
| Build a message or change an IE | `build_ngap!` or `pdu.put_ie::<ie::Cause>(value)` |
| Create a PLMN, a tracking area or a cell identity | `helpers` |
| Decode or encode a transfer or handover container | `oxirush_ngap::decode` or `oxirush_ngap::encode` |
| Inspect or edit a field by path | `pdu.select_at()` or `pdu.set_at()` with `inspect` |

## Decode a PDU and read its IEs

Identify the protocol using the SCTP payload protocol identifier (PPID). NGAP uses
60 and S1AP uses 18. Bytes from one protocol can decode as a message of the other.

`NGAPPDU::decode` reads the envelope. It normally borrows the message bytes from
the receive buffer. Fragmented open types require a copy. To reuse the buffer,
call `into_owned()` on the PDU or on the fields you need to keep.

```rust
use oxirush_ngap::{NgapPduKind, extract_ngap_ies, ie, ngap::*};

fn receive(octets: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    let pdu = NGAPPDU::decode(octets)?;
    let handled = match pdu.kind() {
        NgapPduKind::UEContextReleaseRequest => {
            // Read only the fields needed for this summary.
            extract_ngap_ies!(pdu, UEContextReleaseRequest,
                req amf_id: u64 = AMF_UE_NGAP_ID(id),
                req ran_id: u32 = RAN_UE_NGAP_ID(id),
            );
            // One IE, by its marker type
            let cause = pdu.ie::<ie::Cause>().transpose()?;
            format!("release of AMF UE {amf_id}, RAN UE {ran_id}: {cause:?}")
        }
        NgapPduKind::Other { direction, procedure_code } => {
            format!("procedure {procedure_code} has no {direction}")
        }
        kind => format!("{kind:?} is not handled here"),
    };
    Ok(handled)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A UE CONTEXT RELEASE REQUEST, then an NG SETUP FAILURE
    let release = receive(&hex::decode("002a4015000003000a0002002a005500020007000f40020500")?)?;
    assert_eq!(release, "release of AMF UE 42, RAN UE 7: Some(radioNetwork(user_inactivity))");
    let failure = receive(&hex::decode("40150008000001000f400188")?)?;
    assert_eq!(failure, "NGSetupFailure is not handled here");
    Ok(())
}
```

Reading selected IEs leaves unrelated values undecoded. Use `check()` before
acting on a message. The macro reads the first occurrence of each requested IE.
Choose the keyword for each field separately.

| Keyword | Type | IE is missing | IE does not decode |
|-------|----|------------------------|-------------------------|
| `req` | `T` | Error `MissingIe` | Error `UndecodableIe` |
| `opt` | `Option<T>` | `None` | Error `UndecodableIe` |
| `lax` | `Option<T>` | `None` | `None` |

`req` and `opt` propagate errors to the enclosing function. A call with only
`lax` fields can return `None` for a missing IE, unreadable content or the wrong
message. Use it only when these cases can safely share a result.

An expression after `=>` converts the value. The macro checks IE membership at
compile time. Use `pdu.ie::<T>()` to look for an IE outside the message definition.

## Build a PDU

The macro uses the procedure and IE criticalities from TS 38.413. Write IEs in
the order listed in the message's documentation. An optional field with
`OPT` is omitted when its value is `None`.

```rust
use oxirush_ngap::{Criticality, Deviation, Message, build_ngap, ie, ngap::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let failure = |wait: Option<TimeToWait>| {
        build_ngap!(NGSetupFailure,
            Cause(CauseMisc::unknown_PLMN_or_SNPN),
            OPT TimeToWait(wait),
        )
    };
    let pdu = failure(None)?;
    assert_eq!(pdu.criticality(), Criticality::Reject);
    assert!(pdu.ie::<ie::TimeToWait>().is_none());
    let pdu = failure(Some(TimeToWait::v5s))?;
    assert_eq!(pdu.ie::<ie::TimeToWait>().transpose()?, Some(TimeToWait::v5s));
    assert!(pdu.check()?.is_empty());
    let message: NGSetupFailure = pdu.decode_value()?;
    assert_eq!(NGAPPDU::of_message(&message, NGSetupFailure::CRITICALITY)?, pdu);

    // TimeToWait is invalid here. This test supplies an explicit criticality.
    let wrong = build_ngap!(UEContextReleaseRequest,
        AMF_UE_NGAP_ID(1),
        RAN_UE_NGAP_ID(7),
        Cause(CauseRadioNetwork::user_inactivity),
        IGNORE TimeToWait(TimeToWait::v5s),
    )?;
    assert!(matches!(wrong.check()?.as_slice(), [Deviation::UnexpectedIe { id: 107, .. }]));
    Ok(())
}
```

To test an incorrect message, write `REJECT`, `IGNORE` or `NOTIFY` before an IE or
the message name. The compiler rejects an unexpected IE without an explicit
criticality.

| ASN.1 | Rust |
|---|---|
| `id-AMF-UE-NGAP-ID` (an IE) | `AMF_UE_NGAP_ID` |
| `Pre-emptionCapability` (a type) | `PreEmptionCapability` |
| `pLMNIdentity` (a field) | `plmn_identity` |

## Check a PDU session setup transfer

Check the outer message first. Each session has a separate transfer in an OCTET STRING.
The outer check leaves those bytes untouched. Check each transfer before using its tunnel
and QoS flows.

This example uses an IPv4 session with a single QoS flow. The transfer includes the session
bit rate, an uplink GTP tunnel, the session type and the flow list.
The non-GBR flow requires the bit rate (TS 38.413 §8.2.1).

```rust
use oxirush_ngap::{Ie, ie, extract_ngap_ies, ngap::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Encoded with pycrate 0.8.1. The tunnel ends at 192.0.2.1, TEID 1.
    let octets = hex::decode(
        "0000040082000808989680204c4b40008b000a01f0c00002010000000100860001000088000700090000091c00"
    )?;
    assert!(PDUSessionResourceSetupRequestTransfer::check(&octets)?.is_empty());
    let transfer: PDUSessionResourceSetupRequestTransfer = oxirush_ngap::decode(&octets)?;
    extract_ngap_ies!(transfer, PDUSessionResourceSetupRequestTransfer,
        req tunnel: UPTransportLayerInformation = UL_NGU_UP_TNLInformation(tunnel),
        req kind: PDUSessionType = PDUSessionType(kind),
        req flows: QosFlowSetupRequestList = QosFlowSetupRequestList(flows),
    );
    let UPTransportLayerInformation::gTPTunnel(tunnel) = tunnel else {
        return Err("expected a GTP tunnel".into());
    };
    assert_eq!(tunnel.transport_layer_address.0.as_octets(), [192, 0, 2, 1]);
    assert_eq!(u32::from_be_bytes(tunnel.gtp_teid.0), 1);
    assert_eq!(kind, PDUSessionType::ipv4);
    assert_eq!(flows.0.len(), 1);
    assert_eq!(flows.0[0].qos_flow_identifier.0, 9);
    assert_eq!(oxirush_ngap::encode(&transfer)?, octets);

    // This transfer encodes, but it lacks the tunnel and QoS flow list.
    let ipv6 = PDUSessionResourceSetupRequestTransfer {
        protocol_ies: ProtocolIEContainer(vec![
            ie::PDUSessionType::field_of::<PDUSessionResourceSetupRequestTransfer>(
                PDUSessionType::ipv6,
            )?,
        ]),
    };
    let octets = oxirush_ngap::encode(&ipv6)?;
    assert_eq!(hex::encode(&octets), "0000010086000110");
    let deviations = PDUSessionResourceSetupRequestTransfer::check(&octets)?;
    let deviations: Vec<String> = deviations.iter().map(ToString::to_string).collect();
    assert_eq!(deviations, [
        "UL-NGU-UP-TNLInformation (IE 139) is mandatory, and the message does not have it",
        "QosFlowSetupRequestList (IE 136) is mandatory, and the message does not have it",
    ]);

    Ok(())
}
```

## Decode a handover container

Choose the type of the transparent container from the handover procedure and direction
(TS 38.413 §§9.3.1.20–21). This example reads a source-to-target container for NG-RAN.
The RRC container stays opaque.

```rust
use oxirush_ngap::ngap::SourceNGRANNodeToTargetNGRANNodeTransparentContainer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let octets = hex::decode("000201020002f8390000012340080100")?;
    let container: SourceNGRANNodeToTargetNGRANNodeTransparentContainer =
        oxirush_ngap::decode(&octets)?;
    assert_eq!(
        format!("{:?}", container.target_cell_id),
        "nR_CGI(NRCGI { plmn_identity: PLMNIdentity(208-93), \
         nr_cell_identity: NRCellIdentity(0x1234/36), ie_extensions: None })",
    );
    assert_eq!(oxirush_ngap::encode(&container)?, octets);
    Ok(())
}
```

## Diagnose a failed NG setup

`check()` decodes the IEs and compares them with the message definition.
For an extension it checks the type assigned by the enclosing extension set.
Use `deviation.inner()` to inspect the error inside a list item or extension.
`check_structure()` checks presence, criticality, order and duplicates without decoding
the IE values. Both return an error if the IE container itself cannot be read.

Pass the complete list of deviations to `answer()`. The function returns a cause and a
rejection flag, or `None` if there is nothing to report. A rejection takes precedence over
an earlier notification (TS 38.413 §10.5).

```rust
use oxirush_ngap::{answer, build_ngap, ngap::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The setup request has the wrong criticality. It includes an unexpected
    // Notify IE and omits the mandatory global RAN node ID and tracking areas.
    let request = build_ngap!(IGNORE NGSetupRequest,
        IGNORE DefaultPagingDRX(PagingDRX::v128),
        NOTIFY TimeToWait(TimeToWait::v5s),
    )?;
    let octets = request.encode()?;
    let received = NGAPPDU::decode(&octets)?;
    let deviations = received.check()?;
    let listed: Vec<String> = deviations.iter().map(ToString::to_string).collect();
    assert_eq!(listed, [
        "the criticality of the PDU is ignore, and that of its procedure is reject",
        "TimeToWait (IE 107), at position 1, is not an IE of the message",
        "GlobalRANNodeID (IE 27) is mandatory, and the message does not have it",
        "SupportedTAList (IE 102) is mandatory, and the message does not have it",
    ]);

    // The AMF rejects the procedure, and reports the IEs at fault
    let (cause, reject) = answer(&deviations).ok_or("no cause")?;
    assert!(reject);
    assert_eq!(cause, CauseProtocol::abstract_syntax_error_reject);
    let failure = build_ngap!(NGSetupFailure,
        Cause(Cause::protocol(cause)),
        CriticalityDiagnostics(received.criticality_diagnostics_for_response(&deviations)),
    )?;
    assert_eq!(failure.to_string(), "NGSetupFailure (procedure 21, unsuccessful outcome)");
    assert_eq!(
        hex::encode(failure.encode()?),
        "40150018000002000f4001620013400c190220006b00001b40006640",
    );
    Ok(())
}
```

The AMF can send NG SETUP FAILURE here because it received an initiating request and has
enough information to build the failure. A notification alone allows the procedure to continue.

Apply the procedure's error rules before sending anything. For example, a response missing a
mandatory Reject IE requires local handling (§10.3.5). Handle errors in an ERROR INDICATION
locally (§10.5). The codec does not send a reply.

A transfer syntax error takes precedence over abstract syntax errors, even
for an IE with criticality `ignore` (§10.2). A later release can add a valid
PER value that this version cannot name. `Deviation::OutsideRoot` identifies
such a value and follows the criticality of its IE.

## Follow one UE from NG setup to initial context setup

The base station advertises its identity, tracking areas and slices. The AMF
answers the setup request. The gNB then forwards the UE's NAS registration
request in an INITIAL UE MESSAGE.

The AMF assigns its UE ID and sends a downlink NAS message. After authentication
and NAS security setup, it sends the UE context to the gNB.

This codec example omits the intervening exchanges. The security field is a
placeholder. A real AMF uses the established security context and the UE's
verified capabilities. Use [oxirush-nas](https://github.com/linouxis9/oxirush-nas)
to decode the NAS messages.

```rust
use oxirush_ngap::helpers::*;
use oxirush_ngap::{build_ngap, extract_ngap_ies, ngap::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let network = plmn("208", "93")?;
    let slices = || {
        SliceSupportList(vec![SliceSupportItem { s_nssai: s_nssai(1, None), ie_extensions: None }])
    };

    // The gNB: its identity, its name, and the tracking area and slices it serves
    let gnb = GlobalRANNodeID::globalGNB_ID(global_gnb_id(network, 0x123456, 24)?);
    let plmns = BroadcastPLMNList(vec![BroadcastPLMNItem {
        plmn_identity: network,
        tai_slice_support_list: slices(),
        ie_extensions: None,
    }]);
    let area = SupportedTAItem {
        tac: TAC([0, 0, 1]),
        broadcast_plmn_list: plmns,
        ie_extensions: None,
    };
    let request = build_ngap!(NGSetupRequest,
        GlobalRANNodeID(gnb),
        RANNodeName("gnb-1"),
        SupportedTAList(SupportedTAList(vec![area])),
        DefaultPagingDRX(PagingDRX::v128),
    )?;

    // The AMF reads it, and answers with its name, its GUAMI and its slices
    let octets = request.encode()?;
    let received = NGAPPDU::decode(&octets)?;
    assert!(received.check()?.is_empty());
    extract_ngap_ies!(received, NGSetupRequest,
        opt name: String = RANNodeName(name) => name.0.into_owned(),
        req areas: SupportedTAList = SupportedTAList(areas),
    );
    assert_eq!(received.to_string(), "NGSetupRequest (procedure 21, initiating message)");
    assert_eq!((name.as_deref(), areas.0.len()), (Some("gnb-1"), 1));
    let guamis = ServedGUAMIItem {
        guami: guami(network, 1, 1, 0)?,
        backup_amf_name: None,
        ie_extensions: None,
    };
    let support = PLMNSupportItem {
        plmn_identity: network,
        slice_support_list: slices(),
        ie_extensions: None,
    };
    let response = build_ngap!(NGSetupResponse,
        AMFName("amf-1"),
        ServedGUAMIList(ServedGUAMIList(vec![guamis])),
        RelativeAMFCapacity(RelativeAMFCapacity(255)),
        PLMNSupportList(PLMNSupportList(vec![support])),
    )?;
    assert!(response.check()?.is_empty());
    assert_eq!(response.to_string(), "NGSetupResponse (procedure 21, successful outcome)");

    // The gNB forwards a REGISTRATION REQUEST, with the cell the UE is in
    let cell = nr_cgi(network, 0x123456, 24, 1)?;
    let location = UserLocationInformationNR {
        nr_cgi: cell,
        tai: tai(network, [0, 0, 1]),
        time_stamp: None,
        ie_extensions: None,
    };
    // The UE supports 5G-EA0, 128-5G-EA2 and 128-5G-IA2. This example omits E-UTRA.
    let ue_capability = [0xa0, 0x20];
    let mut registration = hex::decode("7e004179000d0102f839000000000000001002")?;
    registration.extend_from_slice(&[0x2e, 2]); // UE security capability, two octets
    registration.extend_from_slice(&ue_capability);
    let initial = build_ngap!(InitialUEMessage,
        RAN_UE_NGAP_ID(7u32),
        NAS_PDU(registration),
        UserLocationInformation(UserLocationInformation::userLocationInformationNR(location)),
        RRCEstablishmentCause(RRCEstablishmentCause::mo_Signalling),
    )?;

    // The AMF reads the two IEs it needs, in place in the received octets
    let octets = initial.encode()?;
    let received = NGAPPDU::decode(&octets)?;
    assert!(received.check()?.is_empty());
    extract_ngap_ies!(received, InitialUEMessage,
        req ran_id: u32 = RAN_UE_NGAP_ID(id),
        req nas: NASPDU = NAS_PDU(nas),
    );
    assert_eq!(
        received.to_string(),
        "InitialUEMessage (procedure 15, initiating message), RAN-UE-NGAP-ID 7",
    );
    assert_eq!(nas.0.len(), 23);
    assert!(nas.0.ends_with(&ue_capability));

    // The AMF assigns its UE ID and sends an AUTHENTICATION REQUEST.
    let authentication = hex::decode(
        "7e0056000200002123553cbe9637a89d218ae64dae47bf35201055f328b43577b9b94a9ffac354dfafb3",
    )?;
    let downlink = build_ngap!(DownlinkNASTransport,
        AMF_UE_NGAP_ID(1u64),
        RAN_UE_NGAP_ID(ran_id),
        NAS_PDU(authentication),
    )?;
    assert!(downlink.check()?.is_empty());
    assert_eq!(
        downlink.to_string(),
        "DownlinkNASTransport (procedure 4, initiating message), AMF-UE-NGAP-ID 1, \
         RAN-UE-NGAP-ID 7",
    );

    // After the security mode: the UE's GUAMI, slices, security capabilities and KgNB.
    // The AMF forwards the advertised algorithms. The NGAP bitmaps omit algorithm 0.
    let mut k_gnb = [0; 32];
    let key = "c18166e13cfde1dea842c708f6e0b3372b6896664df4e865c0c78bd270852005";
    hex::decode_to_slice(key, &mut k_gnb)?;
    let setup = build_ngap!(InitialContextSetupRequest,
        AMF_UE_NGAP_ID(1u64),
        RAN_UE_NGAP_ID(ran_id),
        GUAMI(guami(network, 1, 1, 0)?),
        AllowedNSSAI(AllowedNSSAI(vec![AllowedNSSAIItem {
            s_nssai: s_nssai(1, None),
            ie_extensions: None,
        }])),
        UESecurityCapabilities(ue_security_capabilities(&ue_capability)),
        SecurityKey(k_gnb),
    )?;

    // The gNB checks the IEs and reads the two NR bitmaps.
    let octets = setup.encode()?;
    let received = NGAPPDU::decode(&octets)?;
    let deviations = received.check()?;
    extract_ngap_ies!(received, InitialContextSetupRequest,
        req capabilities: UESecurityCapabilities = UESecurityCapabilities(value),
        req key: SecurityKey = SecurityKey(key),
    );
    assert!(deviations.is_empty());
    assert_eq!(capabilities.nr_encryption_algorithms.0.as_octets(), [0x40, 0]);
    assert_eq!(capabilities.nr_integrity_protection_algorithms.0.as_octets(), [0x40, 0]);
    assert_eq!(capabilities.eutra_encryption_algorithms.0.as_octets(), [0, 0]);
    assert_eq!(capabilities.eutra_integrity_protection_algorithms.0.as_octets(), [0, 0]);
    assert!(key.0.as_octets() == k_gnb);
    Ok(())
}
```

## Edit a PDU as JSON

With `inspect`, call `to_tree()` to inspect several fields or edit multiple IEs.
For repeated lookups of one named IE, parse a `tree::Path` once and use
`select_at()`. The same path works with `inspect::select`, `set`, `insert`,
`remove` and `open`. An unchanged IE keeps its value octets, position and criticality.

A tree can contain keys and other private data. Keep it out of logs.

```rust
use oxirush_ngap::{inspect, ngap::NGAPPDU, tree};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A UE CONTEXT RELEASE REQUEST, as a tree
    let bytes = hex::decode("002a4015000003000a0002002a005500020007000f40020500")?;
    let mut tree = NGAPPDU::decode(&bytes)?.to_tree();
    assert_eq!(tree, tree!({"message": "UEContextReleaseRequest", "ies": [
        {"AMF-UE-NGAP-ID": 42},
        {"RAN-UE-NGAP-ID": 7},
        {"Cause": {"radioNetwork": "user-inactivity"}},
    ]}));

    // Each value with the path that selects it
    let paths: Vec<String> = inspect::paths(&tree)
        .iter()
        .map(|(path, value)| format!("{path} = {value}"))
        .collect();
    assert_eq!(paths, [
        "/ngap/AMF-UE-NGAP-ID = 42",
        "/ngap/RAN-UE-NGAP-ID = 7",
        r#"/ngap/Cause/radioNetwork = "user-inactivity""#,
    ]);

    // Set a value, and pick another alternative of a CHOICE
    let id = "/ngap/RAN-UE-NGAP-ID";
    inspect::set(&mut tree, id, tree!(9))?;
    assert_eq!(inspect::select(&tree, id)?, [&tree!(9)]);
    inspect::set(&mut tree, "/ngap/Cause/nas", tree!("Normal Release"))?;
    let edited = tree!({"message": "UEContextReleaseRequest", "ies": [
        {"AMF-UE-NGAP-ID": 42},
        {"RAN-UE-NGAP-ID": 9},
        {"Cause": {"nas": "normal-release"}},
    ]});
    assert_eq!(NGAPPDU::from_tree(&tree)?.to_tree(), edited);

    // A misspelt name is refused, and the tree stays as it was
    let before = tree.clone();
    let misspelt = inspect::set(&mut tree, "/ngap/Cause/radioNetwrok", tree!("unspecified"));
    let error = misspelt.unwrap_err();
    assert_eq!(
        error.to_string(),
        "\"radioNetwrok\" is not a member of Cause, which has radioNetwork, transport, nas, \
         protocol, misc, choice-Extensions at /ngap/Cause/radioNetwrok",
    );
    assert_eq!(tree, before);
    Ok(())
}
```

The tree uses ASN.1 field names and a JSON representation specific to this
crate. The [`inspect`] reference covers paths, repeated IEs, wildcards, lists
and handover containers.

## Write a message from its tree

Name the message and list its IEs in order. The message definition supplies the
procedure code, direction and assigned criticalities. An unknown IE needs
explicit criticality and a value in octets.

The tree implements serde's `Serialize` and `Deserialize`. To read JSON text, use
`text.parse::<tree::Value>()`. The PDU implements `tree::Tree`, so generic
readers can use `tree::from_value::<NGAPPDU>(&value)` as well.

```rust
use oxirush_ngap::{inspect, ngap::NGAPPDU, tree};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request = tree!({
        "message": "ue context release request",
        "ies": [
            {"AMF-UE-NGAP-ID": 42},
            {"RAN-UE-NGAP-ID": 7},
            {"Cause": {"radioNetwork": "user-inactivity"}},
            // An IE that the message does not have says its criticality
            {"RANNodeName": "gnb-1", "criticality": "ignore"},
            // An IE that no release has, as its octets
            {"65000": {"octets": "c0ffee"}, "criticality": "reject"},
        ],
    });
    let pdu = NGAPPDU::from_tree(&request)?;
    assert_eq!(
        hex::encode(pdu.encode()?),
        "002a4027000005000a0002002a005500020007000f40020500005240070200676e622d31fde80003c0ffee",
    );

    // The name gave the procedure and the criticalities, which the tree writes
    // where the message does not assign them
    assert_eq!(
        pdu.to_string(),
        "UEContextReleaseRequest (procedure 42, initiating message), AMF-UE-NGAP-ID 42, \
         RAN-UE-NGAP-ID 7",
    );
    let tree = pdu.to_tree();
    let criticalities = inspect::select(&tree, "/ngap/*/criticality")?;
    assert_eq!(criticalities, [&tree!("ignore"), &tree!("reject")]);
    Ok(())
}
```

## Limits

- `ErrorKind::Limit` means that the decoder reached a local limit.
  It does not establish a transfer syntax error.
- `Debug` shows only the length of opaque octets. Treat trees and encoded
  PDUs as sensitive. They can contain subscriber identities and keys.
- Keep the SCTP association and stream with the decoded PDU. The codec keeps
  no UE or procedure state.
- `check()` does not enforce conditions that depend on the procedure or UE state.
  A valid list of tracking areas does not establish that the AMF serves them.
- Use `aper::decode_with_faults::<NGAPPDU>()` to detect trailing bytes.
  Ordinary decoding ignores trailing bytes.
- Typed values discard unknown SEQUENCE additions on re-encoding. Preserve the
  original PDU or its tree when editing other fields.
- RRC containers stay opaque. Open a handover container with `inspect::open`.
  Register `oxirush_s1ap::inspect::register()` first for E-UTRAN containers.
- Bound the size of received PDUs. A measurement with 65,535 empty unknown
  IEs used 142 bytes of tree memory per input byte. Other messages differ.

## Performance

The following table covers version 0.8.0 (`e09770b`). Each cell summarizes six
PDUs using the median of ten rounds per PDU. The full decoder reads the typed
IE values and leaves embedded transfers as octets.

| Codec, on six common PDUs | Decoding, every IE as its type | Encoding |
|---|---|---|
| This crate | 206 to 973 ns | 158 to 615 ns |
| rasn 0.29 | 5.0–7.0× slower | 12–15× slower |
| hampi 0.7.2 | 5.8–10× slower | 14–19× slower |
| asn1c (Open5GS 2.8.0) | 11–18× slower | 11–17× slower |
| free5GC ngap 1.2.0 | 7.4–12× slower | 6.9–8.8× slower |
| pycrate 0.8.1 | 510–1,300× slower | 520–1,400× slower |

The measurements used one core of an Intel Xeon E5-2680 v4 in a KVM guest
with Linux 7.0 and Rust 1.100.0. See the [benchmark results](benches/README.md)
for individual times, versions and commands.

## Tests

```sh
cargo test --all-features
cargo run --example ngap_build_pdu
cargo run --example ngap_extract_ies
cargo run --example ngap_inspect --features inspect
```

The all-feature doctests run this page's Rust examples. The fixtures include
623 messages from pycrate 0.8.1 and 177 PDUs from lab runs with Open5GS,
free5GC and PacketRusher. See [CONTRIBUTING.md](CONTRIBUTING.md) for the
independent decoder checks and fuzz targets.

## Related crates

- [oxirush-sctp](https://github.com/linouxis9/oxirush-sctp) transports NGAP messages.
- [oxirush-nas](https://github.com/linouxis9/oxirush-nas) decodes NAS payloads.
- [oxirush-s1ap](https://github.com/linouxis9/oxirush-s1ap) handles LTE signalling.

See the [crate index](https://docs.rs/oxirush) for other protocols.
Report security issues privately as described in [SECURITY.md](SECURITY.md).

## License

Copyright 2025-2026 Valentin D'Emmanuele. Licensed under the
[Apache License, Version 2.0](LICENSE).

[`inspect`]: https://docs.rs/oxirush-ngap/latest/oxirush_ngap/inspect/index.html
