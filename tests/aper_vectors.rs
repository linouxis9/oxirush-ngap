//! Independent APER vectors for every procedure outcome in 3GPP TS 38.413 v19.4.0.
use oxirush_ngap::ngap::*;
use oxirush_ngap::{Fault, Faults, Octets};
use std::collections::BTreeSet;

fn value<'p>(pdu: &'p NGAPPDU<'p>) -> &'p Octets<'p> {
    match pdu {
        NGAPPDU::initiatingMessage(message) => &message.value,
        NGAPPDU::successfulOutcome(message) => &message.value,
        NGAPPDU::unsuccessfulOutcome(message) => &message.value,
        _ => panic!("unexpected alternative"),
    }
}

/// Where the octets of a value are cut short: at each octet for a value of the size
/// that a network sends, and for a longer one at its first and its last octets, in its
/// middle, and around the lengths at which a length determinant changes its form.
/// The bits at which `faults` notes octets after the value, when they are its only faults.
fn trailing(faults: &Faults) -> Vec<usize> {
    faults
        .iter()
        .map(|noted| {
            assert_eq!(noted.fault, Fault::TrailingOctets);
            noted.bit
        })
        .collect()
}

fn cuts(length: usize) -> Vec<usize> {
    if length <= 2048 {
        return (0..length).collect();
    }
    let forms = [127, 128, 16383, 16384, 32768, 49152, 65536];
    let around = forms.iter().flat_map(|form| form - 2..form + 6);
    let ends = (0..64).chain(length - 64..length).chain([length / 2]);
    let mut cuts: Vec<_> = ends.chain(around).filter(|cut| *cut < length).collect();
    cuts.sort_unstable();
    cuts.dedup();
    cuts
}

/// The message of a PDU as its type `$message`: it is written back as the octets that
/// it was read from, and these octets cut short are refused. With one octet more, the
/// message is read and the octet is noted (X.691 §11.1.4), which a strict decoding
/// refuses. A type that borrows is named without its lifetime, which each use gives it.
macro_rules! check_typed {
    ($message:ident, $pdu:expr, $name:expr) => {{
        let (pdu, name): (&NGAPPDU, &str) = ($pdu, $name);
        let raw = value(pdu);
        let decoded: $message = pdu
            .decode_value()
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(oxirush_ngap::encode(&decoded).unwrap(), *raw, "{name}");
        for cut in cuts(raw.len()) {
            assert!(
                oxirush_ngap::decode::<$message>(&raw[..cut]).is_err(),
                "{name}: prefix {cut}"
            );
        }
        for octet in [0, 0xff] {
            let mut bytes = raw.to_vec();
            bytes.push(octet);
            let (_, faults) = oxirush_ngap::aper::decode_with_faults::<$message>(&bytes)
                .unwrap_or_else(|error| panic!("{name}: trailing octet: {error}"));
            assert_eq!(trailing(&faults), [raw.len() * 8], "{name}: trailing octet");
            assert!(
                oxirush_ngap::aper::decode_strict::<$message>(&bytes).is_err(),
                "{name}: strict trailing octet"
            );
            let mut extra = pdu.clone();
            match &mut extra {
                NGAPPDU::initiatingMessage(message) => message.value = bytes.into(),
                NGAPPDU::successfulOutcome(message) => message.value = bytes.into(),
                NGAPPDU::unsuccessfulOutcome(message) => message.value = bytes.into(),
                _ => panic!("unexpected alternative"),
            }
            extra
                .decode_value::<$message>()
                .unwrap_or_else(|error| panic!("{name}: convenience API trailing octet: {error}"));
        }
    }};
}

macro_rules! message_types {
    ($($message:ident),+ $(,)?) => {
        fn check_message(name: &str, pdu: &NGAPPDU<'_>) {
            match name.replace('-', "_").as_str() {
                $(stringify!($message) => check_typed!($message, pdu, name),)+
                _ => panic!("missing message type: {name}"),
            }
        }
    };
}

