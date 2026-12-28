//! Synthetic messages shared by the construction and extraction examples.

use std::error::Error;
use std::net::Ipv4Addr;

use oxirush_ngap::helpers::*;
use oxirush_ngap::identity::Plmn;
use oxirush_ngap::ngap::*;
use oxirush_ngap::{Containing, build_ngap, encode};

pub fn context_request(amf_ue_id: u64, ran_ue_id: u32) -> Result<NGAPPDU<'static>, Box<dyn Error>> {
    let network = Plmn::new("208", "93")?;
    let bit_rate = UEAggregateMaximumBitRate {
        ue_aggregate_maximum_bit_rate_dl: BitRate(1_000_000_000),
        ue_aggregate_maximum_bit_rate_ul: BitRate(500_000_000),
        ie_extensions: None,
    };
    let slice = s_nssai(1, Some([0x00, 0x00, 0x01]));

    Ok(build_ngap!(
        InitialContextSetupRequest,
        // The UE, on each side of the interface
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        // Its bit rate, its AMF, its sessions and its slices
        UEAggregateMaximumBitRate(bit_rate),
        GUAMI(guami(network, 1, 1, 0)?),
        PDUSessionResourceSetupListCxtReq(vec![session_setup_request(slice.clone())?]),
        AllowedNSSAI(vec![AllowedNSSAIItem::new(slice)]),
        // The fixed-width security field is a placeholder for this codec example.
        UESecurityCapabilities(ue_security_capabilities(&[0xf0, 0xf0])),
        SecurityKey([0; 32]),
    )?)
}

pub fn handover_required(
    amf_ue_id: u64,
    ran_ue_id: u32,
) -> Result<NGAPPDU<'static>, Box<dyn Error>> {
    let network = Plmn::new("208", "93")?;
    let target_gnb = global_gnb_id(network, 0x123456, 24)?;
    let target_area = TAI::new(network, [0x00, 0x00, 0x01]);
    let flow = QosFlowInformationItem::new(1);
    let session = PDUSessionResourceInformationItem::new(1, vec![flow]);
    let to_target = SourceNGRANNodeToTargetNGRANNodeTransparentContainer {
        pdu_session_resource_information_list: Some(vec![session].into()),
        ..SourceNGRANNodeToTargetNGRANNodeTransparentContainer::new(
            // A real source gNB supplies the RRC container. These bytes are a placeholder.
            vec![0x00, 0x01, 0x02],
            nr_cgi(network, 0x123456, 24, 1)?,
            vec![visited_cell(nr_cgi(network, 0x123455, 24, 1)?)],
        )
    };
    let transfer = Containing::of(&HandoverRequiredTransfer::new())?;

    Ok(build_ngap!(
        HandoverRequired,
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        // The kind of handover, its cause and its target
        HandoverType(HandoverType::intra5gs),
        Cause(CauseRadioNetwork::handover_desirable_for_radio_reason),
        TargetID(TargetRANNodeID::new(target_gnb, target_area)),
        // The sessions and the container that go to the target
        PDUSessionResourceListHORqd(vec![PDUSessionResourceItemHORqd::new(1, transfer)]),
        SourceToTarget_TransparentContainer(encode(&to_target)?),
    )?)
}

// The AMF requests one non-GBR QoS flow. Its session requires a bit rate.
fn session_setup_request(
    slice: SNSSAI,
) -> Result<PDUSessionResourceSetupItemCxtReq<'static>, Box<dyn Error>> {
    let priority = AllocationAndRetentionPriority::new(
        8,
        PreEmptionCapability::shall_not_trigger_pre_emption,
        PreEmptionVulnerability::not_pre_emptable,
    );
    let qos = QosFlowLevelQosParameters::new(NonDynamic5QIDescriptor::new(9), priority);
    let rate = PDUSessionAggregateMaximumBitRate {
        pdu_session_aggregate_maximum_bit_rate_dl: BitRate(10_000_000),
        pdu_session_aggregate_maximum_bit_rate_ul: BitRate(5_000_000),
        ie_extensions: None,
    };
    let transfer = build_ngap!(
        PDUSessionResourceSetupRequestTransfer,
        PDUSessionAggregateMaximumBitRate(rate),
        UL_NGU_UP_TNLInformation(GTPTunnel::new(Ipv4Addr::new(10, 0, 0, 1), 1)),
        PDUSessionType(PDUSessionType::ipv4),
        QosFlowSetupRequestList(vec![QosFlowSetupRequestItem::new(1, qos)]),
    )?;
    assert!(PDUSessionResourceSetupRequestTransfer::check(&transfer)?.is_empty());
    Ok(PDUSessionResourceSetupItemCxtReq::new(1, slice, transfer))
}

// The UE stayed in this cell for one minute.
fn visited_cell(cell: NRCGI) -> LastVisitedCellItem<'static> {
    let kind = CellType::new(CellSize::medium);
    let visited = LastVisitedNGRANCellInformation::new(cell, kind, 60);
    LastVisitedCellItem::new(visited)
}
