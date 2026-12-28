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
oxirush-ngap = { git = "https://github.com/linouxis9/oxirush-ngap", features = ["tree", "sctp"] }
hex = "0.4"
tokio = { version = "1.36", features = ["macros", "rt"] }
```

No feature is enabled by default, and the typed API needs none. Tokio is only for `sctp`.

| Feature | Adds |
|---|---|
| `tree` | JSON trees, and edits by path |
| `sctp` | The module `connection`: NGAP over SCTP, on Linux |

The crate exports the crates that it uses: `oxirush_ngap::aper` is the PER codec,
`oxirush_ngap::identity` has the PLMN identities, and `oxirush_ngap::tree` has the trees.
Take their types from there, so that Cargo uses one copy of them.

## Which function to use

| Task | API |
|---|---|
| Identify the message | `NGAPPDU::decode()`, then `pdu.kind()` |
| Detect octets after the message | `NGAPPDU::decode_with_faults()`. `decode()` ignores them |
| Read an IE | `pdu.ie::<ie::Cause>()`, or `pdu.opt_ie::<ie::Cause>()` if it can be absent |
| Read every occurrence of an IE | `pdu.ies::<ie::Cause>()` |
| Read several IEs by name | `extract_ngap_ies!` |
| Read every IE, including unknown ones | `pdu.protocol_ies()` |
| Decode a particular message | `pdu.decode_value::<InitialUEMessage>()` |
| Build a message, or a transfer that is a list of IEs | `build_ngap!` |
| Change an IE | `pdu.put_ie::<ie::Cause>(value)` |
| Create a value with its mandatory fields | `new()` of its type, such as `GTPTunnel::new(address, 1)` |
| Create the identity of a node or a cell | `helpers` |
| Convert a PLMN, a TAI or a 5G-S-TMSI | `TAI::from(tai)`, with the types of `identity` |
| Check a message and choose the cause to answer | `pdu.check()` and `answer()` |
| Connect to an AMF, or listen as one | `connection::Connection` and `connection::Listener`, with the feature `sctp` |
| Send a PDU over an SCTP socket of your own | `PPID`, `PORT`, and `pdu.stream(Sender::Ran, streams)` for its stream |
| Find the UE of a PDU | `pdu.ue_ids()` |
| Decode or encode a transfer | `decode()` of its field, and `Containing::of()` |
| Decode or encode a handover container | `oxirush_ngap::decode()` and `oxirush_ngap::encode()` |
| Read or edit a field by path | `pdu.select_at()` or `pdu.set_at()`, with the feature `tree` |

## Follow one UE from NG setup to initial context setup

The gNB advertises its identity, tracking areas and slices, and the AMF answers. The
gNB then forwards the UE's NAS registration request in an INITIAL UE MESSAGE. The AMF
assigns its UE ID and sends a downlink NAS message. After the security procedures of
NAS, it sends the UE context to the gNB.

The example omits the exchanges in between, and its security key is a placeholder.
Use [oxirush-nas](https://github.com/linouxis9/oxirush-nas) to read the NAS messages.

```rust
use oxirush_ngap::helpers::*;
use oxirush_ngap::identity::Plmn;
use oxirush_ngap::{build_ngap, extract_ngap_ies, ngap::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let network = Plmn::new("208", "93")?;
    let slices = || vec![SliceSupportItem::new(s_nssai(1, None))];

    // The gNB: its identity, its name, and the tracking area and slices it serves
    let gnb = global_gnb_id(network, 0x123456, 24)?;
    let area = SupportedTAItem::new([0, 0, 1], vec![BroadcastPLMNItem::new(network, slices())]);
    let request = build_ngap!(NGSetupRequest,
        GlobalRANNodeID(gnb),
        RANNodeName("gnb-1"),
        SupportedTAList(vec![area]),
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
    let response = build_ngap!(NGSetupResponse,
        AMFName("amf-1"),
        ServedGUAMIList(vec![ServedGUAMIItem::new(guami(network, 1, 1, 0)?)]),
        RelativeAMFCapacity(255),
        PLMNSupportList(vec![PLMNSupportItem::new(network, slices())]),
    )?;
    assert!(response.check()?.is_empty());
    assert_eq!(response.to_string(), "NGSetupResponse (procedure 21, successful outcome)");

    // The gNB forwards a REGISTRATION REQUEST, with the cell the UE is in
    let cell = nr_cgi(network, 0x123456, 24, 1)?;
    let location = UserLocationInformationNR::new(cell, TAI::new(network, [0, 0, 1]));
    // The UE supports 5G-EA0, 128-5G-EA2 and 128-5G-IA2. This example omits E-UTRA.
    let ue_capability = [0xa0, 0x20];
    let mut registration = hex::decode("7e004179000d0102f839000000000000001002")?;
    registration.extend_from_slice(&[0x2e, 2]); // UE security capability, two octets
    registration.extend_from_slice(&ue_capability);
    let initial = build_ngap!(InitialUEMessage,
        RAN_UE_NGAP_ID(7),
        NAS_PDU(registration),
        UserLocationInformation(location),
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
        AMF_UE_NGAP_ID(1),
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
        AMF_UE_NGAP_ID(1),
        RAN_UE_NGAP_ID(ran_id),
        GUAMI(guami(network, 1, 1, 0)?),
        AllowedNSSAI(vec![AllowedNSSAIItem::new(s_nssai(1, None))]),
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

## Connect to an AMF

NGAP runs over SCTP, which Linux has in its kernel. A `Connection` sends each PDU on the
stream of its UE, and decodes what it receives. The PDU borrows from the buffer that you
pass to `recv()`.

```rust,no_run
use oxirush_ngap::connection::{Connection, ConnectionError};
use oxirush_ngap::{NgapPduKind, build_ngap, ngap::*};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let amf = Connection::connect("10.0.0.2:38412".parse()?).await?;
    // Add the IEs of your gNB, as in the example above
    amf.send(&build_ngap!(NGSetupRequest, RANNodeName("gnb-1"))?).await?;

    let mut octets = Vec::new();
    loop {
        match amf.recv(&mut octets).await {
            Ok(Some(pdu)) if pdu.kind() == NgapPduKind::NGSetupResponse => println!("ready"),
            Ok(Some(pdu)) => println!("{pdu}"),
            // The AMF shut the association down
            Ok(None) => return Ok(()),
            // The socket failed, as when the association is lost
            Err(ConnectionError::Io(error)) => return Err(error.into()),
            // A message that does not decode, or a restart of the AMF. The association goes on
            Err(error) => eprintln!("{error}"),
        }
    }
}
```

An AMF calls `Listener::bind()`, then `accept()` for each gNB. A `Connection` starts no
task and no timer, and does not match responses with requests. To send from one task and
receive in another, share it in an `Arc`. For options such as several local addresses or
a larger receive buffer, connect a socket of `connection::sctp` and pass it to
`Connection::new()`.

"Protocol not supported" means that the kernel has no SCTP: run `sudo modprobe sctp`.

[`examples/setup.rs`](examples/setup.rs) has a gNB and an AMF that exchange the NG setup
and one NAS message each way.

## Decode a PDU and read its IEs

Identify the protocol by the SCTP payload protocol identifier: `PPID` is 60 for NGAP and
18 for S1AP. Bytes of one protocol can decode as a message of the other.

`NGAPPDU::decode` reads the envelope. It normally borrows the message bytes from the
receive buffer. Fragmented open types require a copy. To reuse the buffer, call
`into_owned()` on the PDU or on the fields you need to keep.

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
            let cause = pdu.ie::<ie::Cause>()?;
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
    assert_eq!(release, "release of AMF UE 42, RAN UE 7: radioNetwork(user_inactivity)");
    let failure = receive(&hex::decode("40150008000001000f400188")?)?;
    assert_eq!(failure, "NGSetupFailure is not handled here");
    Ok(())
}
```

If the message has no such IE, `ie()` returns an error that names both, and `opt_ie()`
returns `None`.

Reading selected IEs leaves the others undecoded. Use `check()` before acting on a
message. The macro reads the first occurrence of each requested IE. Choose the keyword
for each field separately.

| Keyword | Type | IE is missing | IE does not decode |
|-------|----|------------------------|-------------------------|
| `req` | `T` | Error `MissingIe` | Error `UndecodableIe` |
| `opt` | `Option<T>` | `None` | Error `UndecodableIe` |
| `lax` | `Option<T>` | `None` | `None` |

`req` and `opt` return errors from the enclosing function. A call with only `lax` fields
gives `None` for a missing IE, unreadable content and the wrong message. Use it only
when these cases can share a result.

An expression after `=>` converts the value. The macro checks at compile time that the
message can have the IE. Use `pdu.opt_ie::<T>()` to look for another one.

## Build a PDU

The macro uses the criticalities of the procedure and its IEs from TS 38.413. Write the IEs
in the order of the message's documentation.

| Syntax | Result |
|---|---|
| `Name(value)` | Adds the IE with the criticality of the specification |
| `OPT Name(option)` | Adds the IE only for `Some(value)` |
| `REJECT Name(value)`, `IGNORE ...`, `NOTIFY ...` | Adds the IE with this criticality, also one that the message cannot have |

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
    assert_eq!(pdu.opt_ie::<ie::TimeToWait>()?, None);
    let pdu = failure(Some(TimeToWait::v5s))?;
    assert_eq!(pdu.opt_ie::<ie::TimeToWait>()?, Some(TimeToWait::v5s));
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

| ASN.1 | Rust |
|---|---|
| `id-AMF-UE-NGAP-ID` (an IE) | `AMF_UE_NGAP_ID` |
| `Pre-emptionCapability` (a type) | `PreEmptionCapability` |
| `pLMNIdentity` (a field) | `plmn_identity` |

## Build a PDU SESSION RESOURCE SETUP RESPONSE

`new()` takes the mandatory fields of a struct. The optional fields are `None`. To set
one, write `X { field: Some(value), ..X::new(mandatory) }`.

- A number, octets, an address, a `Plmn` or an alternative of a CHOICE converts to the type
  of its field, as in `AssociatedQosFlowItem::new(9)`. Another type of `identity`, such as
  a TAI, needs `into()`.
- Two arguments that take the same values, such as two numbers, need their types, as in
  `UENGAPIDPair::new(AMFUENGAPID(42), RANUENGAPID(7))`. The compiler then finds two
  arguments in the wrong order.
- A struct with two mandatory fields of one type, such as two bit rates, has no `new()`.
  Name its fields.

Each session has a transfer, which the AMF passes on to the SMF. The type of its field is
`Containing`, the octets of the transfer. `Containing::of()` encodes the transfer, and
`decode()` decodes it.

```rust
use oxirush_ngap::{Containing, build_ngap, ie, ngap::*};
use std::net::Ipv4Addr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The gNB receives the downlink of the QoS flow 9 at 10.0.0.9, TEID 1
    let tunnel = GTPTunnel::new(Ipv4Addr::new(10, 0, 0, 9), 1);
    let flows = vec![AssociatedQosFlowItem::new(9)];
    let downlink = QosFlowPerTNLInformation::new(tunnel, flows);
    let transfer = Containing::of(&PDUSessionResourceSetupResponseTransfer::new(downlink))?;
    let session = PDUSessionResourceSetupItemSURes::new(1, transfer);
    let response = build_ngap!(PDUSessionResourceSetupResponse,
        AMF_UE_NGAP_ID(42),
        RAN_UE_NGAP_ID(7),
        PDUSessionResourceSetupListSURes(vec![session]),
    )?;
    assert!(response.check()?.is_empty());

    // The AMF reads the sessions, and the SMF their transfers
    let sessions = response.ie::<ie::PDUSessionResourceSetupListSURes>()?;
    for session in &sessions.0 {
        let transfer = session.pdu_session_resource_setup_response_transfer.decode()?;
        let downlink = transfer.dl_qos_flow_per_tnl_information;
        let UPTransportLayerInformation::gTPTunnel(tunnel) =
            downlink.up_transport_layer_information
        else {
            return Err("expected a GTP tunnel".into());
        };
        assert_eq!((session.pdu_session_id.0, u32::from(tunnel.gtp_teid)), (1, 1));
    }
    Ok(())
}
```

## Check a PDU session setup transfer

Check the outer message first. It does not check the transfers of the sessions. Check each
transfer before using its tunnel and QoS flows.

This example uses an IPv4 session with a single QoS flow. The non-GBR flow requires the
session bit rate (TS 38.413 §8.2.1).

```rust
use oxirush_ngap::{build_ngap, extract_ngap_ies, ngap::*};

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
    assert_eq!(u32::from(tunnel.gtp_teid), 1);
    assert_eq!(kind, PDUSessionType::ipv4);
    assert_eq!(flows.0.len(), 1);
    assert_eq!(flows.0[0].qos_flow_identifier.0, 9);
    assert_eq!(oxirush_ngap::encode(&transfer)?, octets);

    // `build_ngap!` builds a transfer that is a list of IEs, for the field of a session.
    // This one encodes, but it lacks the tunnel and QoS flow list.
    let ipv6 = build_ngap!(PDUSessionResourceSetupRequestTransfer,
        PDUSessionType(PDUSessionType::ipv6),
    )?;
    assert_eq!(hex::encode(&ipv6), "0000010086000110");
    let deviations = PDUSessionResourceSetupRequestTransfer::check(&ipv6)?;
    let deviations: Vec<String> = deviations.iter().map(ToString::to_string).collect();
    assert_eq!(deviations, [
        "UL-NGU-UP-TNLInformation (IE 139) is mandatory, and the message does not have it",
        "QosFlowSetupRequestList (IE 136) is mandatory, and the message does not have it",
    ]);

    Ok(())
}
```

## Decode a handover container

Choose the type of the transparent container by the handover procedure and direction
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

## Check a message and answer it

`check()` decodes the known IEs and compares them with the message definition. It
returns an empty list when it finds no deviations. `check_structure()` checks presence,
criticality, order and duplicates without decoding the values. Both return an error if
the list of IEs cannot be read.

Use `deviation.inner()` for the problem inside a list item or an extension. The outer
deviation has the place.

`check()` of a PDU does not look into its transfers. A transfer that is a list of IEs has
its own check: `PDUSessionResourceSetupRequestTransfer::check(&octets)`. For another one,
`decode()` of its field is the check.

Pass the complete list of deviations to `answer()`. It returns a cause and a rejection
flag, or `None` if there is nothing to report. A rejection takes precedence over an
earlier notification (TS 38.413 §10.5).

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

The AMF can send NG SETUP FAILURE here because it received an initiating message.
Apply the rules of the procedure before you send anything:

- Handle a response that lacks a mandatory IE locally (§10.3.5).
- Never answer an ERROR INDICATION with another one (§10.5).
- A notification alone lets the procedure continue.

A transfer syntax error takes precedence over abstract syntax errors, even for an IE
with criticality `ignore` (§10.2). `Deviation::OutsideRoot` is a value of a later version:
the criticality of its IE decides.

## Edit a PDU as JSON

With the feature `tree`, call `to_tree()` to read several fields or edit several IEs.
Each value has a path, which starts with `/ngap` and the name of the IE. An unchanged IE
keeps its value octets, position and criticality.

For repeated reads of one IE, parse a `tree::Path` once and use `select_at()`. The same
path works with `paths::select`, `set`, `insert`, `remove` and `open`.

A tree can contain keys and complete NAS messages. Keep it out of logs.

```rust
use oxirush_ngap::{paths, ngap::NGAPPDU, tree};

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
    let paths: Vec<String> = paths::paths(&tree)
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
    paths::set(&mut tree, id, tree!(9))?;
    assert_eq!(paths::select(&tree, id)?, [&tree!(9)]);
    paths::set(&mut tree, "/ngap/Cause/nas", tree!("Normal Release"))?;
    let edited = tree!({"message": "UEContextReleaseRequest", "ies": [
        {"AMF-UE-NGAP-ID": 42},
        {"RAN-UE-NGAP-ID": 9},
        {"Cause": {"nas": "normal-release"}},
    ]});
    assert_eq!(NGAPPDU::from_tree(&tree)?.to_tree(), edited);

    // A misspelt name is refused, and the tree stays as it was
    let before = tree.clone();
    let misspelt = paths::set(&mut tree, "/ngap/Cause/radioNetwrok", tree!("unspecified"));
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