message_types!(
    AMFConfigurationUpdate,
    AMFConfigurationUpdateAcknowledge,
    AMFConfigurationUpdateFailure,
    BroadcastSessionModificationRequest,
    BroadcastSessionModificationResponse,
    BroadcastSessionModificationFailure,
    BroadcastSessionReleaseRequest,
    BroadcastSessionReleaseResponse,
    BroadcastSessionSetupRequest,
    BroadcastSessionSetupResponse,
    BroadcastSessionSetupFailure,
    BroadcastSessionTransportRequest,
    BroadcastSessionTransportResponse,
    BroadcastSessionTransportFailure,
    DistributionSetupRequest,
    DistributionSetupResponse,
    DistributionSetupFailure,
    DistributionReleaseRequest,
    DistributionReleaseResponse,
    HandoverCancel,
    HandoverCancelAcknowledge,
    HandoverRequired,
    HandoverCommand,
    HandoverPreparationFailure,
    HandoverRequest,
    HandoverRequestAcknowledge,
    HandoverFailure,
    InitialContextSetupRequest,
    InitialContextSetupResponse,
    InitialContextSetupFailure,
    MTCommunicationHandlingRequest,
    MTCommunicationHandlingResponse,
    MTCommunicationHandlingFailure,
    MulticastSessionActivationRequest,
    MulticastSessionActivationResponse,
    MulticastSessionActivationFailure,
    MulticastSessionDeactivationRequest,
    MulticastSessionDeactivationResponse,
    MulticastSessionUpdateRequest,
    MulticastSessionUpdateResponse,
    MulticastSessionUpdateFailure,
    NGReset,
    NGResetAcknowledge,
    NGSetupRequest,
    NGSetupResponse,
    NGSetupFailure,
    PathSwitchRequest,
    PathSwitchRequestAcknowledge,
    PathSwitchRequestFailure,
    PDUSessionResourceModifyRequest,
    PDUSessionResourceModifyResponse,
    PDUSessionResourceModifyIndication,
    PDUSessionResourceModifyConfirm,
    PDUSessionResourceReleaseCommand,
    PDUSessionResourceReleaseResponse,
    PDUSessionResourceSetupRequest,
    PDUSessionResourceSetupResponse,
    PWSCancelRequest,
    PWSCancelResponse,
    RANConfigurationUpdate,
    RANConfigurationUpdateAcknowledge,
    RANConfigurationUpdateFailure,
    TimingSynchronisationStatusRequest,
    TimingSynchronisationStatusResponse,
    TimingSynchronisationStatusFailure,
    UEContextModificationRequest,
    UEContextModificationResponse,
    UEContextModificationFailure,
    UEContextReleaseCommand,
    UEContextReleaseComplete,
    UEContextResumeRequest,
    UEContextResumeResponse,
    UEContextResumeFailure,
    UEContextSuspendRequest,
    UEContextSuspendResponse,
    UEContextSuspendFailure,
    UERadioCapabilityCheckRequest,
    UERadioCapabilityCheckResponse,
    UERadioCapabilityIDMappingRequest,
    UERadioCapabilityIDMappingResponse,
    WriteReplaceWarningRequest,
    WriteReplaceWarningResponse,
    NGRemovalRequest,
    NGRemovalResponse,
    NGRemovalFailure,
    InventoryRequest,
    InventoryResponse,
    InventoryFailure,
    CommandRequest,
    CommandResponse,
    CommandFailure,
    AIOTSessionReleaseCommand,
    AIOTSessionReleaseComplete,
    AMFCPRelocationIndication,
    AMFStatusIndication,
    BroadcastSessionReleaseRequired,
    CellTrafficTrace,
    ConnectionEstablishmentIndication,
    DeactivateTrace,
    DownlinkNASTransport,
    DownlinkNonUEAssociatedNRPPaTransport,
    DownlinkRANConfigurationTransfer,
    DownlinkRANEarlyStatusTransfer,
    DownlinkRANStatusTransfer,
    DownlinkRIMInformationTransfer,
    DownlinkUEAssociatedNRPPaTransport,
    ErrorIndication,
    HandoverNotify,
    HandoverSuccess,
    InitialUEMessage,
    LocationReport,
    LocationReportingControl,
    LocationReportingFailureIndication,
    MulticastGroupPaging,
    NASNonDeliveryIndication,
    OverloadStart,
    OverloadStop,
    Paging,
    PDUSessionResourceNotify,
    PrivateMessage,
    PWSFailureIndication,
    PWSRestartIndication,
    RANCPRelocationIndication,
    RANPagingRequest,
    RerouteNASRequest,
    RetrieveUEInformation,
    RRCInactiveTransitionReport,
    SecondaryRATDataUsageReport,
    TimingSynchronisationStatusReport,
    TraceFailureIndication,
    TraceStart,
    UEContextReleaseRequest,
    UEInformationTransfer,
    UERadioCapabilityInfoIndication,
    UETNLABindingReleaseRequest,
    UplinkNASTransport,
    UplinkNonUEAssociatedNRPPaTransport,
    UplinkRANConfigurationTransfer,
    UplinkRANEarlyStatusTransfer,
    UplinkRANStatusTransfer,
    UplinkRIMInformationTransfer,
    UplinkUEAssociatedNRPPaTransport,
    InventoryReport,
    AIOTSessionReleaseRequest,
);

/// A vector of the fixtures: the name of its message, its octets, the code of its
/// procedure and the alternative of its PDU. It decodes to that message and encodes to
/// the same octets, and its octets cut short or with one more are refused. Returns the
/// alternative.
fn check_vector(name: &str, fields: &[&str]) -> &'static str {
    assert_eq!(fields.len(), 4, "{name}");
    let message = fields[0].split('/').next().unwrap();
    let wire = hex::decode(fields[1]).unwrap();
    let pdu = NGAPPDU::decode(&wire).unwrap_or_else(|error| panic!("{name}: {error}"));
    assert_eq!(hex::encode(pdu.encode().unwrap()), fields[1], "{name}");
    assert_eq!(pdu.procedure_code().to_string(), fields[2], "{name}");
    let choice = match &pdu {
        NGAPPDU::initiatingMessage(_) => "0",
        NGAPPDU::successfulOutcome(_) => "1",
        NGAPPDU::unsuccessfulOutcome(_) => "2",
        _ => panic!("unexpected alternative"),
    };
    assert_eq!(choice, fields[3], "{name}");
    check_message(message, &pdu);
    for cut in cuts(wire.len()) {
        assert!(
            NGAPPDU::decode(&wire[..cut]).is_err(),
            "{name}: prefix {cut}"
        );
    }
    for octet in [0, 0xff] {
        let mut extra = wire.clone();
        extra.push(octet);
        assert_eq!(
            NGAPPDU::decode(&extra).unwrap(),
            pdu,
            "{name}: trailing octet"
        );
        let (_, faults) = oxirush_ngap::aper::decode_with_faults::<NGAPPDU>(&extra).unwrap();
        assert_eq!(
            trailing(&faults),
            [wire.len() * 8],
            "{name}: trailing octet"
        );
    }
    choice
}

