//! Read a UE release request, a handover and the sessions in an initial context.
//!
//! The request builders in `common` supply synthetic messages.

mod common;

use std::error::Error;

use oxirush_ngap::identity::Plmn;
use oxirush_ngap::ngap::*;
use oxirush_ngap::{build_ngap, decode, extract_ngap_ies};

fn read_release(pdu: &NGAPPDU<'_>) -> Result<(), Box<dyn Error>> {
    // Read the two identifiers directly into Rust integers.
    extract_ngap_ies!(pdu, UEContextReleaseRequest,
        req amf_id: u64 = AMF_UE_NGAP_ID(id),
        req ran_id: u32 = RAN_UE_NGAP_ID(id),
        req cause: Cause = Cause(cause),
    );
    assert_eq!((amf_id, ran_id), (42, 7));
    assert_eq!(
        cause,
        Cause::radioNetwork(CauseRadioNetwork::user_inactivity)
    );
    println!("UE {amf_id} at the AMF, {ran_id} at the gNB. Cause {cause:?}");
    Ok(())
}

fn read_handover(pdu: &NGAPPDU<'_>) -> Result<(), Box<dyn Error>> {
    // A decoded message also supports the macro.
    let message: HandoverRequired = pdu.decode_value()?;
    extract_ngap_ies!(&message, HandoverRequired,
        req kind: HandoverType = HandoverType(kind),
        req target: TargetID = TargetID(target),
        req container: SourceToTargetTransparentContainer = SourceToTarget_TransparentContainer(value),
    );

    // This example has two gNBs in the same 5G system.
    assert_eq!(kind, HandoverType::intra5gs);
    let TargetID::targetRANNodeID(node) = target else {
        return Err("expected a target NG-RAN node".into());
    };
    let GlobalRANNodeID::globalGNB_ID(gnb) = node.global_ran_node_id else {
        return Err("expected a gNB".into());
    };
    let network = Plmn::try_from(gnb.plmn_identity)?;
    let info: SourceNGRANNodeToTargetNGRANNodeTransparentContainer = decode(&container.0)?;
    assert_eq!(info.ue_history_information.0.len(), 1);
    println!(
        "Target gNB in PLMN {network}, target cell {:?}",
        info.target_cell_id
    );
    Ok(())
}

fn read_sessions(pdu: &NGAPPDU<'_>) -> Result<(), Box<dyn Error>> {
    extract_ngap_ies!(pdu, InitialContextSetupRequest,
        req sessions: PDUSessionResourceSetupListCxtReq = PDUSessionResourceSetupListCxtReq(list),
        opt rate: u64 = UEAggregateMaximumBitRate(rate) => rate.ue_aggregate_maximum_bit_rate_dl.0,
    );
    if let Some(rate) = rate {
        println!("Downlink UE AMBR {rate} bit/s");
    }
    assert_eq!(sessions.0.len(), 1);
    for session in sessions.0 {
        // The check of the message does not check the transfers in it.
        let transfer = &session.pdu_session_resource_setup_request_transfer;
        assert!(PDUSessionResourceSetupRequestTransfer::check(transfer)?.is_empty());
        let transfer = transfer.decode()?;
        extract_ngap_ies!(transfer, PDUSessionResourceSetupRequestTransfer,
            req flows: QosFlowSetupRequestList = QosFlowSetupRequestList(flows),
            req rate: PDUSessionAggregateMaximumBitRate = PDUSessionAggregateMaximumBitRate(rate),
        );
        assert_eq!(flows.0.len(), 1);
        assert_eq!(flows.0[0].qos_flow_identifier.0, 1);
        assert_eq!(rate.pdu_session_aggregate_maximum_bit_rate_dl.0, 10_000_000);
        println!(
            "Session {} has {} QoS flow",
            session.pdu_session_id.0,
            flows.0.len()
        );
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let release = build_ngap!(
        UEContextReleaseRequest,
        AMF_UE_NGAP_ID(42),
        RAN_UE_NGAP_ID(7),
        Cause(CauseRadioNetwork::user_inactivity),
    )?;
    for pdu in [
        release,
        common::handover_required(100, 50)?,
        common::context_request(200, 10)?,
    ] {
        let wire = pdu.encode()?;
        let decoded = NGAPPDU::decode(&wire)?;
        assert!(decoded.check()?.is_empty());
        match decoded.kind() {
            NgapPduKind::UEContextReleaseRequest => read_release(&decoded)?,
            NgapPduKind::HandoverRequired => read_handover(&decoded)?,
            NgapPduKind::InitialContextSetupRequest => read_sessions(&decoded)?,
            kind => return Err(format!("unexpected message {kind:?}").into()),
        }
    }
    Ok(())
}