The tree has the names of the ASN.1, in a JSON form of this crate. The module [`paths`]
describes paths, repeated IEs, wildcards, lists, ENUMERATED names and handover
containers.

## Write a message from its tree

Name the message and list its IEs in order. The message definition gives the procedure
code, the direction and the criticalities. An IE that the message cannot have needs a
`criticality`. Any IE can be written as its octets, right or wrong.

The tree implements serde's `Serialize` and `Deserialize`. To read JSON text, use
`text.parse::<tree::Value>()`.

```rust
use oxirush_ngap::{paths, ngap::NGAPPDU, tree};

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
    let criticalities = paths::select(&tree, "/ngap/*/criticality")?;
    assert_eq!(criticalities, [&tree!("ignore"), &tree!("reject")]);
    Ok(())
}
```

## Limits

- `ErrorKind::Limit` means that the decoder reached a local limit. It does not show that
  the sender made an error.
- `Debug` shows only the length of opaque octets. Treat trees and encoded PDUs as
  sensitive. They can contain subscriber identities and keys.
- The codec keeps no association, UE or procedure state.
- `check()` does not enforce conditions that depend on the procedure or the UE state.
- `check()` of a PDU does not look into transfers and handover containers. Seven transfers,
  those that are lists of IEs, have a `check()`. For the others, decoding is the check.