#[test]
fn all_procedure_outcomes_round_trip_and_reject_incomplete_encodings() {
    let mut names = BTreeSet::new();
    let mut choices = BTreeSet::new();
    for line in include_str!("fixtures/messages.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[0];
        assert!(names.insert(name), "duplicate message: {name}");
        choices.insert(check_vector(name, &fields));
    }
    assert_eq!(names.len(), 144);
    assert_eq!(choices.len(), 3);
}

/// `vectors.tsv` has each message with content, and vectors that are made for a length
/// or a size: `generate.py` of oxirush-aper says what each kind holds.
#[test]
fn the_vectors_with_content_round_trip_and_reject_incomplete_encodings() {
    let mut names = BTreeSet::new();
    let mut messages = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for line in include_str!("fixtures/vectors.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[0];
        assert!(names.insert(name), "duplicate vector: {name}");
        let (message, variant) = name.split_once('/').unwrap();
        messages.insert(message);
        kinds.insert(variant.split('-').next().unwrap());
        check_vector(name, &fields);
    }
    // Each message of each procedure has content in one vector at least.
    assert_eq!(messages.len(), 144);
    let kinds: Vec<_> = kinds.into_iter().collect();
    assert_eq!(kinds, ["bits", "count", "cover", "largest", "length"]);
}

#[test]
fn complete_open_types_of_null_are_one_zero_octet() {
    assert!(oxirush_ngap::decode::<()>(&[]).is_err());
    let (_, faults) = oxirush_ngap::aper::decode_with_faults::<()>(&[0]).unwrap();
    assert!(faults.is_empty());
    // The bits of that octet are padding, and octets after it trail (X.691 §11.1.4):
    // both are read, and noted.
    for (bytes, fault, bit) in [
        (vec![0xff], Fault::Padding, 0),
        (vec![0, 0], Fault::TrailingOctets, 8),
        (vec![0, 0xff], Fault::TrailingOctets, 8),
    ] {
        oxirush_ngap::decode::<()>(&bytes).unwrap();
        let (_, faults) = oxirush_ngap::aper::decode_with_faults::<()>(&bytes).unwrap();
        let noted: Vec<_> = faults
            .iter()
            .map(|noted| (noted.fault, noted.bit))
            .collect();
        assert_eq!(noted, [(fault, bit)], "{bytes:02x?}");
    }
    assert_eq!(oxirush_ngap::encode(&()).unwrap(), [0]);
    // Fewer than eight unused bits retain the decoder's receive policy.
    assert!(oxirush_ngap::decode::<bool>(&[0xff]).unwrap());
}

/// A message, an IE and its NAS payload cross the PER fragment boundary
/// at different offsets. Each contiguous value can borrow its own input.
#[test]
fn borrowed_nas_values_follow_their_own_fragment_boundaries() {
    use oxirush_ngap::ie;

    let mut checked = 0;
    for row in include_str!("fixtures/vectors.tsv").lines() {
        let mut fields = row.split('\t');
        let Some(length) = fields
            .next()
            .unwrap()
            .strip_prefix("DownlinkNASTransport/length-")
        else {
            continue;
        };
        let length = length.parse::<usize>().unwrap();
        let wire = hex::decode(fields.next().unwrap()).unwrap();
        let pdu = NGAPPDU::decode(&wire).unwrap();
        let message = value(&pdu);
        assert_eq!(message.is_borrowed(), message.len() < 16_384, "{length}");

        let ies = pdu.protocol_ies().unwrap();
        let field = &ies.0.iter().find(|ie| ie.id == ID_NAS_PDU).unwrap().value;
        assert_eq!(field.is_borrowed(), field.len() < 16_384, "{length}");
        let raw: NASPDU = oxirush_ngap::decode(field).unwrap();
        assert_eq!(raw.0.len(), length);
        assert_eq!(raw.0.is_borrowed(), length < 16_384, "{length}");

        let selected = pdu.ie::<ie::NAS_PDU>().unwrap().unwrap();
        assert_eq!(
            selected.0.is_borrowed(),
            field.is_borrowed() && raw.0.is_borrowed(),
            "{length}"
        );
        let owned = selected.into_owned();
        assert!(!owned.0.is_borrowed());
        assert_eq!(owned, raw);
        checked += 1;
    }
    assert_eq!(checked, 12);
}
