//! Synthetic messages shared by the construction and extraction examples.

use std::net::Ipv4Addr;

use oxirush_ngap::helpers::*;
use oxirush_ngap::ngap::*;
use oxirush_ngap::{Error, Ie, build_ngap, encode, ie};

pub fn context_request(amf_ue_id: u64, ran_ue_id: u32) -> Result<NGAPPDU<'static>, Error> {
    let network = plmn("208", "93")?;
    let sessions = session_setup_request_list()?;
    let bit_rate = UEAggregateMaximumBitRate {
        ue_aggregate_maximum_bit_rate_dl: BitRate(1_000_000_000),
        ue_aggregate_maximum_bit_rate_ul: BitRate(500_000_000),
        ie_extensions: None,
    };
    let allowed_slice = AllowedNSSAIItem {
        s_nssai: s_nssai(1, Some([0x00, 0x00, 0x01])),
        ie_extensions: None,
    };

    build_ngap!(
        InitialContextSetupRequest,
        // The UE, on each side of the interface
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        // Its bit rate, its AMF, its sessions and its slices
        UEAggregateMaximumBitRate(bit_rate),
        GUAMI(guami(network, 1, 1, 0)?),
        PDUSessionResourceSetupListCxtReq(sessions),
        AllowedNSSAI(vec![allowed_slice]),
        // The fixed-width security field is a placeholder for this codec example.
        UESecurityCapabilities(ue_security_capabilities(&[0xf0, 0xf0])),
        SecurityKey([0; 32]),
    )
}

pub fn handover_required(amf_ue_id: u64, ran_ue_id: u32) -> Result<NGAPPDU<'static>, Error> {
    let network = plmn("208", "93")?;
    let target_gnb = GlobalRANNodeID::globalGNB_ID(global_gnb_id(network, 0x123456, 24)?);
    let target_area = tai(network, [0x00, 0x00, 0x01]);
    let target = TargetID::targetRANNodeID(TargetRANNodeID {
        global_ran_node_id: target_gnb,
        selected_tai: target_area,
        ie_extensions: None,
    });
    let cause = Cause::radioNetwork(CauseRadioNetwork::handover_desirable_for_radio_reason);
    let flow = QosFlowInformationItem {
        qos_flow_identifier: QosFlowIdentifier(1),
        dl_forwarding: None,
        ie_extensions: None,
    };
    let session = PDUSessionResourceInformationItem {
        pdu_session_id: PDUSessionID(1),
        qos_flow_information_list: QosFlowInformationList(vec![flow]),
        drbs_to_qos_flows_mapping_list: None,
        ie_extensions: None,
    };
    let to_target = SourceNGRANNodeToTargetNGRANNodeTransparentContainer {
        // A real source gNB supplies the RRC container. These bytes are a placeholder.
        rrc_container: RRCContainer::from(vec![0x00, 0x01, 0x02]),
        pdu_session_resource_information_list: Some(PDUSessionResourceInformationList(vec![
            session,
        ])),
        e_rab_information_list: None,
        target_cell_id: NGRANCGI::nR_CGI(nr_cgi(network, 0x123456, 24, 1)?),
        index_to_rfsp: None,
        ue_history_information: UEHistoryInformation(vec![visited_cell(nr_cgi(
            network, 0x123455, 24, 1,
        )?)]),
        ie_extensions: None,
    };

    build_ngap!(
        HandoverRequired,
        AMF_UE_NGAP_ID(amf_ue_id),
        RAN_UE_NGAP_ID(ran_ue_id),
        // The kind of handover, its cause and its target
        HandoverType(HandoverType::intra5gs),
        Cause(cause),
        TargetID(target),
        // The sessions and the container that go to the target
        PDUSessionResourceListHORqd(handover_required_sessions()?),
        SourceToTarget_TransparentContainer(encode(&to_target)?),
    )
}

pub fn tunnel(address: Ipv4Addr, teid: u32) -> UPTransportLayerInformation<'static> {
    UPTransportLayerInformation::gTPTunnel(GTPTunnel {
        transport_layer_address: TransportLayerAddress(oxirush_ngap::BitString::from(
            address.octets(),
        )),
        gtp_teid: GTPTEID(teid.to_be_bytes()),
        ie_extensions: None,
    })
}