- Typed values drop unknown SEQUENCE additions when they are encoded again. Change one IE
  with `put_ie()` or the tree to keep the others.
- RRC containers stay opaque. `paths::open` decodes a handover container. Call
  `oxirush_s1ap::paths::register()` first for the containers of S1AP.
- Bound the size of received PDUs. A tree of many small IEs takes far more memory than
  the octets.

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
cargo run --example ngap_tree --features tree
cargo run --example setup --features sctp
```

The tests run the examples of this page, and compile the one of SCTP. Without SCTP in the
kernel, the tests of `connection` skip.

The fixtures include 623 messages from pycrate
0.8.1 and 177 PDUs from lab runs with Open5GS, free5GC and PacketRusher.
[CONTRIBUTING.md](CONTRIBUTING.md) describes the comparisons with other decoders and the
fuzz targets. Report security issues privately as [SECURITY.md](SECURITY.md) says.

## License

Copyright 2025-2026 Valentin D'Emmanuele. Licensed under the
[Apache License, Version 2.0](LICENSE).

## Related crates

- [oxirush-sctp](https://github.com/linouxis9/oxirush-sctp) has the SCTP sockets of `connection`.
- [oxirush-nas](https://github.com/linouxis9/oxirush-nas) decodes NAS payloads.
- [oxirush-s1ap](https://github.com/linouxis9/oxirush-s1ap) handles LTE signalling.

See the [crate index](https://docs.rs/oxirush) for other protocols.

[`paths`]: https://docs.rs/oxirush-ngap/latest/oxirush_ngap/paths/index.html
