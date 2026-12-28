/*
   OxiRush
   Copyright 2025-2026 Valentin D'Emmanuele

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

//! The UE identifiers, the signalling and the SCTP stream of a PDU.

use oxirush_ngap::{
    Criticality, Direction, ErrorKind, Ie, Ngap, PORT, PPID, Sender, UeIds, build_ngap, ie, ngap::*,
};

/// The messages of the procedures that TS 38.413 clause 8 gives non-UE-associated signalling,
/// by the clause of each. The clause names no signalling for Paging and the private message,
/// which have no UE identifier.
const NOT_OF_A_UE: &[(&str, &str)] = &[
    ("8.3.9", "RetrieveUEInformation"),
    ("8.3.10", "UEInformationTransfer"),
    ("8.5.1", "Paging"),
    ("8.5.2", "MulticastGroupPaging"),
    ("8.7.1", "NGSetupRequest"),
    ("8.7.2", "RANConfigurationUpdate"),
    ("8.7.3", "AMFConfigurationUpdate"),
    ("8.7.4", "NGReset"),
    ("8.7.6", "AMFStatusIndication"),
    ("8.7.7", "OverloadStart"),
    ("8.7.8", "OverloadStop"),
    ("8.7.9", "NGRemovalRequest"),
    ("8.8.1", "UplinkRANConfigurationTransfer"),
    ("8.8.2", "DownlinkRANConfigurationTransfer"),
    ("8.9.1", "WriteReplaceWarningRequest"),
    ("8.9.2", "PWSCancelRequest"),
    ("8.9.3", "PWSRestartIndication"),
    ("8.9.4", "PWSFailureIndication"),
    ("8.10.1", "DownlinkNonUEAssociatedNRPPaTransport"),
    ("8.10.1", "UplinkNonUEAssociatedNRPPaTransport"),
    ("8.14.3", "UERadioCapabilityIDMappingRequest"),
    ("8.16.1", "UplinkRIMInformationTransfer"),
    ("8.16.2", "DownlinkRIMInformationTransfer"),
    ("8.17.1", "BroadcastSessionSetupRequest"),
    ("8.17.2", "BroadcastSessionModificationRequest"),
    ("8.17.3", "BroadcastSessionReleaseRequest"),
    ("8.17.4", "BroadcastSessionReleaseRequired"),
    ("8.17.5", "BroadcastSessionTransportRequest"),
    ("8.18.1", "DistributionSetupRequest"),
    ("8.18.2", "DistributionReleaseRequest"),
    ("8.18.3", "MulticastSessionActivationRequest"),
    ("8.18.4", "MulticastSessionDeactivationRequest"),
    ("8.18.5", "MulticastSessionUpdateRequest"),
    ("8.19.1", "TimingSynchronisationStatusRequest"),
    ("8.19.2", "TimingSynchronisationStatusReport"),
    ("8.20.1", "InventoryRequest"),
    ("8.20.2", "InventoryReport"),
    ("8.20.3", "CommandRequest"),
    ("8.20.4", "AIOTSessionReleaseCommand"),
    ("8.20.5", "AIOTSessionReleaseRequest"),
    ("9.4.2", "PrivateMessage"),
];

/// A PDU of `code` in `direction` with an empty list of IEs.
fn empty(direction: Direction, code: u8) -> NGAPPDU<'static> {
    let (procedure_code, criticality) = (ProcedureCode(code), Criticality::Reject);
    let value = vec![0, 0, 0].into();
    match direction {
        Direction::Initiating => NGAPPDU::initiatingMessage(InitiatingMessage {
            procedure_code,
            criticality,
            value,
        }),
        Direction::Successful => NGAPPDU::successfulOutcome(SuccessfulOutcome {
            procedure_code,
            criticality,
            value,
        }),
        Direction::Unsuccessful => NGAPPDU::unsuccessfulOutcome(UnsuccessfulOutcome {
            procedure_code,
            criticality,
            value,
        }),
    }
}

#[test]
fn the_signalling_of_each_message_is_that_of_its_clause() {
    let mut found = Vec::new();
    for set in Ngap::object_sets() {
        let pdu = empty(set.direction, set.procedure_code);
        if !pdu.is_ue_associated() && set.name != "ErrorIndication" {
            let initiating = Ngap::object_set(Direction::Initiating, set.procedure_code).unwrap();
            found.push(initiating.name);
        }
    }
    found.sort_unstable();
    found.dedup();
    let mut expected: Vec<_> = NOT_OF_A_UE.iter().map(|(_, name)| *name).collect();
    expected.sort_unstable();
    assert_eq!(found, expected);
    // A procedure code that the specification does not have
    assert!(!empty(Direction::Initiating, 200).is_ue_associated());
}

/// TS 38.413 clause 8.7.5.
#[test]
fn an_error_indication_is_of_a_ue_if_it_names_one() {
    let cause = || Cause::protocol(CauseProtocol::semantic_error);
    let of_node = build_ngap!(ErrorIndication, Cause(cause())).unwrap();
    assert!(!of_node.is_ue_associated());
    assert_eq!(of_node.stream(Sender::Amf, 1).unwrap(), 0);
    let of_ue = build_ngap!(ErrorIndication, RAN_UE_NGAP_ID(7), Cause(cause())).unwrap();
    assert!(of_ue.is_ue_associated());
    assert_eq!(of_ue.stream(Sender::Amf, 10).unwrap(), 8);
}

#[test]
fn a_node_sends_each_message_of_a_ue_on_one_stream() {
    let first = build_ngap!(InitialUEMessage, RAN_UE_NGAP_ID(7), NAS_PDU(vec![0])).unwrap();
    let request = build_ngap!(HandoverRequest, AMF_UE_NGAP_ID(42)).unwrap();
    let both = build_ngap!(
        DownlinkNASTransport,
        AMF_UE_NGAP_ID(42),
        RAN_UE_NGAP_ID(7),
        NAS_PDU(vec![0])
    )
    .unwrap();
    let release = build_ngap!(
        UEContextReleaseCommand,
        UE_NGAP_IDs(UENGAPIDs::aMF_UE_NGAP_ID(AMFUENGAPID(42))),
        Cause(CauseNas::normal_release)
    )
    .unwrap();
    assert_eq!(
        first.ue_ids(),
        UeIds {
            amf: None,
            ran: Some(7)
        }
    );
    assert_eq!(
        both.ue_ids(),
        UeIds {
            amf: Some(42),
            ran: Some(7)
        }
    );
    assert_eq!(
        release.ue_ids(),
        UeIds {
            amf: Some(42),
            ran: None
        }
    );

    // Nine streams for the UEs: 1 + 7 % 9 and 1 + 42 % 9
    for pdu in [&first, &both] {
        assert_eq!(pdu.stream(Sender::Ran, 10).unwrap(), 8);
    }
    for pdu in [&request, &both, &release] {
        assert_eq!(pdu.stream(Sender::Amf, 10).unwrap(), 7);
    }
    // Two streams: the second one is that of every UE
    assert_eq!(both.stream(Sender::Amf, 2).unwrap(), 1);
}

/// TS 38.413 clause 8.4.4: the request has the identifier under the name of the source.
#[test]
fn a_path_switch_request_names_the_ue_of_the_source() {
    let pdu = build_ngap!(
        PathSwitchRequest,
        RAN_UE_NGAP_ID(7),
        SourceAMF_UE_NGAP_ID(42)
    )
    .unwrap();
    let ids = UeIds {
        amf: Some(42),
        ran: Some(7),
    };
    assert_eq!(pdu.ue_ids(), ids);
    assert_eq!(pdu.stream(Sender::Ran, 10).unwrap(), 8);
    let shown = pdu.to_string();
    assert!(
        shown.ends_with("SourceAMF-UE-NGAP-ID 42, RAN-UE-NGAP-ID 7"),
        "{shown}"
    );
}

#[test]
fn the_first_identifier_decides() {
    // The identifier has no octets
    let id = |octets: &'static [u8]| ProtocolIEField {
        id: ie::AMF_UE_NGAP_ID::ID.into(),
        criticality: Criticality::Reject,
        value: octets.into(),
    };
    let of = |fields| {
        let message = UplinkNASTransport {
            protocol_ies: ProtocolIEContainer(fields),
        };
        NGAPPDU::of_message(&message, Criticality::Ignore)
            .unwrap()
            .ue_ids()
            .amf
    };
    assert_eq!(of(vec![id(&[])]), None);
    assert_eq!(of(vec![id(&[]), id(&[0, 2])]), None);
    assert_eq!(of(vec![id(&[0, 1]), id(&[0, 2])]), Some(1));
}

#[test]
fn an_association_with_one_stream_does_not_carry_a_ue() {
    let pdu = build_ngap!(InitialUEMessage, RAN_UE_NGAP_ID(7), NAS_PDU(vec![0])).unwrap();
    let error = pdu.stream(Sender::Ran, 1).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Argument);
    assert_eq!(
        error.to_string(),
        "invalid number of streams: expected 2 or more for the signalling of a UE, found 1",
    );
}

/// The numbers that IANA assigned.
#[test]
fn the_payload_protocol_identifier_and_the_port() {
    assert_eq!((PPID, PORT), (60, 38412));
}