// The AMF requests one non-GBR QoS flow. Its session requires a bit rate.
fn session_setup_request_list() -> Result<PDUSessionResourceSetupListCxtReq<'static>, Error> {
    type Transfer<'a> = PDUSessionResourceSetupRequestTransfer<'a>;
    let priority = AllocationAndRetentionPriority {
        priority_level_arp: PriorityLevelARP(8),
        pre_emption_capability: PreEmptionCapability::shall_not_trigger_pre_emption,
        pre_emption_vulnerability: PreEmptionVulnerability::not_pre_emptable,
        ie_extensions: None,
    };
    let qos = QosCharacteristics::nonDynamic5QI(NonDynamic5QIDescriptor {
        five_qi: FiveQI(9),
        priority_level_qos: None,
        averaging_window: None,
        maximum_data_burst_volume: None,
        ie_extensions: None,
    });
    let flow = QosFlowSetupRequestItem {
        qos_flow_identifier: QosFlowIdentifier(1),
        qos_flow_level_qos_parameters: QosFlowLevelQosParameters {
            qos_characteristics: qos,
            allocation_and_retention_priority: priority,
            gbr_qos_information: None,
            reflective_qos_attribute: None,
            additional_qos_flow_information: None,
            ie_extensions: None,
        },
        e_rab_id: None,
        ie_extensions: None,
    };
    let upf = tunnel(Ipv4Addr::new(10, 0, 0, 1), 1);
    let rate = PDUSessionAggregateMaximumBitRate {
        pdu_session_aggregate_maximum_bit_rate_dl: BitRate(10_000_000),
        pdu_session_aggregate_maximum_bit_rate_ul: BitRate(5_000_000),
        ie_extensions: None,
    };
    let transfer = Transfer {
        protocol_ies: ProtocolIEContainer(vec![
            ie::PDUSessionAggregateMaximumBitRate::field_of::<Transfer>(rate)?,
            ie::UL_NGU_UP_TNLInformation::field_of::<Transfer>(upf)?,
            ie::PDUSessionType::field_of::<Transfer>(PDUSessionType::ipv4)?,
            ie::QosFlowSetupRequestList::field_of::<Transfer>(QosFlowSetupRequestList(vec![flow]))?,
        ]),
    };
    let octets = encode(&transfer)?;
    assert!(Transfer::check(&octets)?.is_empty());
    let item = PDUSessionResourceSetupItemCxtReq {
        pdu_session_id: PDUSessionID(1),
        nas_pdu: None,
        s_nssai: s_nssai(1, Some([0x00, 0x00, 0x01])),
        pdu_session_resource_setup_request_transfer: octets.into(),
        ie_extensions: None,
    };
    Ok(PDUSessionResourceSetupListCxtReq(vec![item]))
}

// The UE stayed in this cell for one minute.
fn visited_cell(cell: NRCGI) -> LastVisitedCellItem<'static> {
    let visited = LastVisitedNGRANCellInformation {
        global_cell_id: NGRANCGI::nR_CGI(cell),
        cell_type: CellType {
            cell_size: CellSize::medium,
            ie_extensions: None,
        },
        time_ue_stayed_in_cell: TimeUEStayedInCell(60),
        time_ue_stayed_in_cell_enhanced_granularity: None,
        ho_cause_value: None,
        ie_extensions: None,
    };
    LastVisitedCellItem {
        last_visited_cell_information: LastVisitedCellInformation::nGRANCell(visited),
        ie_extensions: None,
    }
}

fn handover_required_sessions() -> Result<PDUSessionResourceListHORqd<'static>, Error> {
    let transfer = HandoverRequiredTransfer {
        direct_forwarding_path_availability: None,
        ie_extensions: None,
    };
    let item = PDUSessionResourceItemHORqd {
        pdu_session_id: PDUSessionID(1),
        handover_required_transfer: encode(&transfer)?.into(),
        ie_extensions: None,
    };
    Ok(PDUSessionResourceListHORqd(vec![item]))
}
