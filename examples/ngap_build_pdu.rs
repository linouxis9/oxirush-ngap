//! Build and check NGAP messages and construct a standalone IE.
//!
//! The request builders in `common` also encode the transfers inside each message.
//! See `ngap_decode_manually` for an example without macros.

mod common;

use std::net::Ipv4Addr;

use common::tunnel;
use oxirush_ngap::ngap::*;
use oxirush_ngap::{Error, Ie, build_ngap, encode, ie};

fn main() -> Result<(), Error> {
    let amf_ue_id: u64 = 1;
    let ran_ue_id: u32 = 0;

    // The macro uses the criticalities from TS 38.413.
    let pdu = build_ngap!(
        InitialContextSetupResponse,
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        PDUSessionResourceSetupListCxtRes(session_setup_response_list()?),
    )?;

    print_and_encode(&pdu)?;

    let pdu = build_ngap!(
        UEContextReleaseRequest,
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        Cause(CauseRadioNetwork::user_inactivity),
    )?;

    print_and_encode(&pdu)?;

    // The two requests use the same session and QoS flow.
    print_and_encode(&common::context_request(amf_ue_id, ran_ue_id)?)?;
    print_and_encode(&common::handover_required(amf_ue_id, ran_ue_id)?)?;

    // The target gNB supplies the RRC container. These bytes are a placeholder.
    let to_source = TargetNGRANNodeToSourceNGRANNodeTransparentContainer {
        rrc_container: RRCContainer::from(vec![0xaa, 0xbb]),
        ie_extensions: None,
    };
    let pdu = build_ngap!(
        HandoverRequestAcknowledge,
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        PDUSessionResourceAdmittedList(admitted_sessions()?),
        TargetToSource_TransparentContainer(encode(&to_source)?),
    )?;

    print_and_encode(&pdu)?;

    let pdu = build_ngap!(NGSetupFailure, Cause(CauseMisc::unknown_PLMN_or_SNPN),)?;

    print_and_encode(&pdu)?;

    // Construct one IE independently of the message.
    let cause_ie = ie::Cause::field(
        Criticality::Ignore,
        Cause::radioNetwork(CauseRadioNetwork::user_inactivity),
    )?;

    println!(
        "IE ID: {}, Criticality: {:?}",
        cause_ie.id.0, cause_ie.criticality
    );

    Ok(())
}

// Each response item carries an encoded transfer.
fn session_setup_response_list() -> Result<PDUSessionResourceSetupListCxtRes<'static>, Error> {
    let flow = AssociatedQosFlowItem {
        qos_flow_identifier: QosFlowIdentifier(1),
        qos_flow_mapping_indication: None,
        ie_extensions: None,
    };
    let transfer = PDUSessionResourceSetupResponseTransfer {
        dl_qos_flow_per_tnl_information: QosFlowPerTNLInformation {
            up_transport_layer_information: tunnel(Ipv4Addr::new(10, 0, 0, 2), 2),
            associated_qos_flow_list: AssociatedQosFlowList(vec![flow]),
            ie_extensions: None,
        },
        additional_dl_qos_flow_per_tnl_information: None,
        security_result: None,
        qos_flow_failed_to_setup_list: None,
        ie_extensions: None,
    };
    let item = PDUSessionResourceSetupItemCxtRes {
        pdu_session_id: PDUSessionID(1),
        pdu_session_resource_setup_response_transfer: encode(&transfer)?.into(),
        ie_extensions: None,
    };
    Ok(PDUSessionResourceSetupListCxtRes(vec![item]))
}

fn admitted_sessions() -> Result<PDUSessionResourceAdmittedList<'static>, Error> {
    let flow = QosFlowItemWithDataForwarding {
        qos_flow_identifier: QosFlowIdentifier(1),
        data_forwarding_accepted: None,
        ie_extensions: None,
    };
    let transfer = HandoverRequestAcknowledgeTransfer {
        dl_ngu_up_tnl_information: tunnel(Ipv4Addr::new(10, 0, 0, 3), 3),
        dl_forwarding_up_tnl_information: None,
        security_result: None,
        qos_flow_setup_response_list: QosFlowListWithDataForwarding(vec![flow]),
        qos_flow_failed_to_setup_list: None,
        data_forwarding_response_drb_list: None,
        ie_extensions: None,
    };
    let item = PDUSessionResourceAdmittedItem {
        pdu_session_id: PDUSessionID(1),
        handover_request_acknowledge_transfer: encode(&transfer)?.into(),
        ie_extensions: None,
    };
    Ok(PDUSessionResourceAdmittedList(vec![item]))
}

fn print_and_encode(pdu: &NGAPPDU<'_>) -> Result<(), Error> {
    let bytes = pdu.encode()?;
    let decoded = NGAPPDU::decode(&bytes)?;
    assert_eq!(decoded.kind(), pdu.kind());
    assert!(decoded.check()?.is_empty());
    // Encoded PDUs can contain keys. Print only the message summary and its length.
    println!("{decoded}, {} bytes", bytes.len());
    Ok(())
}
