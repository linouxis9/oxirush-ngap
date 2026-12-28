//! Build and check NGAP messages and construct a standalone IE.
//!
//! The request builders in `common` also build the transfers inside each message.
//! See `ngap_decode_manually` for an example without macros.

mod common;

use std::error::Error;
use std::net::Ipv4Addr;

use oxirush_ngap::ngap::*;
use oxirush_ngap::{Containing, Ie, build_ngap, encode, ie};

fn main() -> Result<(), Box<dyn Error>> {
    let amf_ue_id: u64 = 1;
    let ran_ue_id: u32 = 0;

    // The macro uses the criticalities from TS 38.413.
    let pdu = build_ngap!(
        InitialContextSetupResponse,
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        PDUSessionResourceSetupListCxtRes(vec![session_setup_response()?]),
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
    let to_source = TargetNGRANNodeToSourceNGRANNodeTransparentContainer::new(vec![0xaa, 0xbb]);
    let pdu = build_ngap!(
        HandoverRequestAcknowledge,
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        PDUSessionResourceAdmittedList(vec![admitted_session()?]),
        TargetToSource_TransparentContainer(encode(&to_source)?),
    )?;

    print_and_encode(&pdu)?;

    let pdu = build_ngap!(NGSetupFailure, Cause(CauseMisc::unknown_PLMN_or_SNPN))?;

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

// Each response item contains a transfer.
fn session_setup_response() -> Result<PDUSessionResourceSetupItemCxtRes<'static>, Box<dyn Error>> {
    let tunnel = GTPTunnel::new(Ipv4Addr::new(10, 0, 0, 2), 2);
    let flows = vec![AssociatedQosFlowItem::new(1)];
    let transfer =
        PDUSessionResourceSetupResponseTransfer::new(QosFlowPerTNLInformation::new(tunnel, flows));
    let transfer = Containing::of(&transfer)?;
    Ok(PDUSessionResourceSetupItemCxtRes::new(1, transfer))
}

fn admitted_session() -> Result<PDUSessionResourceAdmittedItem<'static>, Box<dyn Error>> {
    let tunnel = GTPTunnel::new(Ipv4Addr::new(10, 0, 0, 3), 3);
    let flows = vec![QosFlowItemWithDataForwarding::new(1)];
    let transfer = Containing::of(&HandoverRequestAcknowledgeTransfer::new(tunnel, flows))?;
    Ok(PDUSessionResourceAdmittedItem::new(1, transfer))
}

fn print_and_encode(pdu: &NGAPPDU<'_>) -> Result<(), Box<dyn Error>> {
    let bytes = pdu.encode()?;
    let decoded = NGAPPDU::decode(&bytes)?;
    assert_eq!(decoded.kind(), pdu.kind());
    assert!(decoded.check()?.is_empty());
    // Encoded PDUs can contain keys. Print only the message summary and its length.
    println!("{decoded}, {} bytes", bytes.len());
    Ok(())
}
