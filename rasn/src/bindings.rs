#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod ngap_common_data_types {
    extern crate alloc;
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum Criticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum Presence {
        optional = 0,
        conditional = 1,
        mandatory = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "PrivateIE-ID")]
    pub enum PrivateIEID {
        #[rasn(value("0..=65535"))]
        local(u16),
        global(ObjectIdentifier),
    }
    impl From<u16> for PrivateIEID {
        fn from(value: u16) -> Self {
            Self::local(value)
        }
    }
    impl From<ObjectIdentifier> for PrivateIEID {
        fn from(value: ObjectIdentifier) -> Self {
            Self::global(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct ProcedureCode(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=65535"))]
    pub struct ProtocolExtensionID(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "ProtocolIE-ID", value("0..=65535"))]
    pub struct ProtocolIEID(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum TriggeringMessage {
        #[rasn(identifier = "initiating-message")]
        initiating_message = 0,
        #[rasn(identifier = "successful-outcome")]
        successful_outcome = 1,
        #[rasn(identifier = "unsuccessful-outcome")]
        unsuccessful_outcome = 2,
    }
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod ngap_constants {
    extern crate alloc;
    use super::ngap_common_data_types::{ProcedureCode, ProtocolIEID};
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    pub const ID_A2_X_PC5_QO_S_PARAMETERS: ProtocolIEID = ProtocolIEID(378);
    pub const ID_AIOTFIDENTIFIER: ProtocolIEID = ProtocolIEID(467);
    pub const ID_AIOTFNAME: ProtocolIEID = ProtocolIEID(476);
    pub const ID_AIOTSESSION_RELEASE: ProcedureCode = ProcedureCode(85);
    pub const ID_AIOTSESSION_RELEASE_COMMAND_TRANSFER: ProtocolIEID = ProtocolIEID(463);
    pub const ID_AIOTSESSION_RELEASE_COMPLETE_TRANSFER: ProtocolIEID = ProtocolIEID(464);
    pub const ID_AIOTSESSION_RELEASE_REQUEST: ProcedureCode = ProcedureCode(86);
    pub const ID_AIOTSESSION_RELEASE_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(465);
    pub const ID_AIO_T_COMMAND_ASSISTANCE_INFORMATION: ProtocolIEID = ProtocolIEID(473);
    pub const ID_AIO_T_CORRELATION_IDENTIFIER: ProtocolIEID = ProtocolIEID(466);
    pub const ID_AIO_T_DEVICE_IDENTIFICATION_REQUESTED: ProtocolIEID = ProtocolIEID(468);
    pub const ID_AIO_T_FOLLOWON_COMMAND_INDICATION: ProtocolIEID = ProtocolIEID(471);
    pub const ID_AIO_T_INVENTORY_ASSISTANCE_INFORMATION: ProtocolIEID = ProtocolIEID(470);
    pub const ID_AIO_T_NASPDU: ProtocolIEID = ProtocolIEID(474);
    pub const ID_AIO_T_REQUESTED_SERVICE_AREA_INFORMATION: ProtocolIEID = ProtocolIEID(469);
    pub const ID_AIO_T_SECURITY_INFO: ProtocolIEID = ProtocolIEID(496);
    pub const ID_AIO_T_SUPPORT: ProtocolIEID = ProtocolIEID(475);
    pub const ID_AMF_TNLASSOCIATION_FAILED_TO_SETUP_LIST: ProtocolIEID = ProtocolIEID(4);
    pub const ID_AMF_TNLASSOCIATION_SETUP_LIST: ProtocolIEID = ProtocolIEID(5);
    pub const ID_AMF_TNLASSOCIATION_TO_ADD_LIST: ProtocolIEID = ProtocolIEID(6);
    pub const ID_AMF_TNLASSOCIATION_TO_REMOVE_LIST: ProtocolIEID = ProtocolIEID(7);
    pub const ID_AMF_TNLASSOCIATION_TO_UPDATE_LIST: ProtocolIEID = ProtocolIEID(8);
    pub const ID_AMF_UE_NGAP_ID: ProtocolIEID = ProtocolIEID(10);
    pub const ID_AMF_UE_NGAP_ID2: ProtocolIEID = ProtocolIEID(450);
    pub const ID_AMFCPRELOCATION_INDICATION: ProcedureCode = ProcedureCode(64);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Elementary Procedures"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    pub const ID_AMFCONFIGURATION_UPDATE: ProcedureCode = ProcedureCode(0);
    pub const ID_AMFNAME: ProtocolIEID = ProtocolIEID(1);
    pub const ID_AMFOVERLOAD_RESPONSE: ProtocolIEID = ProtocolIEID(2);
    pub const ID_AMFSET_ID: ProtocolIEID = ProtocolIEID(3);
    pub const ID_AMFSTATUS_INDICATION: ProcedureCode = ProcedureCode(1);
    pub const ID_AMFTRAFFIC_LOAD_REDUCTION_INDICATION: ProtocolIEID = ProtocolIEID(9);
    pub const ID_ANPACKET_DELAY_BUDGET_UL: ProtocolIEID = ProtocolIEID(396);
    pub const ID_AUN3_DEVICE_ACCESS_INFO: ProtocolIEID = ProtocolIEID(440);
    pub const ID_ADDITIONAL_CANCELLEDLOCATION_REPORTING_REFERENCE_IDLIST: ProtocolIEID =
        ProtocolIEID(368);
    pub const ID_ADDITIONAL_DLFORWARDING_UPTNLINFORMATION: ProtocolIEID = ProtocolIEID(152);
    pub const ID_ADDITIONAL_DLQOS_FLOW_PER_TNLINFORMATION: ProtocolIEID = ProtocolIEID(155);
    pub const ID_ADDITIONAL_DLUPTNLINFORMATION_FOR_HOLIST: ProtocolIEID = ProtocolIEID(153);
    pub const ID_ADDITIONAL_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(154);
    pub const ID_ADDITIONAL_REDUNDANT_DL_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(183);
    pub const ID_ADDITIONAL_REDUNDANT_DLQOS_FLOW_PER_TNLINFORMATION: ProtocolIEID =
        ProtocolIEID(184);
    pub const ID_ADDITIONAL_REDUNDANT_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(185);
    pub const ID_ADDITIONAL_REDUNDANT_UL_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(186);
    pub const ID_ADDITIONAL_UL_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(126);
    pub const ID_ADDITIONAL_ULFORWARDING_UPTNLINFORMATION: ProtocolIEID = ProtocolIEID(172);
    pub const ID_ADDITIONAL_ULI: ProtocolIEID = ProtocolIEID(483);
    pub const ID_AERIAL_UE_FLIGHT_INFORMATION_ONGOING_REPORTING_FAILED: ProtocolIEID =
        ProtocolIEID(446);
    pub const ID_AERIAL_UE_FLIGHT_INFORMATION_REPORTING: ProtocolIEID = ProtocolIEID(493);
    pub const ID_AERIAL_UE_FLIGHT_INFORMATION_REPORTING_CONTROL_LIST: ProtocolIEID =
        ProtocolIEID(494);
    pub const ID_AERIAL_UESUBSCRIPTION_INFORMATION: ProtocolIEID = ProtocolIEID(373);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " IEs"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    pub const ID_ALLOWED_NSSAI: ProtocolIEID = ProtocolIEID(0);
    pub const ID_ALTERNATIVE_QO_SPARA_SET_LIST: ProtocolIEID = ProtocolIEID(220);
    pub const ID_ASSISTANCE_DATA_FOR_PAGING: ProtocolIEID = ProtocolIEID(11);
    pub const ID_ASSISTANCE_INFORMATION_QO_E_MEAS: ProtocolIEID = ProtocolIEID(398);
    pub const ID_ASSOCIATED_SESSION_ID: ProtocolIEID = ProtocolIEID(415);
    pub const ID_AUTHENTICATED_INDICATION: ProtocolIEID = ProtocolIEID(245);
    pub const ID_BEAM_MEASUREMENTS_REPORT_CONFIGURATION: ProtocolIEID = ProtocolIEID(361);
    pub const ID_BROADCAST_CANCELLED_AREA_LIST: ProtocolIEID = ProtocolIEID(12);
    pub const ID_BROADCAST_COMPLETED_AREA_LIST: ProtocolIEID = ProtocolIEID(13);
    pub const ID_BROADCAST_SESSION_MODIFICATION: ProcedureCode = ProcedureCode(66);
    pub const ID_BROADCAST_SESSION_RELEASE: ProcedureCode = ProcedureCode(67);
    pub const ID_BROADCAST_SESSION_RELEASE_REQUIRED: ProcedureCode = ProcedureCode(75);
    pub const ID_BROADCAST_SESSION_SETUP: ProcedureCode = ProcedureCode(68);
    pub const ID_BROADCAST_SESSION_TRANSPORT: ProcedureCode = ProcedureCode(80);
    pub const ID_BROADCAST_TRANSPORT_FAILURE_TRANSFER: ProtocolIEID = ProtocolIEID(417);
    pub const ID_BROADCAST_TRANSPORT_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(418);
    pub const ID_BROADCAST_TRANSPORT_RESPONSE_TRANSFER: ProtocolIEID = ProtocolIEID(419);
    pub const ID_BURST_ARRIVAL_TIME_DOWNLINK: ProtocolIEID = ProtocolIEID(279);
    pub const ID_CEMODE_BSUPPORT_INDICATOR: ProtocolIEID = ProtocolIEID(224);
    pub const ID_CEMODE_BRESTRICTED: ProtocolIEID = ProtocolIEID(222);
    pub const ID_CN_MT_COMMUNICATION_HANDLING: ProtocolIEID = ProtocolIEID(405);
    pub const ID_CNASSISTED_RANTUNING: ProtocolIEID = ProtocolIEID(165);
    pub const ID_CNPACKET_DELAY_BUDGET_DL: ProtocolIEID = ProtocolIEID(187);
    pub const ID_CNPACKET_DELAY_BUDGET_UL: ProtocolIEID = ProtocolIEID(188);
    pub const ID_CNTYPE_RESTRICTIONS_FOR_EQUIVALENT: ProtocolIEID = ProtocolIEID(160);
    pub const ID_CNTYPE_RESTRICTIONS_FOR_SERVING: ProtocolIEID = ProtocolIEID(161);
    pub const ID_CANCEL_ALL_WARNING_MESSAGES: ProtocolIEID = ProtocolIEID(14);
    pub const ID_CANDIDATE_RELAY_UEINFORMATION_LIST: ProtocolIEID = ProtocolIEID(382);
    pub const ID_CAUSE: ProtocolIEID = ProtocolIEID(15);
    pub const ID_CELL_IDLIST_FOR_RESTART: ProtocolIEID = ProtocolIEID(16);
    pub const ID_CELL_TRAFFIC_TRACE: ProcedureCode = ProcedureCode(2);
    pub const ID_CLOCK_QUALITY_REPORTING_CONTROL_INFO: ProtocolIEID = ProtocolIEID(390);
    pub const ID_COMM_SERVICE_TYPE: ProtocolIEID = ProtocolIEID(399);
    pub const ID_COMMAND_FAILURE_TRANSFER: ProtocolIEID = ProtocolIEID(462);
    pub const ID_COMMAND_REQUEST: ProcedureCode = ProcedureCode(84);
    pub const ID_COMMAND_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(460);
    pub const ID_COMMAND_RESPONSE_TRANSFER: ProtocolIEID = ProtocolIEID(461);
    pub const ID_COMMON_NETWORK_INSTANCE: ProtocolIEID = ProtocolIEID(166);
    pub const ID_CONCURRENT_WARNING_MESSAGE_IND: ProtocolIEID = ProtocolIEID(17);
    pub const ID_CONFIGURED_TACINDICATION: ProtocolIEID = ProtocolIEID(272);
    pub const ID_CONNECTION_ESTABLISHMENT_INDICATION: ProcedureCode = ProcedureCode(65);
    pub const ID_CORE_NETWORK_ASSISTANCE_INFORMATION_FOR_INACTIVE: ProtocolIEID = ProtocolIEID(18);
    pub const ID_CRITICALITY_DIAGNOSTICS: ProtocolIEID = ProtocolIEID(19);
    pub const ID_CURRENT_QO_SPARA_SET_INDEX: ProtocolIEID = ProtocolIEID(221);
    pub const ID_DAPSREQUEST_INFO: ProtocolIEID = ProtocolIEID(266);
    pub const ID_DAPSRESPONSE_INFO_LIST: ProtocolIEID = ProtocolIEID(267);
    pub const ID_DL_CP_SECURITY_INFORMATION: ProtocolIEID = ProtocolIEID(212);
    pub const ID_DL_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(128);
    pub const ID_DL_SIGNALLING: ProtocolIEID = ProtocolIEID(408);
    pub const ID_DLDISCARDING: ProtocolIEID = ProtocolIEID(421);
    pub const ID_DLPDUSET_INFORMATION_MARKING_SUPPORT_INDICATION: ProtocolIEID = ProtocolIEID(488);
    pub const ID_DATA_CODING_SCHEME: ProtocolIEID = ProtocolIEID(20);
    pub const ID_DATA_FORWARDING_NOT_POSSIBLE: ProtocolIEID = ProtocolIEID(127);
    pub const ID_DATA_FORWARDING_RESPONSE_ERABLIST: ProtocolIEID = ProtocolIEID(249);
    pub const ID_DEACTIVATE_TRACE: ProcedureCode = ProcedureCode(3);
    pub const ID_DEFAULT_PAGING_DRX: ProtocolIEID = ProtocolIEID(21);
    pub const ID_DIRECT_FORWARDING_PATH_AVAILABILITY: ProtocolIEID = ProtocolIEID(22);
    pub const ID_DISTRIBUTION_RELEASE: ProcedureCode = ProcedureCode(70);
    pub const ID_DISTRIBUTION_SETUP: ProcedureCode = ProcedureCode(69);
    pub const ID_DOWNLINK_NASTRANSPORT: ProcedureCode = ProcedureCode(4);
    pub const ID_DOWNLINK_NON_UEASSOCIATED_NRPPA_TRANSPORT: ProcedureCode = ProcedureCode(5);
    pub const ID_DOWNLINK_RANCONFIGURATION_TRANSFER: ProcedureCode = ProcedureCode(6);
    pub const ID_DOWNLINK_RANEARLY_STATUS_TRANSFER: ProcedureCode = ProcedureCode(63);
    pub const ID_DOWNLINK_RANSTATUS_TRANSFER: ProcedureCode = ProcedureCode(7);
    pub const ID_DOWNLINK_RIMINFORMATION_TRANSFER: ProcedureCode = ProcedureCode(54);
    pub const ID_DOWNLINK_TLCONTAINER: ProtocolIEID = ProtocolIEID(394);
    pub const ID_DOWNLINK_UEASSOCIATED_NRPPA_TRANSPORT: ProcedureCode = ProcedureCode(8);
    pub const ID_ECNMARKINGOR_CONGESTION_INFORMATION_REPORTING_REQUEST: ProtocolIEID =
        ProtocolIEID(425);
    pub const ID_ECNMARKINGOR_CONGESTION_INFORMATION_REPORTING_STATUS: ProtocolIEID =
        ProtocolIEID(426);
    pub const ID_EDT_SESSION: ProtocolIEID = ProtocolIEID(227);
    pub const ID_ENDC_SONCONFIGURATION_TRANSFER_DL: ProtocolIEID = ProtocolIEID(157);
    pub const ID_ENDC_SONCONFIGURATION_TRANSFER_UL: ProtocolIEID = ProtocolIEID(158);
    pub const ID_ERED_CAP_INDICATION: ProtocolIEID = ProtocolIEID(427);
    pub const ID_EUTRA_CGI: ProtocolIEID = ProtocolIEID(25);
    pub const ID_EUTRA_PAGINGE_DRXINFORMATION: ProtocolIEID = ProtocolIEID(223);
    pub const ID_EARLY_MEASUREMENT: ProtocolIEID = ProtocolIEID(360);
    pub const ID_EARLY_STATUS_TRANSFER_TRANSPARENT_CONTAINER: ProtocolIEID = ProtocolIEID(268);
    pub const ID_EMERGENCY_AREA_IDLIST_FOR_RESTART: ProtocolIEID = ProtocolIEID(23);
    pub const ID_EMERGENCY_FALLBACK_INDICATOR: ProtocolIEID = ProtocolIEID(24);
    pub const ID_END_INDICATION: ProtocolIEID = ProtocolIEID(226);
    pub const ID_ENDPOINT_IPADDRESS_AND_PORT: ProtocolIEID = ProtocolIEID(169);
    pub const ID_ENERGY_SAVING_INDICATION: ProtocolIEID = ProtocolIEID(292);
    pub const ID_ENHANCED_COVERAGE_RESTRICTION: ProtocolIEID = ProtocolIEID(205);
    pub const ID_EQUIVALENT_SNPNS_LIST: ProtocolIEID = ProtocolIEID(370);
    pub const ID_ERROR_INDICATION: ProcedureCode = ProcedureCode(9);
    pub const ID_EXCESS_PACKET_DELAY_THRESHOLD_CONFIGURATION: ProtocolIEID = ProtocolIEID(341);
    pub const ID_EXTENDED_AMFNAME: ProtocolIEID = ProtocolIEID(274);
    pub const ID_EXTENDED_CONNECTED_TIME: ProtocolIEID = ProtocolIEID(206);
    pub const ID_EXTENDED_RANNODE_NAME: ProtocolIEID = ProtocolIEID(273);
    pub const ID_EXTENDED_BACKUP_AMFNAME: ProtocolIEID = ProtocolIEID(442);
    pub const ID_EXTENDED_MOBILITY_INFORMATION: ProtocolIEID = ProtocolIEID(366);
    pub const ID_EXTENDED_OLD_AMF: ProtocolIEID = ProtocolIEID(443);
    pub const ID_EXTENDED_PACKET_DELAY_BUDGET: ProtocolIEID = ProtocolIEID(189);
    pub const ID_EXTENDED_RATRESTRICTION_INFORMATION: ProtocolIEID = ProtocolIEID(180);
    pub const ID_EXTENDED_REPORT_INTERVAL_MDT: ProtocolIEID = ProtocolIEID(285);
    pub const ID_EXTENDED_SLICE_SUPPORT_LIST: ProtocolIEID = ProtocolIEID(270);
    pub const ID_EXTENDED_TAISLICE_SUPPORT_LIST: ProtocolIEID = ProtocolIEID(271);
    pub const ID_EXTENDED_UEIDENTITY_INDEX_VALUE: ProtocolIEID = ProtocolIEID(280);
    pub const ID_FIVE_G_PRO_SE_AUTHORIZED: ProtocolIEID = ProtocolIEID(345);
    pub const ID_FIVE_G_PRO_SE_PC5_QO_SPARAMETERS: ProtocolIEID = ProtocolIEID(347);
    pub const ID_FIVE_G_PRO_SE_UEPC5_AGGREGATE_MAXIMUM_BIT_RATE: ProtocolIEID = ProtocolIEID(346);
    pub const ID_FIVE_G_S_TMSI: ProtocolIEID = ProtocolIEID(26);
    pub const ID_FIVE_GCACTION: ProtocolIEID = ProtocolIEID(406);
    pub const ID_FIVE_GPRO_SE_LAYER2_MHINTERMEDIATE_UETO_NETWORK_RELAY: ProtocolIEID =
        ProtocolIEID(480);
    pub const ID_FIVE_GPRO_SE_LAYER2_MHREMOTE: ProtocolIEID = ProtocolIEID(481);
    pub const ID_FIVE_GPRO_SE_LAYER2_MHUETO_NETWORK_RELAY: ProtocolIEID = ProtocolIEID(479);
    pub const ID_FIVE_GPRO_SE_LAYER2_MULTIPATH: ProtocolIEID = ProtocolIEID(379);
    pub const ID_FIVE_GPRO_SE_LAYER2_UETO_UERELAY: ProtocolIEID = ProtocolIEID(380);
    pub const ID_FIVE_GPRO_SE_LAYER2_UETO_UEREMOTE: ProtocolIEID = ProtocolIEID(381);
    pub const ID_FIVE_GPRO_SE_LAYER3_MHUETO_NETWORK_RELAY: ProtocolIEID = ProtocolIEID(482);
    pub const ID_FURTHER_EXTENDED_UEIDENTITY_INDEX_VALUE: ProtocolIEID = ProtocolIEID(478);
    pub const ID_GUAMI: ProtocolIEID = ProtocolIEID(28);
    pub const ID_GUAMILIST: ProtocolIEID = ProtocolIEID(451);
    pub const ID_GUAMITYPE: ProtocolIEID = ProtocolIEID(176);
    pub const ID_GW_CONTEXT_RELEASE_INDICATION: ProtocolIEID = ProtocolIEID(452);
    pub const ID_GEOGRAPHY_BASED_MDT: ProtocolIEID = ProtocolIEID(448);
    pub const ID_GLOBAL_CABLE_ID: ProtocolIEID = ProtocolIEID(275);
    pub const ID_GLOBAL_CABLE_ID_NEW: ProtocolIEID = ProtocolIEID(363);
    pub const ID_GLOBAL_RANNODE_ID: ProtocolIEID = ProtocolIEID(27);
    pub const ID_GLOBAL_TNGF_ID: ProtocolIEID = ProtocolIEID(240);
    pub const ID_GLOBAL_TWIF_ID: ProtocolIEID = ProtocolIEID(241);
    pub const ID_GLOBAL_W_AGF_ID: ProtocolIEID = ProtocolIEID(242);
    pub const ID_HFCNODE_ID_NEW: ProtocolIEID = ProtocolIEID(362);
    pub const ID_HANDOVER_CANCEL: ProcedureCode = ProcedureCode(10);
    pub const ID_HANDOVER_FLAG: ProtocolIEID = ProtocolIEID(143);
    pub const ID_HANDOVER_NOTIFICATION: ProcedureCode = ProcedureCode(11);
    pub const ID_HANDOVER_PREPARATION: ProcedureCode = ProcedureCode(12);
    pub const ID_HANDOVER_RESOURCE_ALLOCATION: ProcedureCode = ProcedureCode(13);
    pub const ID_HANDOVER_SUCCESS: ProcedureCode = ProcedureCode(61);
    pub const ID_HANDOVER_TYPE: ProtocolIEID = ProtocolIEID(29);
    pub const ID_HASHED_UEIDENTITY_INDEX_VALUE: ProtocolIEID = ProtocolIEID(365);
    pub const ID_IAB_AUTHORIZED: ProtocolIEID = ProtocolIEID(199);
    pub const ID_IAB_SUPPORTED: ProtocolIEID = ProtocolIEID(200);
    pub const ID_IABNODE_INDICATION: ProtocolIEID = ProtocolIEID(201);
    pub const ID_IMSVOICE_SUPPORT_INDICATOR: ProtocolIEID = ProtocolIEID(30);
    pub const ID_INCLUDE_BEAM_MEASUREMENTS_INDICATION: ProtocolIEID = ProtocolIEID(340);
    pub const ID_INDEX_TO_RFSP: ProtocolIEID = ProtocolIEID(31);
    pub const ID_INDICATION_OF_BITRATE_ADAPTATION: ProtocolIEID = ProtocolIEID(491);
    pub const ID_INFO_ON_RECOMMENDED_CELLS_AND_RANNODES_FOR_PAGING: ProtocolIEID = ProtocolIEID(32);
    pub const ID_INITIAL_CONTEXT_SETUP: ProcedureCode = ProcedureCode(14);
    pub const ID_INITIAL_UEMESSAGE: ProcedureCode = ProcedureCode(15);
    pub const ID_INTERSYSTEM_MOBILITY_FAILUREFOR_VOICE_FALLBACK: ProtocolIEID = ProtocolIEID(384);
    pub const ID_INTERSYSTEM_RESOURCE_STATUS_UPDATE: ProtocolIEID = ProtocolIEID(293);
    pub const ID_INTERSYSTEM_SONCONFIGURATION_TRANSFER_DL: ProtocolIEID = ProtocolIEID(250);
    pub const ID_INTERSYSTEM_SONCONFIGURATION_TRANSFER_UL: ProtocolIEID = ProtocolIEID(251);
    pub const ID_INTERSYSTEM_SONINFORMATION_REPLY: ProtocolIEID = ProtocolIEID(291);
    pub const ID_INTERSYSTEM_SONINFORMATION_REQUEST: ProtocolIEID = ProtocolIEID(290);
    pub const ID_INVENTORY_FAILURE_TRANSFER: ProtocolIEID = ProtocolIEID(458);
    pub const ID_INVENTORY_REPORT: ProcedureCode = ProcedureCode(83);
    pub const ID_INVENTORY_REPORT_TRANSFER: ProtocolIEID = ProtocolIEID(459);
    pub const ID_INVENTORY_REQUEST: ProcedureCode = ProcedureCode(82);
    pub const ID_INVENTORY_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(456);
    pub const ID_INVENTORY_RESPONSE_TRANSFER: ProtocolIEID = ProtocolIEID(457);
    pub const ID_LPWUSDISABLE_INDICATION: ProtocolIEID = ProtocolIEID(495);
    pub const ID_LPWUSPSASSISTANCE_INFORMATION: ProtocolIEID = ProtocolIEID(477);
    pub const ID_LTE_A2_X_SERVICES_AUTHORIZED: ProtocolIEID = ProtocolIEID(375);
    pub const ID_LTE_A2_X_UE_PC5_AGGREGATE_MAXIMUM_BIT_RATE: ProtocolIEID = ProtocolIEID(377);
    pub const ID_LTEM_INDICATION: ProtocolIEID = ProtocolIEID(225);
    pub const ID_LTEUESIDELINK_AGGREGATE_MAXIMUM_BITRATE: ProtocolIEID = ProtocolIEID(217);
    pub const ID_LTEV2_XSERVICES_AUTHORIZED: ProtocolIEID = ProtocolIEID(215);
    pub const ID_LAST_EUTRAN_PLMNIDENTITY: ProtocolIEID = ProtocolIEID(150);
    pub const ID_LAST_VISITED_PSCELL_LIST: ProtocolIEID = ProtocolIEID(289);
    pub const ID_LOCATION_REPORT: ProcedureCode = ProcedureCode(18);
    pub const ID_LOCATION_REPORTING_ADDITIONAL_INFO: ProtocolIEID = ProtocolIEID(170);
    pub const ID_LOCATION_REPORTING_CONTROL: ProcedureCode = ProcedureCode(16);
    pub const ID_LOCATION_REPORTING_FAILURE_INDICATION: ProcedureCode = ProcedureCode(17);
    pub const ID_LOCATION_REPORTING_REQUEST_TYPE: ProtocolIEID = ProtocolIEID(33);
    pub const ID_M4_REPORT_AMOUNT: ProtocolIEID = ProtocolIEID(336);
    pub const ID_M5_REPORT_AMOUNT: ProtocolIEID = ProtocolIEID(337);
    pub const ID_M6_REPORT_AMOUNT: ProtocolIEID = ProtocolIEID(338);
    pub const ID_M7_REPORT_AMOUNT: ProtocolIEID = ProtocolIEID(339);
    pub const ID_MBS_ACTIVE_SESSION_INFORMATION_SOURCETO_TARGET_LIST: ProtocolIEID =
        ProtocolIEID(323);
    pub const ID_MBS_ACTIVE_SESSION_INFORMATION_TARGETTO_SOURCE_LIST: ProtocolIEID =
        ProtocolIEID(324);
    pub const ID_MBS_AREA_SESSION_ID: ProtocolIEID = ProtocolIEID(295);
    pub const ID_MBS_ASSISTANCE_INFORMATION: ProtocolIEID = ProtocolIEID(416);
    pub const ID_MBS_DISTRIBUTION_RELEASE_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(300);
    pub const ID_MBS_DISTRIBUTION_SETUP_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(301);
    pub const ID_MBS_DISTRIBUTION_SETUP_RESPONSE_TRANSFER: ProtocolIEID = ProtocolIEID(302);
    pub const ID_MBS_DISTRIBUTION_SETUP_UNSUCCESSFUL_TRANSFER: ProtocolIEID = ProtocolIEID(303);
    pub const ID_MBS_INTENDED_SERVICE_AREA_LIST: ProtocolIEID = ProtocolIEID(449);
    pub const ID_MBS_NGUFAILURE_INDICATION: ProtocolIEID = ProtocolIEID(434);
    pub const ID_MBS_QO_SFLOW_TO_RELEASE_LIST: ProtocolIEID = ProtocolIEID(351);
    pub const ID_MBS_QO_SFLOWS_TO_BE_SETUP_LIST: ProtocolIEID = ProtocolIEID(296);
    pub const ID_MBS_QO_SFLOWS_TO_BE_SETUP_MOD_LIST: ProtocolIEID = ProtocolIEID(297);
    pub const ID_MBS_SERVICE_AREA: ProtocolIEID = ProtocolIEID(298);
    pub const ID_MBS_SESSION_FSAIDLIST: ProtocolIEID = ProtocolIEID(357);
    pub const ID_MBS_SESSION_ID: ProtocolIEID = ProtocolIEID(299);
    pub const ID_MBS_SESSION_TNLINFO5_GC: ProtocolIEID = ProtocolIEID(352);
    pub const ID_MBS_SUPPORT_INDICATOR: ProtocolIEID = ProtocolIEID(309);
    pub const ID_MBS_UP_FAILURE_INDICATION: ProtocolIEID = ProtocolIEID(444);
    pub const ID_MBSSESSION_FAILEDTO_SETUP_LIST: ProtocolIEID = ProtocolIEID(310);
    pub const ID_MBSSESSION_FAILEDTO_SETUPOR_MODIFY_LIST: ProtocolIEID = ProtocolIEID(311);
    pub const ID_MBSSESSION_MODIFICATION_FAILURE_TRANSFER: ProtocolIEID = ProtocolIEID(348);
    pub const ID_MBSSESSION_MODIFICATION_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(349);
    pub const ID_MBSSESSION_MODIFICATION_RESPONSE_TRANSFER: ProtocolIEID = ProtocolIEID(350);
    pub const ID_MBSSESSION_RELEASE_RESPONSE_TRANSFER: ProtocolIEID = ProtocolIEID(358);
    pub const ID_MBSSESSION_SETUP_FAILURE_TRANSFER: ProtocolIEID = ProtocolIEID(314);
    pub const ID_MBSSESSION_SETUP_REQUEST_LIST: ProtocolIEID = ProtocolIEID(318);
    pub const ID_MBSSESSION_SETUP_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(315);
    pub const ID_MBSSESSION_SETUP_RESPONSE_LIST: ProtocolIEID = ProtocolIEID(312);
    pub const ID_MBSSESSION_SETUP_RESPONSE_TRANSFER: ProtocolIEID = ProtocolIEID(316);
    pub const ID_MBSSESSION_SETUPOR_MODIFY_REQUEST_LIST: ProtocolIEID = ProtocolIEID(319);
    pub const ID_MBSSESSION_SETUPOR_MODIFY_RESPONSE_LIST: ProtocolIEID = ProtocolIEID(313);
    pub const ID_MBSSESSION_TO_RELEASE_LIST: ProtocolIEID = ProtocolIEID(317);
    pub const ID_MDTCONFIGURATION: ProtocolIEID = ProtocolIEID(255);
    pub const ID_MMSID: ProtocolIEID = ProtocolIEID(490);
    pub const ID_MN_ONLY_MDT_COLLECTION: ProtocolIEID = ProtocolIEID(433);
    pub const ID_MTCOMMUNICATION_HANDLING: ProcedureCode = ProcedureCode(78);
    pub const ID_MANAGEMENT_BASED_MDTPLMNLIST: ProtocolIEID = ProtocolIEID(254);
    pub const ID_MANAGEMENT_BASED_MDTPLMNMODIFICATION_LIST: ProtocolIEID = ProtocolIEID(359);
    pub const ID_MASKED_IMEISV: ProtocolIEID = ProtocolIEID(34);
    pub const ID_MAXIMUM_DATA_BURST_VOLUME: ProtocolIEID = ProtocolIEID(432);
    pub const ID_MAXIMUM_INTEGRITY_PROTECTED_DATA_RATE_DL: ProtocolIEID = ProtocolIEID(151);
    pub const ID_MESSAGE_IDENTIFIER: ProtocolIEID = ProtocolIEID(35);
    pub const ID_MICO_ALL_PLMN: ProtocolIEID = ProtocolIEID(282);
    pub const ID_MOBILE_IAB_AUTHORIZED: ProtocolIEID = ProtocolIEID(400);
    pub const ID_MOBILE_IAB_MTUSER_LOCATION_INFORMATION: ProtocolIEID = ProtocolIEID(401);
    pub const ID_MOBILE_IAB_SUPPORTED: ProtocolIEID = ProtocolIEID(404);
    pub const ID_MOBILE_IABNODE_INDICATION: ProtocolIEID = ProtocolIEID(402);
    pub const ID_MOBILITY_RESTRICTION_LIST: ProtocolIEID = ProtocolIEID(36);
    pub const ID_MONITORING_REQUESTON_AVAILABLE_BITRATE: ProtocolIEID = ProtocolIEID(489);
    pub const ID_MULTICAST_GROUP_PAGING: ProcedureCode = ProcedureCode(74);
    pub const ID_MULTICAST_GROUP_PAGING_AREA_LIST: ProtocolIEID = ProtocolIEID(307);
    pub const ID_MULTICAST_SESSION_ACTIVATION: ProcedureCode = ProcedureCode(71);
    pub const ID_MULTICAST_SESSION_ACTIVATION_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(304);
    pub const ID_MULTICAST_SESSION_DEACTIVATION: ProcedureCode = ProcedureCode(72);
    pub const ID_MULTICAST_SESSION_DEACTIVATION_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(305);
    pub const ID_MULTICAST_SESSION_UPDATE: ProcedureCode = ProcedureCode(73);
    pub const ID_MULTICAST_SESSION_UPDATE_REQUEST_TRANSFER: ProtocolIEID = ProtocolIEID(306);
    pub const ID_N6_JITTER_INFORMATION: ProtocolIEID = ProtocolIEID(424);
    pub const ID_NAS_PDU: ProtocolIEID = ProtocolIEID(38);
    pub const ID_NASC: ProtocolIEID = ProtocolIEID(37);
    pub const ID_NASNON_DELIVERY_INDICATION: ProcedureCode = ProcedureCode(19);
    pub const ID_NASSECURITY_PARAMETERS_FROM_NGRAN: ProtocolIEID = ProtocolIEID(39);
    pub const ID_NB_IO_T_DEFAULT_PAGING_DRX: ProtocolIEID = ProtocolIEID(204);
    pub const ID_NB_IO_T_PAGING_E_DRXINFO: ProtocolIEID = ProtocolIEID(203);
    pub const ID_NB_IO_T_PAGING_DRX: ProtocolIEID = ProtocolIEID(202);
    pub const ID_NB_IO_T_UEPRIORITY: ProtocolIEID = ProtocolIEID(210);
    pub const ID_NGAP_MESSAGE: ProtocolIEID = ProtocolIEID(42);
    pub const ID_NGAPIESUPPORT_INFORMATION_REQUEST_LIST: ProtocolIEID = ProtocolIEID(355);
    pub const ID_NGAPIESUPPORT_INFORMATION_RESPONSE_LIST: ProtocolIEID = ProtocolIEID(356);
    pub const ID_NGRAN_CGI: ProtocolIEID = ProtocolIEID(43);
    pub const ID_NGRAN_TNLASSOCIATION_TO_REMOVE_LIST: ProtocolIEID = ProtocolIEID(167);
    pub const ID_NGRANTRACE_ID: ProtocolIEID = ProtocolIEID(44);
    pub const ID_NGREMOVAL: ProcedureCode = ProcedureCode(81);
    pub const ID_NGRESET: ProcedureCode = ProcedureCode(20);
    pub const ID_NGSETUP: ProcedureCode = ProcedureCode(21);
    pub const ID_NID: ProtocolIEID = ProtocolIEID(263);
    pub const ID_NPN_ACCESS_INFORMATION: ProtocolIEID = ProtocolIEID(259);
    pub const ID_NPN_MOBILITY_INFORMATION: ProtocolIEID = ProtocolIEID(261);
    pub const ID_NPN_PAGING_ASSISTANCE_INFORMATION: ProtocolIEID = ProtocolIEID(260);
    pub const ID_NPN_SUPPORT: ProtocolIEID = ProtocolIEID(258);
    pub const ID_NR_A2_X_SERVICES_AUTHORIZED: ProtocolIEID = ProtocolIEID(374);
    pub const ID_NR_A2_X_UE_PC5_AGGREGATE_MAXIMUM_BIT_RATE: ProtocolIEID = ProtocolIEID(376);
    pub const ID_NR_CGI: ProtocolIEID = ProtocolIEID(45);
    pub const ID_NR_PAGINGE_DRXINFORMATION: ProtocolIEID = ProtocolIEID(332);
    pub const ID_NRNTNTAIINFORMATION: ProtocolIEID = ProtocolIEID(287);
    pub const ID_NRPPA_PDU: ProtocolIEID = ProtocolIEID(46);
    pub const ID_NRUESIDELINK_AGGREGATE_MAXIMUM_BITRATE: ProtocolIEID = ProtocolIEID(218);
    pub const ID_NRV2_XSERVICES_AUTHORIZED: ProtocolIEID = ProtocolIEID(216);
    pub const ID_NETWORK_CONTROLLED_REPEATER_AUTHORIZED: ProtocolIEID = ProtocolIEID(367);
    pub const ID_NETWORK_INSTANCE: ProtocolIEID = ProtocolIEID(129);
    pub const ID_NETWORK_SLICE_AREA_SCOPEOF_MDT: ProtocolIEID = ProtocolIEID(447);
    pub const ID_NEW_AMF_UE_NGAP_ID: ProtocolIEID = ProtocolIEID(40);
    pub const ID_NEW_GUAMI: ProtocolIEID = ProtocolIEID(162);
    pub const ID_NEW_SECURITY_CONTEXT_IND: ProtocolIEID = ProtocolIEID(41);
    pub const ID_NO_PDUSESSION_INDICATION: ProtocolIEID = ProtocolIEID(403);
    pub const ID_NOTIFY_SOURCE_NGRANNODE: ProtocolIEID = ProtocolIEID(269);
    pub const ID_NUMBER_OF_BROADCASTS_REQUESTED: ProtocolIEID = ProtocolIEID(47);
    pub const ID_OLD_AMF: ProtocolIEID = ProtocolIEID(48);
    pub const ID_OLD_ASSOCIATED_QOS_FLOW_LIST_ULENDMARKEREXPECTED: ProtocolIEID = ProtocolIEID(159);
    pub const ID_ONBOARDING_SUPPORT: ProtocolIEID = ProtocolIEID(325);
    pub const ID_OVERLOAD_START: ProcedureCode = ProcedureCode(22);
    pub const ID_OVERLOAD_START_NSSAILIST: ProtocolIEID = ProtocolIEID(49);
    pub const ID_OVERLOAD_STOP: ProcedureCode = ProcedureCode(23);
    pub const ID_PC5_QO_SPARAMETERS: ProtocolIEID = ProtocolIEID(219);
    pub const ID_PDUSESSION_AGGREGATE_MAXIMUM_BIT_RATE: ProtocolIEID = ProtocolIEID(130);
    pub const ID_PDUSESSION_LIST_MTCOMM_HREQ: ProtocolIEID = ProtocolIEID(431);
    pub const ID_PDUSESSION_PAIR_ID: ProtocolIEID = ProtocolIEID(331);
    pub const ID_PDUSESSION_RESOURCE_ADMITTED_LIST: ProtocolIEID = ProtocolIEID(53);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_MODIFY_LIST_MOD_CFM: ProtocolIEID =
        ProtocolIEID(131);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_MODIFY_LIST_MOD_RES: ProtocolIEID = ProtocolIEID(54);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_RESUME_LIST_RESREQ: ProtocolIEID = ProtocolIEID(229);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_RESUME_LIST_RESRES: ProtocolIEID = ProtocolIEID(230);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_CXT_FAIL: ProtocolIEID =
        ProtocolIEID(132);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_CXT_RES: ProtocolIEID = ProtocolIEID(55);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_HOACK: ProtocolIEID = ProtocolIEID(56);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_PSREQ: ProtocolIEID = ProtocolIEID(57);
    pub const ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_SURES: ProtocolIEID = ProtocolIEID(58);
    pub const ID_PDUSESSION_RESOURCE_HANDOVER_LIST: ProtocolIEID = ProtocolIEID(59);
    pub const ID_PDUSESSION_RESOURCE_LIST_CXT_REL_CPL: ProtocolIEID = ProtocolIEID(60);
    pub const ID_PDUSESSION_RESOURCE_LIST_CXT_REL_REQ: ProtocolIEID = ProtocolIEID(133);
    pub const ID_PDUSESSION_RESOURCE_LIST_HORQD: ProtocolIEID = ProtocolIEID(61);
    pub const ID_PDUSESSION_RESOURCE_MODIFY: ProcedureCode = ProcedureCode(26);
    pub const ID_PDUSESSION_RESOURCE_MODIFY_INDICATION: ProcedureCode = ProcedureCode(27);
    pub const ID_PDUSESSION_RESOURCE_MODIFY_LIST_MOD_CFM: ProtocolIEID = ProtocolIEID(62);
    pub const ID_PDUSESSION_RESOURCE_MODIFY_LIST_MOD_IND: ProtocolIEID = ProtocolIEID(63);
    pub const ID_PDUSESSION_RESOURCE_MODIFY_LIST_MOD_REQ: ProtocolIEID = ProtocolIEID(64);
    pub const ID_PDUSESSION_RESOURCE_MODIFY_LIST_MOD_RES: ProtocolIEID = ProtocolIEID(65);
    pub const ID_PDUSESSION_RESOURCE_NOTIFY: ProcedureCode = ProcedureCode(30);
    pub const ID_PDUSESSION_RESOURCE_NOTIFY_LIST: ProtocolIEID = ProtocolIEID(66);
    pub const ID_PDUSESSION_RESOURCE_RELEASE: ProcedureCode = ProcedureCode(28);
    pub const ID_PDUSESSION_RESOURCE_RELEASE_RESPONSE_TRANSFER: ProtocolIEID = ProtocolIEID(145);
    pub const ID_PDUSESSION_RESOURCE_RELEASED_LIST_NOT: ProtocolIEID = ProtocolIEID(67);
    pub const ID_PDUSESSION_RESOURCE_RELEASED_LIST_PSACK: ProtocolIEID = ProtocolIEID(68);
    pub const ID_PDUSESSION_RESOURCE_RELEASED_LIST_PSFAIL: ProtocolIEID = ProtocolIEID(69);
    pub const ID_PDUSESSION_RESOURCE_RELEASED_LIST_REL_RES: ProtocolIEID = ProtocolIEID(70);
    pub const ID_PDUSESSION_RESOURCE_RESUME_LIST_RESREQ: ProtocolIEID = ProtocolIEID(232);
    pub const ID_PDUSESSION_RESOURCE_RESUME_LIST_RESRES: ProtocolIEID = ProtocolIEID(233);
    pub const ID_PDUSESSION_RESOURCE_SECONDARY_RATUSAGE_LIST: ProtocolIEID = ProtocolIEID(142);
    pub const ID_PDUSESSION_RESOURCE_SETUP: ProcedureCode = ProcedureCode(29);
    pub const ID_PDUSESSION_RESOURCE_SETUP_LIST_CXT_REQ: ProtocolIEID = ProtocolIEID(71);
    pub const ID_PDUSESSION_RESOURCE_SETUP_LIST_CXT_RES: ProtocolIEID = ProtocolIEID(72);
    pub const ID_PDUSESSION_RESOURCE_SETUP_LIST_HOREQ: ProtocolIEID = ProtocolIEID(73);
    pub const ID_PDUSESSION_RESOURCE_SETUP_LIST_SUREQ: ProtocolIEID = ProtocolIEID(74);
    pub const ID_PDUSESSION_RESOURCE_SETUP_LIST_SURES: ProtocolIEID = ProtocolIEID(75);
    pub const ID_PDUSESSION_RESOURCE_SUSPEND_LIST_SUSREQ: ProtocolIEID = ProtocolIEID(231);
    pub const ID_PDUSESSION_RESOURCE_SWITCHED_LIST: ProtocolIEID = ProtocolIEID(77);
    pub const ID_PDUSESSION_RESOURCE_TO_BE_SWITCHED_DLLIST: ProtocolIEID = ProtocolIEID(76);
    pub const ID_PDUSESSION_RESOURCE_TO_RELEASE_LIST_HOCMD: ProtocolIEID = ProtocolIEID(78);
    pub const ID_PDUSESSION_RESOURCE_TO_RELEASE_LIST_REL_CMD: ProtocolIEID = ProtocolIEID(79);
    pub const ID_PDUSESSION_TYPE: ProtocolIEID = ProtocolIEID(134);
    pub const ID_PDUSETBASED_HANDLING_INDICATOR: ProtocolIEID = ProtocolIEID(423);
    pub const ID_PDUSET_QO_SPARAMETERS: ProtocolIEID = ProtocolIEID(422);
    pub const ID_PEIPSASSISTANCE_INFORMATION: ProtocolIEID = ProtocolIEID(344);
    pub const ID_PLMNSUPPORT_LIST: ProtocolIEID = ProtocolIEID(80);
    pub const ID_PNI_NPN_AREA_SCOPEOF_MDT: ProtocolIEID = ProtocolIEID(409);
    pub const ID_PNI_NPNBASED_MDT: ProtocolIEID = ProtocolIEID(410);
    pub const ID_PSCELL_INFORMATION: ProtocolIEID = ProtocolIEID(149);
    pub const ID_PWSCANCEL: ProcedureCode = ProcedureCode(32);
    pub const ID_PWSFAILED_CELL_IDLIST: ProtocolIEID = ProtocolIEID(81);
    pub const ID_PWSFAILURE_INDICATION: ProcedureCode = ProcedureCode(33);
    pub const ID_PWSRESTART_INDICATION: ProcedureCode = ProcedureCode(34);
    pub const ID_PAGING: ProcedureCode = ProcedureCode(24);
    pub const ID_PAGING_ASSIS_DATAFOR_CECAPAB_UE: ProtocolIEID = ProtocolIEID(207);
    pub const ID_PAGING_CAUSE: ProtocolIEID = ProtocolIEID(342);
    pub const ID_PAGING_CAUSE_INDICATION_FOR_VOICE_SERVICE: ProtocolIEID = ProtocolIEID(343);
    pub const ID_PAGING_DRX: ProtocolIEID = ProtocolIEID(50);
    pub const ID_PAGING_ORIGIN: ProtocolIEID = ProtocolIEID(51);
    pub const ID_PAGING_POLICY_DIFFERENTIATION: ProtocolIEID = ProtocolIEID(407);
    pub const ID_PAGING_PRIORITY: ProtocolIEID = ProtocolIEID(52);
    pub const ID_PARTIALLY_ALLOWED_NSSAI: ProtocolIEID = ProtocolIEID(414);
    pub const ID_PATH_SWITCH_REQUEST: ProcedureCode = ProcedureCode(25);
    pub const ID_PDU_SESSION_EXPECTED_UEACTIVITY_BEHAVIOUR: ProtocolIEID = ProtocolIEID(281);
    pub const ID_PDU_SET_DELAY_BUDGET_DOWNLINK: ProtocolIEID = ProtocolIEID(484);
    pub const ID_PDU_SET_DELAY_BUDGET_UPLINK: ProtocolIEID = ProtocolIEID(485);
    pub const ID_PDU_SET_ERROR_RATE_DOWNLINK: ProtocolIEID = ProtocolIEID(486);
    pub const ID_PDU_SET_ERROR_RATE_UPLINK: ProtocolIEID = ProtocolIEID(487);
    pub const ID_PRIVACY_INDICATOR: ProtocolIEID = ProtocolIEID(256);
    pub const ID_PRIVATE_MESSAGE: ProcedureCode = ProcedureCode(31);
    pub const ID_QMCCONFIG_INFO: ProtocolIEID = ProtocolIEID(328);
    pub const ID_QMCDEACTIVATION: ProtocolIEID = ProtocolIEID(329);
    pub const ID_QO_ERVQO_EREPORTING_PATHS: ProtocolIEID = ProtocolIEID(438);
    pub const ID_QO_SFLOW_TSCLIST: ProtocolIEID = ProtocolIEID(392);
    pub const ID_QOS_FLOW_ADD_OR_MODIFY_REQUEST_LIST: ProtocolIEID = ProtocolIEID(135);
    pub const ID_QOS_FLOW_ADDITIONAL_INFO_LIST: ProtocolIEID = ProtocolIEID(397);
    pub const ID_QOS_FLOW_FAILED_TO_SETUP_LIST: ProtocolIEID = ProtocolIEID(283);
    pub const ID_QOS_FLOW_FEEDBACK_LIST: ProtocolIEID = ProtocolIEID(278);
    pub const ID_QOS_FLOW_PARAMETERS_LIST: ProtocolIEID = ProtocolIEID(277);
    pub const ID_QOS_FLOW_SETUP_REQUEST_LIST: ProtocolIEID = ProtocolIEID(136);
    pub const ID_QOS_FLOW_TO_RELEASE_LIST: ProtocolIEID = ProtocolIEID(137);
    pub const ID_QOS_MONITORING_REPORTING_FREQUENCY: ProtocolIEID = ProtocolIEID(276);
    pub const ID_QOS_MONITORING_REQUEST: ProtocolIEID = ProtocolIEID(181);
    pub const ID_RAN_AIOT_DEVICE_NGAP_ID: ProtocolIEID = ProtocolIEID(472);
    pub const ID_RAN_TSSREQUEST_TYPE: ProtocolIEID = ProtocolIEID(388);
    pub const ID_RAN_TSSSCOPE: ProtocolIEID = ProtocolIEID(389);
    pub const ID_RAN_UE_NGAP_ID: ProtocolIEID = ProtocolIEID(85);
    pub const ID_RANCPRELOCATION_INDICATION: ProcedureCode = ProcedureCode(57);
    pub const ID_RANCONFIGURATION_UPDATE: ProcedureCode = ProcedureCode(35);
    pub const ID_RANNODE_NAME: ProtocolIEID = ProtocolIEID(82);
    pub const ID_RANPAGING_PRIORITY: ProtocolIEID = ProtocolIEID(83);
    pub const ID_RANPAGING_REQUEST: ProcedureCode = ProcedureCode(79);
    pub const ID_RANSTATUS_TRANSFER_TRANSPARENT_CONTAINER: ProtocolIEID = ProtocolIEID(84);
    pub const ID_RANTIMING_SYNCHRONISATION_STATUS_INFO: ProtocolIEID = ProtocolIEID(387);
    pub const ID_RANFEEDBACKTYPE: ProtocolIEID = ProtocolIEID(391);
    pub const ID_RAT_INFORMATION: ProtocolIEID = ProtocolIEID(179);
    pub const ID_RGLEVEL_WIRELINE_ACCESS_CHARACTERISTICS: ProtocolIEID = ProtocolIEID(238);
    pub const ID_RIMINFORMATION_TRANSFER: ProtocolIEID = ProtocolIEID(175);
    pub const ID_RRC_RESUME_CAUSE: ProtocolIEID = ProtocolIEID(237);
    pub const ID_RRCESTABLISHMENT_CAUSE: ProtocolIEID = ProtocolIEID(90);
    pub const ID_RRCINACTIVE_TRANSITION_REPORT: ProcedureCode = ProcedureCode(37);
    pub const ID_RRCINACTIVE_TRANSITION_REPORT_REQUEST: ProtocolIEID = ProtocolIEID(91);
    pub const ID_RRCSTATE: ProtocolIEID = ProtocolIEID(92);
    pub const ID_RED_CAP_INDICATION: ProtocolIEID = ProtocolIEID(333);
    pub const ID_REDIRECTION_VOICE_FALLBACK: ProtocolIEID = ProtocolIEID(146);
    pub const ID_REDUNDANT_COMMON_NETWORK_INSTANCE: ProtocolIEID = ProtocolIEID(190);
    pub const ID_REDUNDANT_DL_NGU_TNLINFORMATION_REUSED: ProtocolIEID = ProtocolIEID(191);
    pub const ID_REDUNDANT_DL_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(192);
    pub const ID_REDUNDANT_DLQOS_FLOW_PER_TNLINFORMATION: ProtocolIEID = ProtocolIEID(193);
    pub const ID_REDUNDANT_PDUSESSION_INFORMATION: ProtocolIEID = ProtocolIEID(197);
    pub const ID_REDUNDANT_QOS_FLOW_INDICATOR: ProtocolIEID = ProtocolIEID(194);
    pub const ID_REDUNDANT_UL_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(195);
    pub const ID_RELATIVE_AMFCAPACITY: ProtocolIEID = ProtocolIEID(86);
    pub const ID_REPETITION_PERIOD: ProtocolIEID = ProtocolIEID(87);
    pub const ID_REQUESTED_NSSAI: ProtocolIEID = ProtocolIEID(454);
    pub const ID_REQUESTED_TNLINFO: ProtocolIEID = ProtocolIEID(445);
    pub const ID_REROUTE_NASREQUEST: ProcedureCode = ProcedureCode(36);
    pub const ID_RESET_TYPE: ProtocolIEID = ProtocolIEID(88);
    pub const ID_RETRIEVE_UEINFORMATION: ProcedureCode = ProcedureCode(55);
    pub const ID_ROUTING_ID: ProtocolIEID = ProtocolIEID(89);
    pub const ID_S_NSSAI: ProtocolIEID = ProtocolIEID(148);
    pub const ID_SCGACTIVATION_TIME: ProtocolIEID = ProtocolIEID(492);
    pub const ID_SCTP_TLAS: ProtocolIEID = ProtocolIEID(173);
    pub const ID_SLPOSITIONING_RANGING_SERVICE_INFO: ProtocolIEID = ProtocolIEID(430);
    pub const ID_SNPN_BASED_MDT: ProtocolIEID = ProtocolIEID(413);
    pub const ID_SNPN_CELL_BASED_MDT: ProtocolIEID = ProtocolIEID(411);
    pub const ID_SNPN_TAIBASED_MDT: ProtocolIEID = ProtocolIEID(412);
    pub const ID_SONCONFIGURATION_TRANSFER_DL: ProtocolIEID = ProtocolIEID(98);
    pub const ID_SONCONFIGURATION_TRANSFER_UL: ProtocolIEID = ProtocolIEID(99);
    pub const ID_SONINFORMATION_REPORT: ProtocolIEID = ProtocolIEID(252);
    pub const ID_SRVCCOPERATION_POSSIBLE: ProtocolIEID = ProtocolIEID(177);
    pub const ID_SECONDARY_RATDATA_USAGE_REPORT: ProcedureCode = ProcedureCode(52);
    pub const ID_SECONDARY_RATUSAGE_INFORMATION: ProtocolIEID = ProtocolIEID(144);
    pub const ID_SECURITY_CONTEXT: ProtocolIEID = ProtocolIEID(93);
    pub const ID_SECURITY_INDICATION: ProtocolIEID = ProtocolIEID(138);
    pub const ID_SECURITY_KEY: ProtocolIEID = ProtocolIEID(94);
    pub const ID_SECURITY_RESULT: ProtocolIEID = ProtocolIEID(156);
    pub const ID_SELECTED_TARGET_SNPN_IDENTITY: ProtocolIEID = ProtocolIEID(369);
    pub const ID_SELECTED_NID: ProtocolIEID = ProtocolIEID(371);
    pub const ID_SELECTED_PLMNIDENTITY: ProtocolIEID = ProtocolIEID(174);
    pub const ID_SERIAL_NUMBER: ProtocolIEID = ProtocolIEID(95);
    pub const ID_SERVED_GUAMILIST: ProtocolIEID = ProtocolIEID(96);
    pub const ID_SG_NB_UE_X2_AP_ID: ProtocolIEID = ProtocolIEID(182);
    pub const ID_SLICE_SUPPORT_LIST: ProtocolIEID = ProtocolIEID(97);
    pub const ID_SOURCE_AMF_GUAMI: ProtocolIEID = ProtocolIEID(453);
    pub const ID_SOURCE_AMF_UE_NGAP_ID: ProtocolIEID = ProtocolIEID(100);
    pub const ID_SOURCE_NODE_ID: ProtocolIEID = ProtocolIEID(286);
    pub const ID_SOURCE_NODE_TNLADDR_INFO: ProtocolIEID = ProtocolIEID(354);
    pub const ID_SOURCE_SN_TO_TARGET_SN_QMCINFO: ProtocolIEID = ProtocolIEID(437);
    pub const ID_SOURCE_TNLADDR_INFO: ProtocolIEID = ProtocolIEID(284);
    pub const ID_SOURCE_TO_TARGET_AMFINFORMATION_REROUTE: ProtocolIEID = ProtocolIEID(171);
    pub const ID_SOURCE_TO_TARGET_TRANSPARENT_CONTAINER: ProtocolIEID = ProtocolIEID(101);
    pub const ID_SUCCESSFUL_HANDOVER_REPORT_LIST: ProtocolIEID = ProtocolIEID(294);
    pub const ID_SUCCESSFUL_PSCELL_CHANGE_REPORT_LIST: ProtocolIEID = ProtocolIEID(383);
    pub const ID_SUPPORTED_TALIST: ProtocolIEID = ProtocolIEID(102);
    pub const ID_SUPPORTED_UETYPE_LIST: ProtocolIEID = ProtocolIEID(372);
    pub const ID_SURVIVAL_TIME: ProtocolIEID = ProtocolIEID(327);
    pub const ID_SUSPEND_REQUEST_INDICATION: ProtocolIEID = ProtocolIEID(235);
    pub const ID_SUSPEND_RESPONSE_INDICATION: ProtocolIEID = ProtocolIEID(236);
    pub const ID_TAI: ProtocolIEID = ProtocolIEID(213);
    pub const ID_TAILIST_FOR_PAGING: ProtocolIEID = ProtocolIEID(103);
    pub const ID_TAILIST_FOR_RESTART: ProtocolIEID = ProtocolIEID(104);
    pub const ID_TAIMBSSUPPORT_LIST: ProtocolIEID = ProtocolIEID(441);
    pub const ID_TAINSAGSUPPORT_LIST: ProtocolIEID = ProtocolIEID(353);
    pub const ID_TNGFIDENTITY_INFORMATION: ProtocolIEID = ProtocolIEID(246);
    pub const ID_TNLASSOCIATION_TRANSPORT_LAYER_ADDRESS_NGRAN: ProtocolIEID = ProtocolIEID(168);
    pub const ID_TSCTRAFFIC_CHARACTERISTICS: ProtocolIEID = ProtocolIEID(196);
    pub const ID_TSCTRAFFIC_CHARACTERISTICS_FEEDBACK: ProtocolIEID = ProtocolIEID(393);
    pub const ID_TWIFIDENTITY_INFORMATION: ProtocolIEID = ProtocolIEID(247);
    pub const ID_TARGET_RAN_NODE_ID: ProtocolIEID = ProtocolIEID(455);
    pub const ID_TARGET_CELL_CRNTI: ProtocolIEID = ProtocolIEID(385);
    pub const ID_TARGET_HOME_ENB_ID: ProtocolIEID = ProtocolIEID(364);
    pub const ID_TARGET_ID: ProtocolIEID = ProtocolIEID(105);
    pub const ID_TARGET_NSSAIINFORMATION: ProtocolIEID = ProtocolIEID(334);
    pub const ID_TARGET_RNC_ID: ProtocolIEID = ProtocolIEID(178);
    pub const ID_TARGET_TO_SOURCE_TRANSPARENT_CONTAINER: ProtocolIEID = ProtocolIEID(106);
    pub const ID_TARGETTO_SOURCE_FAILURE_TRANSPARENT_CONTAINER: ProtocolIEID = ProtocolIEID(262);
    pub const ID_TIME_BASED_HANDOVER_INFORMATION: ProtocolIEID = ProtocolIEID(420);
    pub const ID_TIME_SINCE_FAILURE: ProtocolIEID = ProtocolIEID(386);
    pub const ID_TIME_SYNC_ASSISTANCE_INFO: ProtocolIEID = ProtocolIEID(326);
    pub const ID_TIME_TO_WAIT: ProtocolIEID = ProtocolIEID(107);
    pub const ID_TIMING_SYNCHRONISATION_STATUS: ProcedureCode = ProcedureCode(76);
    pub const ID_TIMING_SYNCHRONISATION_STATUS_REPORT: ProcedureCode = ProcedureCode(77);
    pub const ID_TRACE_ACTIVATION: ProtocolIEID = ProtocolIEID(108);
    pub const ID_TRACE_COLLECTION_ENTITY_IPADDRESS: ProtocolIEID = ProtocolIEID(109);
    pub const ID_TRACE_COLLECTION_ENTITY_URI: ProtocolIEID = ProtocolIEID(257);
    pub const ID_TRACE_FAILURE_INDICATION: ProcedureCode = ProcedureCode(38);
    pub const ID_TRACE_START: ProcedureCode = ProcedureCode(39);
    pub const ID_UE_DIFFERENTIATION_INFO: ProtocolIEID = ProtocolIEID(209);
    pub const ID_UE_NGAP_IDS: ProtocolIEID = ProtocolIEID(114);
    pub const ID_UE_UP_CIO_T_SUPPORT: ProtocolIEID = ProtocolIEID(234);
    pub const ID_UE_ASSOCIATED_LOGICAL_NG_CONNECTION_LIST: ProtocolIEID = ProtocolIEID(111);
    pub const ID_UEAGGREGATE_MAXIMUM_BIT_RATE: ProtocolIEID = ProtocolIEID(110);
    pub const ID_UECAPABILITY_INFO_REQUEST: ProtocolIEID = ProtocolIEID(228);
    pub const ID_UECONTEXT_MODIFICATION: ProcedureCode = ProcedureCode(40);
    pub const ID_UECONTEXT_REFERENCE_AT_SOURCE: ProtocolIEID = ProtocolIEID(288);
    pub const ID_UECONTEXT_RELEASE: ProcedureCode = ProcedureCode(41);
    pub const ID_UECONTEXT_RELEASE_REQUEST: ProcedureCode = ProcedureCode(42);
    pub const ID_UECONTEXT_REQUEST: ProtocolIEID = ProtocolIEID(112);
    pub const ID_UECONTEXT_RESUME: ProcedureCode = ProcedureCode(58);
    pub const ID_UECONTEXT_SUSPEND: ProcedureCode = ProcedureCode(59);
    pub const ID_UEHISTORY_INFORMATION_FROM_THE_UE: ProtocolIEID = ProtocolIEID(253);
    pub const ID_UEINFORMATION_TRANSFER: ProcedureCode = ProcedureCode(56);
    pub const ID_UEPAGING_IDENTITY: ProtocolIEID = ProtocolIEID(115);
    pub const ID_UEPRESENCE_IN_AREA_OF_INTEREST_LIST: ProtocolIEID = ProtocolIEID(116);
    pub const ID_UERADIO_CAPABILITY: ProtocolIEID = ProtocolIEID(117);
    pub const ID_UERADIO_CAPABILITY_EUTRA_FORMAT: ProtocolIEID = ProtocolIEID(265);
    pub const ID_UERADIO_CAPABILITY_CHECK: ProcedureCode = ProcedureCode(43);
    pub const ID_UERADIO_CAPABILITY_FOR_PAGING: ProtocolIEID = ProtocolIEID(118);
    pub const ID_UERADIO_CAPABILITY_FOR_PAGING_OF_NB_IO_T: ProtocolIEID = ProtocolIEID(214);
    pub const ID_UERADIO_CAPABILITY_ID: ProtocolIEID = ProtocolIEID(264);
    pub const ID_UERADIO_CAPABILITY_IDMAPPING: ProcedureCode = ProcedureCode(60);
    pub const ID_UERADIO_CAPABILITY_INFO_INDICATION: ProcedureCode = ProcedureCode(44);
    pub const ID_UERETENTION_INFORMATION: ProtocolIEID = ProtocolIEID(147);
    pub const ID_UESECURITY_CAPABILITIES: ProtocolIEID = ProtocolIEID(119);
    pub const ID_UESLICE_MAXIMUM_BIT_RATE_LIST: ProtocolIEID = ProtocolIEID(335);
    pub const ID_UETNLABINDING_RELEASE: ProcedureCode = ProcedureCode(45);
    pub const ID_UL_CP_SECURITY_INFORMATION: ProtocolIEID = ProtocolIEID(211);
    pub const ID_UL_NGU_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(139);
    pub const ID_UL_NGU_UP_TNLMODIFY_LIST: ProtocolIEID = ProtocolIEID(140);
    pub const ID_ULFORWARDING: ProtocolIEID = ProtocolIEID(163);
    pub const ID_ULFORWARDING_UP_TNLINFORMATION: ProtocolIEID = ProtocolIEID(164);
    pub const ID_UNAVAILABLE_GUAMILIST: ProtocolIEID = ProtocolIEID(120);
    pub const ID_UPLINK_NASTRANSPORT: ProcedureCode = ProcedureCode(46);
    pub const ID_UPLINK_NON_UEASSOCIATED_NRPPA_TRANSPORT: ProcedureCode = ProcedureCode(47);
    pub const ID_UPLINK_RANCONFIGURATION_TRANSFER: ProcedureCode = ProcedureCode(48);
    pub const ID_UPLINK_RANEARLY_STATUS_TRANSFER: ProcedureCode = ProcedureCode(62);
    pub const ID_UPLINK_RANSTATUS_TRANSFER: ProcedureCode = ProcedureCode(49);
    pub const ID_UPLINK_RIMINFORMATION_TRANSFER: ProcedureCode = ProcedureCode(53);
    pub const ID_UPLINK_TLCONTAINER: ProtocolIEID = ProtocolIEID(395);
    pub const ID_UPLINK_UEASSOCIATED_NRPPA_TRANSPORT: ProcedureCode = ProcedureCode(50);
    pub const ID_USED_RSNINFORMATION: ProtocolIEID = ProtocolIEID(198);
    pub const ID_USER_LOCATION_INFORMATION: ProtocolIEID = ProtocolIEID(121);
    pub const ID_USER_LOCATION_INFORMATION_N3_IWF_WITHOUT_PORT_NUMBER: ProtocolIEID =
        ProtocolIEID(439);
    pub const ID_USER_LOCATION_INFORMATION_TNGF: ProtocolIEID = ProtocolIEID(244);
    pub const ID_USER_LOCATION_INFORMATION_TWIF: ProtocolIEID = ProtocolIEID(248);
    pub const ID_USER_LOCATION_INFORMATION_W_AGF: ProtocolIEID = ProtocolIEID(243);
    pub const ID_USER_PLANE_ERROR_INDICATOR: ProtocolIEID = ProtocolIEID(429);
    pub const ID_USER_PLANE_FAILURE_INDICATION: ProtocolIEID = ProtocolIEID(435);
    pub const ID_USER_PLANE_FAILURE_INDICATION_REPORT: ProtocolIEID = ProtocolIEID(436);
    pub const ID_W_AGFIDENTITY_INFORMATION: ProtocolIEID = ProtocolIEID(239);
    pub const ID_WUS_ASSISTANCE_INFORMATION: ProtocolIEID = ProtocolIEID(208);
    pub const ID_WARNING_AREA_COORDINATES: ProtocolIEID = ProtocolIEID(141);
    pub const ID_WARNING_AREA_LIST: ProtocolIEID = ProtocolIEID(122);
    pub const ID_WARNING_MESSAGE_CONTENTS: ProtocolIEID = ProtocolIEID(123);
    pub const ID_WARNING_SECURITY_INFO: ProtocolIEID = ProtocolIEID(124);
    pub const ID_WARNING_TYPE: ProtocolIEID = ProtocolIEID(125);
    pub const ID_WRITE_REPLACE_WARNING: ProcedureCode = ProcedureCode(51);
    pub const ID_XR_DEVICE_WITH2_RX: ProtocolIEID = ProtocolIEID(428);
    pub static MAX_NRARFCN: LazyLock<Integer> = LazyLock::new(|| Integer::from(3279165i128));
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Extension constants"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    pub static MAX_PRIVATE_IES: LazyLock<Integer> = LazyLock::new(|| Integer::from(65535i128));
    pub static MAX_PROTOCOL_EXTENSIONS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(65535i128));
    pub static MAX_PROTOCOL_IES: LazyLock<Integer> = LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_AIO_TAREAS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Lists"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    pub static MAXNOOF_ALLOWED_AREAS: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_ALLOWED_CAGSPER_PLMN: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_ALLOWED_S_NSSAIS: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_AO_I: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_AO_IMINUS_ONE: LazyLock<Integer> = LazyLock::new(|| Integer::from(63i128));
    pub static MAXNOOF_AREA_NTN: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_BPLMNS: LazyLock<Integer> = LazyLock::new(|| Integer::from(12i128));
    pub static MAXNOOF_BLUETOOTH_NAME: LazyLock<Integer> = LazyLock::new(|| Integer::from(4i128));
    pub static MAXNOOF_CAGSPER_CELL: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_CAGFOR_MDT: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_CANDIDATE_CELLS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_CANDIDATE_RELAY_UES: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_CELL_IDFOR_MDT: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_CELL_IDFOR_QMC: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_CELL_IDFOR_WARNING: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_CELLIN_AO_I: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_CELLIN_EAI: LazyLock<Integer> = LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_CELLIN_TAI: LazyLock<Integer> = LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_CELLS_TSS: LazyLock<Integer> = LazyLock::new(|| Integer::from(16384i128));
    pub static MAXNOOF_CELLS_UEMOVING_TRAJECTORY: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_CELLSFOR_MBS: LazyLock<Integer> = LazyLock::new(|| Integer::from(8192i128));
    pub static MAXNOOF_CELLSIN_NGRANNODE: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(16384i128));
    pub static MAXNOOF_CELLSIN_UEHISTORY_INFO: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_CELLSING_NB: LazyLock<Integer> = LazyLock::new(|| Integer::from(16384i128));
    pub static MAXNOOF_CELLSINNGE_NB: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_DRBS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_DEVICES: LazyLock<Integer> = LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_E_RABS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_EAIFOR_RESTART: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_EPLMNS: LazyLock<Integer> = LazyLock::new(|| Integer::from(15i128));
    pub static MAXNOOF_EPLMNS_PLUS_ONE: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_ESNPNS: LazyLock<Integer> = LazyLock::new(|| Integer::from(15i128));
    pub static MAXNOOF_EMERGENCY_AREA_ID: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_ERRORS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_EXT_SLICE_ITEMS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_FLIGHT_INFO_REPORT_CONTROL: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_FORB_TACS: LazyLock<Integer> = LazyLock::new(|| Integer::from(4096i128));
    pub static MAXNOOF_FREQFOR_MDT: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_GUAMIS: LazyLock<Integer> = LazyLock::new(|| Integer::from(1024i128));
    pub static MAXNOOF_INTENDED_AREASFOR_MBS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(65536i128));
    pub static MAXNOOF_MBSAREA_SESSION_IDS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_MBSFSAS: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_MBSQO_SFLOWS: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_MBSSERVICE_AREA_INFORMATION: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_MBSSESSIONS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_MBSSESSIONSOF_UE: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_MDTPLMNS: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_MDTSNPNS: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_MRBS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_MULTI_CONNECTIVITY: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(4i128));
    pub static MAXNOOF_MULTI_CONNECTIVITY_MINUS_ONE: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(3i128));
    pub static MAXNOOF_NGAPIESUPPORT_INFO: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_NGCONNECTIONS_TO_RESET: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(65536i128));
    pub static MAXNOOF_NRCELL_BANDS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_NSAGS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_NEIGH_PCIFOR_MDT: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_PC5_QO_SFLOWS: LazyLock<Integer> = LazyLock::new(|| Integer::from(2048i128));
    pub static MAXNOOF_PDUSESSIONS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_PLMNFOR_QMC: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_PLMNS: LazyLock<Integer> = LazyLock::new(|| Integer::from(12i128));
    pub static MAXNOOF_PSCELLS_PER_PRIMARY_CELLIN_UEHISTORY_INFO: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_PAGING_AREAS: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_PARTIALLY_ALLOWED_S_NSSAIS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_PERIODICITIES: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_QOS_FLOWS: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_QOS_PARA_SETS: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_RANNODEIN_AO_I: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_RSPPQO_SFLOWS: LazyLock<Integer> = LazyLock::new(|| Integer::from(2048i128));
    pub static MAXNOOF_READERS: LazyLock<Integer> = LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_RECOMMENDED_CELLS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_RECOMMENDED_RANNODES: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_REPORTED_CELLS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_REQUESTED_SNSSAIS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_SNSSAIFOR_QMC: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_SENSOR_NAME: LazyLock<Integer> = LazyLock::new(|| Integer::from(3i128));
    pub static MAXNOOF_SERVED_GUAMIS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_SLICE_ITEMS: LazyLock<Integer> = LazyLock::new(|| Integer::from(1024i128));
    pub static MAXNOOF_SLICE_ITEMSFOR_MDT: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(1024i128));
    pub static MAXNOOF_SUCCESSFUL_HOREPORTS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_SUCCESSFUL_PSCELL_CHANGE_REPORTS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(64i128));
    pub static MAXNOOF_SUPPORTED_TAIFOR_MBS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_TACS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAXNOOF_TACSIN_NTN: LazyLock<Integer> = LazyLock::new(|| Integer::from(12i128));
    pub static MAXNOOF_TAIFOR_INACTIVE: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_TAIFOR_MBS: LazyLock<Integer> = LazyLock::new(|| Integer::from(1024i128));
    pub static MAXNOOF_TAIFOR_PAGING: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_TAIFOR_RESTART: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(2048i128));
    pub static MAXNOOF_TAIFOR_WARNING: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(65535i128));
    pub static MAXNOOF_TAIIN_AO_I: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_TAFOR_MDT: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_TAFOR_QMC: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_TNLASSOCIATIONS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAXNOOF_TARGET_S_NSSAIS: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_THRESHOLDS: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_THRESHOLDS_FOR_EXCESS_PACKET_DELAY: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(255i128));
    pub static MAXNOOF_TIME_PERIODS: LazyLock<Integer> = LazyLock::new(|| Integer::from(2i128));
    pub static MAXNOOF_UEAPP_LAYER_MEAS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_UETYPES: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAXNOOF_UESFOR_PAGING: LazyLock<Integer> = LazyLock::new(|| Integer::from(4096i128));
    pub static MAXNOOF_WLANNAME: LazyLock<Integer> = LazyLock::new(|| Integer::from(4i128));
    pub static MAXNOOF_XN_EXT_TLAS: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_XN_GTP_TLAS: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAXNOOF_XN_TLAS: LazyLock<Integer> = LazyLock::new(|| Integer::from(2i128));
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod ngap_containers {
    extern crate alloc;
    use super::ngap_common_data_types::{
        Criticality, Presence, PrivateIEID, ProtocolExtensionID, ProtocolIEID,
    };
    use super::ngap_constants::{MAX_PRIVATE_IES, MAX_PROTOCOL_EXTENSIONS, MAX_PROTOCOL_IES};
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    #[doc = " `ProtocolIE-Field`: an IE of a protocol IE container, and a `ProtocolIE-SingleContainer`."]
    #[doc = " The object set of a container does not show in its type: `value` is an open type."]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "ProtocolIE-Field")]
    pub struct ProtocolIEField {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        pub value: Any,
    }
    #[doc = " `ProtocolIE-Container`: the IEs of a message."]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"), identifier = "ProtocolIE-Container")]
    pub struct ProtocolIEContainer(pub SequenceOf<ProtocolIEField>);
    #[doc = " `ProtocolExtensionField`: an IE of a protocol extension container."]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "ProtocolExtensionField")]
    pub struct ProtocolExtensionField {
        pub id: ProtocolExtensionID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    #[doc = " `ProtocolExtensionContainer`: the `iE-Extensions` of a type."]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "ProtocolExtensionContainer")]
    pub struct ProtocolExtensionContainer(pub SequenceOf<ProtocolExtensionField>);
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod ngap_ies {
    extern crate alloc;
    use super::ngap_common_data_types::{
        Criticality, ProcedureCode, ProtocolIEID, TriggeringMessage,
    };
    use super::ngap_constants::{
        ID_ADDITIONAL_CANCELLEDLOCATION_REPORTING_REFERENCE_IDLIST,
        ID_ADDITIONAL_DLFORWARDING_UPTNLINFORMATION, ID_ADDITIONAL_DLQOS_FLOW_PER_TNLINFORMATION,
        ID_ADDITIONAL_DLUPTNLINFORMATION_FOR_HOLIST, ID_ADDITIONAL_NGU_UP_TNLINFORMATION,
        ID_ADDITIONAL_REDUNDANT_DL_NGU_UP_TNLINFORMATION,
        ID_ADDITIONAL_REDUNDANT_DLQOS_FLOW_PER_TNLINFORMATION,
        ID_ADDITIONAL_REDUNDANT_NGU_UP_TNLINFORMATION,
        ID_ADDITIONAL_REDUNDANT_UL_NGU_UP_TNLINFORMATION, ID_ADDITIONAL_UL_NGU_UP_TNLINFORMATION,
        ID_ADDITIONAL_ULFORWARDING_UPTNLINFORMATION, ID_ADDITIONAL_ULI,
        ID_AERIAL_UE_FLIGHT_INFORMATION_REPORTING,
        ID_AERIAL_UE_FLIGHT_INFORMATION_REPORTING_CONTROL_LIST,
        ID_AIO_T_COMMAND_ASSISTANCE_INFORMATION, ID_AIO_T_CORRELATION_IDENTIFIER,
        ID_AIO_T_DEVICE_IDENTIFICATION_REQUESTED, ID_AIO_T_FOLLOWON_COMMAND_INDICATION,
        ID_AIO_T_INVENTORY_ASSISTANCE_INFORMATION, ID_AIO_T_NASPDU,
        ID_AIO_T_REQUESTED_SERVICE_AREA_INFORMATION, ID_AIO_T_SECURITY_INFO, ID_AIOTFIDENTIFIER,
        ID_ALTERNATIVE_QO_SPARA_SET_LIST, ID_ANPACKET_DELAY_BUDGET_UL,
        ID_ASSISTANCE_INFORMATION_QO_E_MEAS, ID_BEAM_MEASUREMENTS_REPORT_CONFIGURATION,
        ID_BURST_ARRIVAL_TIME_DOWNLINK, ID_CANDIDATE_RELAY_UEINFORMATION_LIST, ID_CAUSE,
        ID_CLOCK_QUALITY_REPORTING_CONTROL_INFO, ID_CN_MT_COMMUNICATION_HANDLING,
        ID_CNPACKET_DELAY_BUDGET_DL, ID_CNPACKET_DELAY_BUDGET_UL,
        ID_CNTYPE_RESTRICTIONS_FOR_EQUIVALENT, ID_CNTYPE_RESTRICTIONS_FOR_SERVING,
        ID_COMM_SERVICE_TYPE, ID_COMMON_NETWORK_INSTANCE, ID_CONFIGURED_TACINDICATION,
        ID_CURRENT_QO_SPARA_SET_INDEX, ID_DAPSREQUEST_INFO, ID_DAPSRESPONSE_INFO_LIST,
        ID_DATA_FORWARDING_NOT_POSSIBLE, ID_DATA_FORWARDING_RESPONSE_ERABLIST,
        ID_DIRECT_FORWARDING_PATH_AVAILABILITY, ID_DL_NGU_UP_TNLINFORMATION, ID_DLDISCARDING,
        ID_DLPDUSET_INFORMATION_MARKING_SUPPORT_INDICATION, ID_DOWNLINK_TLCONTAINER,
        ID_EARLY_MEASUREMENT, ID_ECNMARKINGOR_CONGESTION_INFORMATION_REPORTING_REQUEST,
        ID_ECNMARKINGOR_CONGESTION_INFORMATION_REPORTING_STATUS, ID_ENDPOINT_IPADDRESS_AND_PORT,
        ID_ENERGY_SAVING_INDICATION, ID_EQUIVALENT_SNPNS_LIST, ID_EUTRA_PAGINGE_DRXINFORMATION,
        ID_EXCESS_PACKET_DELAY_THRESHOLD_CONFIGURATION, ID_EXTENDED_BACKUP_AMFNAME,
        ID_EXTENDED_MOBILITY_INFORMATION, ID_EXTENDED_PACKET_DELAY_BUDGET,
        ID_EXTENDED_RATRESTRICTION_INFORMATION, ID_EXTENDED_REPORT_INTERVAL_MDT,
        ID_EXTENDED_SLICE_SUPPORT_LIST, ID_EXTENDED_TAISLICE_SUPPORT_LIST,
        ID_EXTENDED_UEIDENTITY_INDEX_VALUE,
        ID_FIVE_GPRO_SE_LAYER2_MHINTERMEDIATE_UETO_NETWORK_RELAY, ID_FIVE_GPRO_SE_LAYER2_MHREMOTE,
        ID_FIVE_GPRO_SE_LAYER2_MHUETO_NETWORK_RELAY, ID_FIVE_GPRO_SE_LAYER2_MULTIPATH,
        ID_FIVE_GPRO_SE_LAYER2_UETO_UERELAY, ID_FIVE_GPRO_SE_LAYER2_UETO_UEREMOTE,
        ID_FIVE_GPRO_SE_LAYER3_MHUETO_NETWORK_RELAY, ID_FURTHER_EXTENDED_UEIDENTITY_INDEX_VALUE,
        ID_GEOGRAPHY_BASED_MDT, ID_GLOBAL_CABLE_ID, ID_GLOBAL_CABLE_ID_NEW, ID_GLOBAL_RANNODE_ID,
        ID_GLOBAL_TNGF_ID, ID_GLOBAL_TWIF_ID, ID_GLOBAL_W_AGF_ID, ID_GUAMITYPE,
        ID_HASHED_UEIDENTITY_INDEX_VALUE, ID_HFCNODE_ID_NEW,
        ID_INCLUDE_BEAM_MEASUREMENTS_INDICATION, ID_INDICATION_OF_BITRATE_ADAPTATION,
        ID_INTERSYSTEM_MOBILITY_FAILUREFOR_VOICE_FALLBACK, ID_INTERSYSTEM_RESOURCE_STATUS_UPDATE,
        ID_INTERSYSTEM_SONINFORMATION_REPLY, ID_INTERSYSTEM_SONINFORMATION_REQUEST,
        ID_LAST_EUTRAN_PLMNIDENTITY, ID_LAST_VISITED_PSCELL_LIST,
        ID_LOCATION_REPORTING_ADDITIONAL_INFO, ID_LPWUSDISABLE_INDICATION,
        ID_LPWUSPSASSISTANCE_INFORMATION, ID_M4_REPORT_AMOUNT, ID_M5_REPORT_AMOUNT,
        ID_M6_REPORT_AMOUNT, ID_M7_REPORT_AMOUNT, ID_MAXIMUM_DATA_BURST_VOLUME,
        ID_MAXIMUM_INTEGRITY_PROTECTED_DATA_RATE_DL,
        ID_MBS_ACTIVE_SESSION_INFORMATION_SOURCETO_TARGET_LIST,
        ID_MBS_ACTIVE_SESSION_INFORMATION_TARGETTO_SOURCE_LIST, ID_MBS_AREA_SESSION_ID,
        ID_MBS_ASSISTANCE_INFORMATION, ID_MBS_INTENDED_SERVICE_AREA_LIST,
        ID_MBS_NGUFAILURE_INDICATION, ID_MBS_QO_SFLOW_TO_RELEASE_LIST,
        ID_MBS_QO_SFLOWS_TO_BE_SETUP_LIST, ID_MBS_QO_SFLOWS_TO_BE_SETUP_MOD_LIST,
        ID_MBS_SERVICE_AREA, ID_MBS_SESSION_FSAIDLIST, ID_MBS_SESSION_ID,
        ID_MBS_SESSION_TNLINFO5_GC, ID_MBS_SUPPORT_INDICATOR, ID_MBS_UP_FAILURE_INDICATION,
        ID_MBSSESSION_FAILEDTO_SETUP_LIST, ID_MBSSESSION_FAILEDTO_SETUPOR_MODIFY_LIST,
        ID_MBSSESSION_SETUP_REQUEST_LIST, ID_MBSSESSION_SETUP_RESPONSE_LIST,
        ID_MBSSESSION_SETUPOR_MODIFY_REQUEST_LIST, ID_MBSSESSION_SETUPOR_MODIFY_RESPONSE_LIST,
        ID_MBSSESSION_TO_RELEASE_LIST, ID_MDTCONFIGURATION, ID_MICO_ALL_PLMN, ID_MMSID,
        ID_MN_ONLY_MDT_COLLECTION, ID_MOBILE_IAB_MTUSER_LOCATION_INFORMATION,
        ID_MONITORING_REQUESTON_AVAILABLE_BITRATE, ID_N6_JITTER_INFORMATION, ID_NETWORK_INSTANCE,
        ID_NETWORK_SLICE_AREA_SCOPEOF_MDT, ID_NGAPIESUPPORT_INFORMATION_REQUEST_LIST,
        ID_NGAPIESUPPORT_INFORMATION_RESPONSE_LIST, ID_NID, ID_NPN_MOBILITY_INFORMATION,
        ID_NPN_PAGING_ASSISTANCE_INFORMATION, ID_NPN_SUPPORT, ID_NR_CGI,
        ID_NR_PAGINGE_DRXINFORMATION, ID_NRNTNTAIINFORMATION,
        ID_OLD_ASSOCIATED_QOS_FLOW_LIST_ULENDMARKEREXPECTED, ID_ONBOARDING_SUPPORT,
        ID_PAGING_ASSIS_DATAFOR_CECAPAB_UE, ID_PAGING_CAUSE_INDICATION_FOR_VOICE_SERVICE,
        ID_PDU_SESSION_EXPECTED_UEACTIVITY_BEHAVIOUR, ID_PDU_SET_DELAY_BUDGET_DOWNLINK,
        ID_PDU_SET_DELAY_BUDGET_UPLINK, ID_PDU_SET_ERROR_RATE_DOWNLINK,
        ID_PDU_SET_ERROR_RATE_UPLINK, ID_PDUSESSION_AGGREGATE_MAXIMUM_BIT_RATE,
        ID_PDUSESSION_PAIR_ID, ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_CXT_FAIL,
        ID_PDUSESSION_RESOURCE_RELEASE_RESPONSE_TRANSFER, ID_PDUSESSION_TYPE,
        ID_PDUSET_QO_SPARAMETERS, ID_PDUSETBASED_HANDLING_INDICATOR,
        ID_PEIPSASSISTANCE_INFORMATION, ID_PNI_NPN_AREA_SCOPEOF_MDT, ID_PNI_NPNBASED_MDT,
        ID_PSCELL_INFORMATION, ID_QMCCONFIG_INFO, ID_QO_ERVQO_EREPORTING_PATHS,
        ID_QO_SFLOW_TSCLIST, ID_QOS_FLOW_ADD_OR_MODIFY_REQUEST_LIST,
        ID_QOS_FLOW_ADDITIONAL_INFO_LIST, ID_QOS_FLOW_FAILED_TO_SETUP_LIST,
        ID_QOS_FLOW_FEEDBACK_LIST, ID_QOS_FLOW_PARAMETERS_LIST, ID_QOS_FLOW_SETUP_REQUEST_LIST,
        ID_QOS_FLOW_TO_RELEASE_LIST, ID_QOS_MONITORING_REPORTING_FREQUENCY,
        ID_QOS_MONITORING_REQUEST, ID_RAN_AIOT_DEVICE_NGAP_ID, ID_RANFEEDBACKTYPE,
        ID_RAT_INFORMATION, ID_REDUNDANT_COMMON_NETWORK_INSTANCE,
        ID_REDUNDANT_DL_NGU_TNLINFORMATION_REUSED, ID_REDUNDANT_DL_NGU_UP_TNLINFORMATION,
        ID_REDUNDANT_DLQOS_FLOW_PER_TNLINFORMATION, ID_REDUNDANT_PDUSESSION_INFORMATION,
        ID_REDUNDANT_QOS_FLOW_INDICATOR, ID_REDUNDANT_UL_NGU_UP_TNLINFORMATION,
        ID_REQUESTED_TNLINFO, ID_S_NSSAI, ID_SCGACTIVATION_TIME, ID_SCTP_TLAS,
        ID_SECONDARY_RATUSAGE_INFORMATION, ID_SECURITY_INDICATION, ID_SECURITY_RESULT,
        ID_SELECTED_TARGET_SNPN_IDENTITY, ID_SG_NB_UE_X2_AP_ID, ID_SNPN_BASED_MDT,
        ID_SNPN_CELL_BASED_MDT, ID_SNPN_TAIBASED_MDT, ID_SONINFORMATION_REPORT, ID_SOURCE_NODE_ID,
        ID_SOURCE_NODE_TNLADDR_INFO, ID_SOURCE_SN_TO_TARGET_SN_QMCINFO, ID_SOURCE_TNLADDR_INFO,
        ID_SUCCESSFUL_HANDOVER_REPORT_LIST, ID_SUCCESSFUL_PSCELL_CHANGE_REPORT_LIST,
        ID_SUPPORTED_UETYPE_LIST, ID_SURVIVAL_TIME, ID_TAI, ID_TAIMBSSUPPORT_LIST,
        ID_TAINSAGSUPPORT_LIST, ID_TARGET_CELL_CRNTI, ID_TARGET_HOME_ENB_ID, ID_TARGET_RNC_ID,
        ID_TIME_BASED_HANDOVER_INFORMATION, ID_TIME_SINCE_FAILURE,
        ID_TNLASSOCIATION_TRANSPORT_LAYER_ADDRESS_NGRAN, ID_TRACE_COLLECTION_ENTITY_URI,
        ID_TSCTRAFFIC_CHARACTERISTICS, ID_TSCTRAFFIC_CHARACTERISTICS_FEEDBACK,
        ID_UECONTEXT_REFERENCE_AT_SOURCE, ID_UEHISTORY_INFORMATION_FROM_THE_UE,
        ID_UERADIO_CAPABILITY_FOR_PAGING, ID_UERADIO_CAPABILITY_FOR_PAGING_OF_NB_IO_T,
        ID_UL_NGU_UP_TNLINFORMATION, ID_UL_NGU_UP_TNLMODIFY_LIST, ID_ULFORWARDING,
        ID_ULFORWARDING_UP_TNLINFORMATION, ID_UPLINK_TLCONTAINER, ID_USED_RSNINFORMATION,
        ID_USER_LOCATION_INFORMATION_N3_IWF_WITHOUT_PORT_NUMBER, ID_USER_LOCATION_INFORMATION_TNGF,
        ID_USER_LOCATION_INFORMATION_TWIF, ID_USER_LOCATION_INFORMATION_W_AGF,
        ID_USER_PLANE_ERROR_INDICATOR, ID_USER_PLANE_FAILURE_INDICATION,
        ID_USER_PLANE_FAILURE_INDICATION_REPORT, ID_XR_DEVICE_WITH2_RX, MAX_NRARFCN,
        MAXNOOF_AIO_TAREAS, MAXNOOF_ALLOWED_AREAS, MAXNOOF_ALLOWED_CAGSPER_PLMN,
        MAXNOOF_ALLOWED_S_NSSAIS, MAXNOOF_AO_I, MAXNOOF_AO_IMINUS_ONE, MAXNOOF_AREA_NTN,
        MAXNOOF_BLUETOOTH_NAME, MAXNOOF_BPLMNS, MAXNOOF_CAGFOR_MDT, MAXNOOF_CAGSPER_CELL,
        MAXNOOF_CANDIDATE_CELLS, MAXNOOF_CANDIDATE_RELAY_UES, MAXNOOF_CELL_IDFOR_MDT,
        MAXNOOF_CELL_IDFOR_QMC, MAXNOOF_CELL_IDFOR_WARNING, MAXNOOF_CELLIN_AO_I,
        MAXNOOF_CELLIN_EAI, MAXNOOF_CELLIN_TAI, MAXNOOF_CELLS_TSS,
        MAXNOOF_CELLS_UEMOVING_TRAJECTORY, MAXNOOF_CELLSFOR_MBS, MAXNOOF_CELLSIN_NGRANNODE,
        MAXNOOF_CELLSIN_UEHISTORY_INFO, MAXNOOF_CELLSING_NB, MAXNOOF_CELLSINNGE_NB,
        MAXNOOF_DEVICES, MAXNOOF_DRBS, MAXNOOF_E_RABS, MAXNOOF_EAIFOR_RESTART,
        MAXNOOF_EMERGENCY_AREA_ID, MAXNOOF_EPLMNS, MAXNOOF_EPLMNS_PLUS_ONE, MAXNOOF_ERRORS,
        MAXNOOF_ESNPNS, MAXNOOF_EXT_SLICE_ITEMS, MAXNOOF_FLIGHT_INFO_REPORT_CONTROL,
        MAXNOOF_FORB_TACS, MAXNOOF_FREQFOR_MDT, MAXNOOF_GUAMIS, MAXNOOF_INTENDED_AREASFOR_MBS,
        MAXNOOF_MBSAREA_SESSION_IDS, MAXNOOF_MBSFSAS, MAXNOOF_MBSQO_SFLOWS,
        MAXNOOF_MBSSERVICE_AREA_INFORMATION, MAXNOOF_MBSSESSIONS, MAXNOOF_MBSSESSIONSOF_UE,
        MAXNOOF_MDTPLMNS, MAXNOOF_MDTSNPNS, MAXNOOF_MRBS, MAXNOOF_MULTI_CONNECTIVITY,
        MAXNOOF_MULTI_CONNECTIVITY_MINUS_ONE, MAXNOOF_NEIGH_PCIFOR_MDT, MAXNOOF_NGAPIESUPPORT_INFO,
        MAXNOOF_NGCONNECTIONS_TO_RESET, MAXNOOF_NRCELL_BANDS, MAXNOOF_NSAGS, MAXNOOF_PAGING_AREAS,
        MAXNOOF_PARTIALLY_ALLOWED_S_NSSAIS, MAXNOOF_PC5_QO_SFLOWS, MAXNOOF_PDUSESSIONS,
        MAXNOOF_PERIODICITIES, MAXNOOF_PLMNFOR_QMC, MAXNOOF_PLMNS,
        MAXNOOF_PSCELLS_PER_PRIMARY_CELLIN_UEHISTORY_INFO, MAXNOOF_QOS_FLOWS,
        MAXNOOF_QOS_PARA_SETS, MAXNOOF_RANNODEIN_AO_I, MAXNOOF_READERS, MAXNOOF_RECOMMENDED_CELLS,
        MAXNOOF_RECOMMENDED_RANNODES, MAXNOOF_REPORTED_CELLS, MAXNOOF_REQUESTED_SNSSAIS,
        MAXNOOF_RSPPQO_SFLOWS, MAXNOOF_SENSOR_NAME, MAXNOOF_SERVED_GUAMIS, MAXNOOF_SLICE_ITEMS,
        MAXNOOF_SLICE_ITEMSFOR_MDT, MAXNOOF_SNSSAIFOR_QMC, MAXNOOF_SUCCESSFUL_HOREPORTS,
        MAXNOOF_SUCCESSFUL_PSCELL_CHANGE_REPORTS, MAXNOOF_SUPPORTED_TAIFOR_MBS, MAXNOOF_TACS,
        MAXNOOF_TACSIN_NTN, MAXNOOF_TAFOR_MDT, MAXNOOF_TAFOR_QMC, MAXNOOF_TAIFOR_INACTIVE,
        MAXNOOF_TAIFOR_MBS, MAXNOOF_TAIFOR_PAGING, MAXNOOF_TAIFOR_RESTART, MAXNOOF_TAIFOR_WARNING,
        MAXNOOF_TAIIN_AO_I, MAXNOOF_TARGET_S_NSSAIS, MAXNOOF_THRESHOLDS,
        MAXNOOF_THRESHOLDS_FOR_EXCESS_PACKET_DELAY, MAXNOOF_TIME_PERIODS, MAXNOOF_TNLASSOCIATIONS,
        MAXNOOF_UEAPP_LAYER_MEAS, MAXNOOF_UESFOR_PAGING, MAXNOOF_UETYPES, MAXNOOF_WLANNAME,
        MAXNOOF_XN_EXT_TLAS, MAXNOOF_XN_GTP_TLAS, MAXNOOF_XN_TLAS,
    };
    use super::ngap_containers::*;
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "A2X-PC5-FlowBitRates")]
    #[non_exhaustive]
    pub struct A2XPC5FlowBitRates {
        #[rasn(identifier = "a2X-GuaranteedFlowBitRate")]
        pub a2_x_guaranteed_flow_bit_rate: BitRate,
        #[rasn(identifier = "a2X-MaximumFlowBitRate")]
        pub a2_x_maximum_flow_bit_rate: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl A2XPC5FlowBitRates {
        pub fn new(
            a2_x_guaranteed_flow_bit_rate: BitRate,
            a2_x_maximum_flow_bit_rate: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a2_x_guaranteed_flow_bit_rate,
                a2_x_maximum_flow_bit_rate,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum A2XPC5QoSFlowItemA2XRange {
        m50 = 0,
        m80 = 1,
        m180 = 2,
        m200 = 3,
        m350 = 4,
        m400 = 5,
        m500 = 6,
        m700 = 7,
        m1000 = 8,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "A2X-PC5-QoS-Flow-Item")]
    #[non_exhaustive]
    pub struct A2XPC5QoSFlowItem {
        #[rasn(value("0..=255", extensible), identifier = "a2X-PQI")]
        pub a2_x_pqi: Integer,
        #[rasn(identifier = "a2X-PC5-FlowBitRates")]
        pub a2_x_pc5_flow_bit_rates: Option<A2XPC5FlowBitRates>,
        #[rasn(identifier = "a2X-Range")]
        pub a2_x_range: Option<A2XPC5QoSFlowItemA2XRange>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl A2XPC5QoSFlowItem {
        pub fn new(
            a2_x_pqi: Integer,
            a2_x_pc5_flow_bit_rates: Option<A2XPC5FlowBitRates>,
            a2_x_range: Option<A2XPC5QoSFlowItemA2XRange>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a2_x_pqi,
                a2_x_pc5_flow_bit_rates,
                a2_x_range,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=2048"), identifier = "A2X-PC5-QoS-Flow-List")]
    pub struct A2XPC5QoSFlowList(pub SequenceOf<A2XPC5QoSFlowItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "A2X-PC5-QoS-Parameters")]
    #[non_exhaustive]
    pub struct A2XPC5QoSParameters {
        #[rasn(identifier = "a2X-PC5-QoS-Flow-List")]
        pub a2_x_pc5_qo_s_flow_list: A2XPC5QoSFlowList,
        #[rasn(identifier = "a2X-PC5-LinkAggregateBitRates")]
        pub a2_x_pc5_link_aggregate_bit_rates: Option<BitRate>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl A2XPC5QoSParameters {
        pub fn new(
            a2_x_pc5_qo_s_flow_list: A2XPC5QoSFlowList,
            a2_x_pc5_link_aggregate_bit_rates: Option<BitRate>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a2_x_pc5_qo_s_flow_list,
                a2_x_pc5_link_aggregate_bit_rates,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("16..=36", extensible))]
    pub struct AIOTFIdentifier(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AIOTFName {
        #[rasn(identifier = "aIOTFNameVisibleString")]
        pub a_iotfname_visible_string: Option<AIOTFNameVisibleString>,
        #[rasn(identifier = "aIOTFNameUTF8String")]
        pub a_iotfname_utf8_string: Option<AIOTFNameUTF8String>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIOTFName {
        pub fn new(
            a_iotfname_visible_string: Option<AIOTFNameVisibleString>,
            a_iotfname_utf8_string: Option<AIOTFNameUTF8String>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_iotfname_visible_string,
                a_iotfname_utf8_string,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=150", extensible))]
    pub struct AIOTFNameUTF8String(pub Utf8String);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=150", extensible))]
    pub struct AIOTFNameVisibleString(pub VisibleString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AIOTSessionReleaseCommandTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AIOTSessionReleaseCommandTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AIOTSessionReleaseCompleteTransfer {
        #[rasn(identifier = "correlationIdentifier")]
        pub correlation_identifier: AIoTCorrelationIdentifier,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIOTSessionReleaseCompleteTransfer {
        pub fn new(
            correlation_identifier: AIoTCorrelationIdentifier,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                correlation_identifier,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AIOTSessionReleaseRequestTransfer {
        #[rasn(identifier = "correlationIdentifier")]
        pub correlation_identifier: AIoTCorrelationIdentifier,
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIOTSessionReleaseRequestTransfer {
        pub fn new(
            correlation_identifier: AIoTCorrelationIdentifier,
            cause: Cause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                correlation_identifier,
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AIoT-CommandAssistanceInformation")]
    #[non_exhaustive]
    pub struct AIoTCommandAssistanceInformation {
        #[rasn(
            value("1..=256", extensible),
            identifier = "estimateofExpectedD2RMsgSize"
        )]
        pub estimateof_expected_d2_rmsg_size: Integer,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIoTCommandAssistanceInformation {
        pub fn new(
            estimateof_expected_d2_rmsg_size: Integer,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                estimateof_expected_d2_rmsg_size,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "AIoT-CorrelationIdentifier",
        value("0..=65535", extensible)
    )]
    pub struct AIoTCorrelationIdentifier(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        choice,
        automatic_tags,
        identifier = "AIoT-DeviceIdentificationRequested"
    )]
    pub enum AIoTDeviceIdentificationRequested {
        #[rasn(size("1..=1024", extensible))]
        singleDevice(BitString),
        #[rasn(size("1..=1024", extensible))]
        groupDevices(BitString),
        allDevices(()),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<()> for AIoTDeviceIdentificationRequested {
        fn from(value: ()) -> Self {
            Self::allDevices(value)
        }
    }
    impl From<ProtocolIEField> for AIoTDeviceIdentificationRequested {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AIoT-DeviceReportItem")]
    #[non_exhaustive]
    pub struct AIoTDeviceReportItem {
        #[rasn(identifier = "aIoT-NASPDU")]
        pub a_io_t_naspdu: AIoTNASPDU,
        #[rasn(identifier = "rAN-AIOT-Device-NGAP-ID")]
        pub r_an_aiot_device_ngap_id: Option<RANAIOTDeviceNGAPID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIoTDeviceReportItem {
        pub fn new(
            a_io_t_naspdu: AIoTNASPDU,
            r_an_aiot_device_ngap_id: Option<RANAIOTDeviceNGAPID>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_io_t_naspdu,
                r_an_aiot_device_ngap_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "AIoT-DeviceReportList")]
    pub struct AIoTDeviceReportList(pub SequenceOf<AIoTDeviceReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "AIoT-FollowonCommandIndication")]
    #[non_exhaustive]
    pub enum AIoTFollowonCommandIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AIoT-InventoryAssistanceInformation")]
    #[non_exhaustive]
    pub struct AIoTInventoryAssistanceInformation {
        #[rasn(value("1..=256", extensible), identifier = "expectedD2RMsgSize")]
        pub expected_d2_rmsg_size: Integer,
        #[rasn(
            value("1..=65535", extensible),
            identifier = "approximateNoofTargetDevices"
        )]
        pub approximate_noof_target_devices: Option<Integer>,
        #[rasn(value("1..=256", extensible), identifier = "timeInterval")]
        pub time_interval: Option<Integer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIoTInventoryAssistanceInformation {
        pub fn new(
            expected_d2_rmsg_size: Integer,
            approximate_noof_target_devices: Option<Integer>,
            time_interval: Option<Integer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                expected_d2_rmsg_size,
                approximate_noof_target_devices,
                time_interval,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "AIoT-NASPDU")]
    pub struct AIoTNASPDU(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "AIoT-ReaderIndex",
        value("1..=65535", extensible)
    )]
    pub struct AIoTReaderIndex(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AIoT-ReaderReportItem")]
    #[non_exhaustive]
    pub struct AIoTReaderReportItem {
        #[rasn(identifier = "readerIndex")]
        pub reader_index: AIoTReaderIndex,
        #[rasn(identifier = "deviceReportList")]
        pub device_report_list: AIoTDeviceReportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIoTReaderReportItem {
        pub fn new(
            reader_index: AIoTReaderIndex,
            device_report_list: AIoTDeviceReportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                reader_index,
                device_report_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "AIoT-ReaderReportList")]
    pub struct AIoTReaderReportList(pub SequenceOf<AIoTReaderReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "AIoT-RequestedAIoTAreaList")]
    pub struct AIoTRequestedAIoTAreaList(pub SequenceOf<AIoTAreaID>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AIoT-RequestedReaderItem")]
    #[non_exhaustive]
    pub struct AIoTRequestedReaderItem {
        #[rasn(identifier = "globalgNB-ID")]
        pub globalg_nb_id: GlobalGNBID,
        #[rasn(identifier = "readerIndex")]
        pub reader_index: AIoTReaderIndex,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIoTRequestedReaderItem {
        pub fn new(
            globalg_nb_id: GlobalGNBID,
            reader_index: AIoTReaderIndex,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                globalg_nb_id,
                reader_index,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "AIoT-RequestedReaderList")]
    pub struct AIoTRequestedReaderList(pub SequenceOf<AIoTRequestedReaderItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AIoT-RequestedServiceAreaInformation")]
    #[non_exhaustive]
    pub struct AIoTRequestedServiceAreaInformation {
        #[rasn(identifier = "requestedReaderList")]
        pub requested_reader_list: Option<AIoTRequestedReaderList>,
        #[rasn(identifier = "requestedAIoTAreaList")]
        pub requested_aio_tarea_list: Option<AIoTRequestedAIoTAreaList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIoTRequestedServiceAreaInformation {
        pub fn new(
            requested_reader_list: Option<AIoTRequestedReaderList>,
            requested_aio_tarea_list: Option<AIoTRequestedAIoTAreaList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                requested_reader_list,
                requested_aio_tarea_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "AIoT-SecurityInfo")]
    pub enum AIoTSecurityInfo {
        #[rasn(size("128", extensible), identifier = "a-IoT-RAND-n")]
        a_IoT_RAND_n(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<BitString> for AIoTSecurityInfo {
        fn from(value: BitString) -> Self {
            Self::a_IoT_RAND_n(value)
        }
    }
    impl From<ProtocolIEField> for AIoTSecurityInfo {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "AIoT-Support")]
    #[non_exhaustive]
    pub enum AIoTSupport {
        #[rasn(identifier = "aIoT-only")]
        aIoT_only = 0,
        #[rasn(identifier = "aIoT-and-NRUu")]
        aIoT_and_NRUu = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AIoTAreaID {
        #[rasn(identifier = "pLMNidentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "nID")]
        pub n_id: Option<NID>,
        #[rasn(size("3"), identifier = "aIoTAreaCode")]
        pub a_io_tarea_code: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AIoTAreaID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            n_id: Option<NID>,
            a_io_tarea_code: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                n_id,
                a_io_tarea_code,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AMF-TNLAssociationSetupItem")]
    #[non_exhaustive]
    pub struct AMFTNLAssociationSetupItem {
        #[rasn(identifier = "aMF-TNLAssociationAddress")]
        pub a_mf_tnlassociation_address: CPTransportLayerInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AMFTNLAssociationSetupItem {
        pub fn new(
            a_mf_tnlassociation_address: CPTransportLayerInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mf_tnlassociation_address,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"), identifier = "AMF-TNLAssociationSetupList")]
    pub struct AMFTNLAssociationSetupList(pub SequenceOf<AMFTNLAssociationSetupItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AMF-TNLAssociationToAddItem")]
    #[non_exhaustive]
    pub struct AMFTNLAssociationToAddItem {
        #[rasn(identifier = "aMF-TNLAssociationAddress")]
        pub a_mf_tnlassociation_address: CPTransportLayerInformation,
        #[rasn(identifier = "tNLAssociationUsage")]
        pub t_nlassociation_usage: Option<TNLAssociationUsage>,
        #[rasn(identifier = "tNLAddressWeightFactor")]
        pub t_nladdress_weight_factor: TNLAddressWeightFactor,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AMFTNLAssociationToAddItem {
        pub fn new(
            a_mf_tnlassociation_address: CPTransportLayerInformation,
            t_nlassociation_usage: Option<TNLAssociationUsage>,
            t_nladdress_weight_factor: TNLAddressWeightFactor,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mf_tnlassociation_address,
                t_nlassociation_usage,
                t_nladdress_weight_factor,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"), identifier = "AMF-TNLAssociationToAddList")]
    pub struct AMFTNLAssociationToAddList(pub SequenceOf<AMFTNLAssociationToAddItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AMF-TNLAssociationToRemoveItem")]
    #[non_exhaustive]
    pub struct AMFTNLAssociationToRemoveItem {
        #[rasn(identifier = "aMF-TNLAssociationAddress")]
        pub a_mf_tnlassociation_address: CPTransportLayerInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AMFTNLAssociationToRemoveItem {
        pub fn new(
            a_mf_tnlassociation_address: CPTransportLayerInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mf_tnlassociation_address,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "AMF-TNLAssociationToRemoveList"
    )]
    pub struct AMFTNLAssociationToRemoveList(pub SequenceOf<AMFTNLAssociationToRemoveItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AMF-TNLAssociationToUpdateItem")]
    #[non_exhaustive]
    pub struct AMFTNLAssociationToUpdateItem {
        #[rasn(identifier = "aMF-TNLAssociationAddress")]
        pub a_mf_tnlassociation_address: CPTransportLayerInformation,
        #[rasn(identifier = "tNLAssociationUsage")]
        pub t_nlassociation_usage: Option<TNLAssociationUsage>,
        #[rasn(identifier = "tNLAddressWeightFactor")]
        pub t_nladdress_weight_factor: Option<TNLAddressWeightFactor>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AMFTNLAssociationToUpdateItem {
        pub fn new(
            a_mf_tnlassociation_address: CPTransportLayerInformation,
            t_nlassociation_usage: Option<TNLAssociationUsage>,
            t_nladdress_weight_factor: Option<TNLAddressWeightFactor>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mf_tnlassociation_address,
                t_nlassociation_usage,
                t_nladdress_weight_factor,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "AMF-TNLAssociationToUpdateList"
    )]
    pub struct AMFTNLAssociationToUpdateList(pub SequenceOf<AMFTNLAssociationToUpdateItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "AMF-UE-NGAP-ID", value("0..=1099511627775"))]
    pub struct AMFUENGAPID(pub u64);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=150", extensible))]
    pub struct AMFName(pub PrintableString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=150", extensible))]
    pub struct AMFNameUTF8String(pub Utf8String);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=150", extensible))]
    pub struct AMFNameVisibleString(pub VisibleString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum AMFPagingTarget {
        globalRANNodeID(GlobalRANNodeID),
        tAI(TAI),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<GlobalRANNodeID> for AMFPagingTarget {
        fn from(value: GlobalRANNodeID) -> Self {
            Self::globalRANNodeID(value)
        }
    }
    impl From<TAI> for AMFPagingTarget {
        fn from(value: TAI) -> Self {
            Self::tAI(value)
        }
    }
    impl From<ProtocolIEField> for AMFPagingTarget {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct AMFPointer(pub FixedBitString<6usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct AMFRegionID(pub FixedBitString<8usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct AMFSetID(pub FixedBitString<10usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AUN3DeviceAccessInfoAUN3DeviceAccess {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AUN3DeviceAccessInfoExistingNGConnectionwithSameLocation {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(identifier = "false")]
        R_false = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AUN3DeviceAccessInfo {
        #[rasn(identifier = "aUN3DeviceAccess")]
        pub a_un3_device_access: AUN3DeviceAccessInfoAUN3DeviceAccess,
        #[rasn(identifier = "existingNGConnectionwithSameLocation")]
        pub existing_ngconnectionwith_same_location:
            AUN3DeviceAccessInfoExistingNGConnectionwithSameLocation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AUN3DeviceAccessInfo {
        pub fn new(
            a_un3_device_access: AUN3DeviceAccessInfoAUN3DeviceAccess,
            existing_ngconnectionwith_same_location : AUN3DeviceAccessInfoExistingNGConnectionwithSameLocation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_un3_device_access,
                existing_ngconnectionwith_same_location,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16384"))]
    pub struct ActivatedCellList(pub SequenceOf<NGRANCGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ActivationStatus {
        active = 0,
        #[rasn(identifier = "not-active")]
        not_active = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AdditionalCancelledlocationReportingReferenceIDItem {
        #[rasn(identifier = "locationReportingReferenceIDToBeCancelled")]
        pub location_reporting_reference_idto_be_cancelled: LocationReportingReferenceID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AdditionalCancelledlocationReportingReferenceIDItem {
        pub fn new(
            location_reporting_reference_idto_be_cancelled: LocationReportingReferenceID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                location_reporting_reference_idto_be_cancelled,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=63"))]
    pub struct AdditionalCancelledlocationReportingReferenceIDList(
        pub SequenceOf<AdditionalCancelledlocationReportingReferenceIDItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AdditionalDLUPTNLInformationForHOItem {
        #[rasn(identifier = "additionalDL-NGU-UP-TNLInformation")]
        pub additional_dl_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "additionalQosFlowSetupResponseList")]
        pub additional_qos_flow_setup_response_list: QosFlowListWithDataForwarding,
        #[rasn(identifier = "additionalDLForwardingUPTNLInformation")]
        pub additional_dlforwarding_uptnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AdditionalDLUPTNLInformationForHOItem {
        pub fn new(
            additional_dl_ngu_up_tnlinformation: UPTransportLayerInformation,
            additional_qos_flow_setup_response_list: QosFlowListWithDataForwarding,
            additional_dlforwarding_uptnlinformation: Option<UPTransportLayerInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                additional_dl_ngu_up_tnlinformation,
                additional_qos_flow_setup_response_list,
                additional_dlforwarding_uptnlinformation,
                i_e_extensions,
            }
        }
    }
    #[doc = " A"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=3"))]
    pub struct AdditionalDLUPTNLInformationForHOList(
        pub SequenceOf<AdditionalDLUPTNLInformationForHOItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AdditionalQosFlowInformation {
        #[rasn(identifier = "more-likely")]
        more_likely = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AdditionalULI {
        #[rasn(identifier = "nRCGI")]
        pub n_rcgi: NRCGI,
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AdditionalULI {
        pub fn new(
            n_rcgi: NRCGI,
            t_ai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_rcgi,
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Aerial-UE-FlightInformationReporting")]
    #[non_exhaustive]
    pub struct AerialUEFlightInformationReporting {
        pub altitude: Altitude,
        #[rasn(identifier = "timeStamp")]
        pub time_stamp: TimeStamp,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AerialUEFlightInformationReporting {
        pub fn new(
            altitude: Altitude,
            time_stamp: TimeStamp,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                altitude,
                time_stamp,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "Aerial-UE-FlightInformationReportingControl"
    )]
    #[non_exhaustive]
    pub struct AerialUEFlightInformationReportingControl {
        #[rasn(identifier = "higher-Altitude-Threshold")]
        pub higher_altitude_threshold: Altitude,
        #[rasn(identifier = "lower-Altitude-Threshold")]
        pub lower_altitude_threshold: Altitude,
        #[rasn(identifier = "aerial-UE-report-periodicity")]
        pub aerial_ue_report_periodicity: Option<AerialUEReportingPeriodicity>,
        #[rasn(identifier = "areaID")]
        pub area_id: AreaID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AerialUEFlightInformationReportingControl {
        pub fn new(
            higher_altitude_threshold: Altitude,
            lower_altitude_threshold: Altitude,
            aerial_ue_report_periodicity: Option<AerialUEReportingPeriodicity>,
            area_id: AreaID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                higher_altitude_threshold,
                lower_altitude_threshold,
                aerial_ue_report_periodicity,
                area_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "Aerial-UE-FlightInformationReportingControlItem"
    )]
    #[non_exhaustive]
    pub struct AerialUEFlightInformationReportingControlItem {
        #[rasn(identifier = "aerial-UE-FlightInformationReportingControl")]
        pub aerial_ue_flight_information_reporting_control:
            AerialUEFlightInformationReportingControl,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AerialUEFlightInformationReportingControlItem {
        pub fn new(
            aerial_ue_flight_information_reporting_control : AerialUEFlightInformationReportingControl,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                aerial_ue_flight_information_reporting_control,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=64"),
        identifier = "Aerial-UE-FlightInformationReportingControlList"
    )]
    pub struct AerialUEFlightInformationReportingControlList(
        pub SequenceOf<AerialUEFlightInformationReportingControlItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AerialUEReportingPeriodicity {
        ms120 = 0,
        ms240 = 1,
        ms480 = 2,
        ms640 = 3,
        ms1024 = 4,
        ms2048 = 5,
        ms5120 = 6,
        ms10240 = 7,
        ms20480 = 8,
        ms40960 = 9,
        min1 = 10,
        min6 = 11,
        min12 = 12,
        min30 = 13,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AerialUEsubscriptionInformation {
        allowed = 0,
        #[rasn(identifier = "not-allowed")]
        not_allowed = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AllocationAndRetentionPriority {
        #[rasn(identifier = "priorityLevelARP")]
        pub priority_level_arp: PriorityLevelARP,
        #[rasn(identifier = "pre-emptionCapability")]
        pub pre_emption_capability: PreEmptionCapability,
        #[rasn(identifier = "pre-emptionVulnerability")]
        pub pre_emption_vulnerability: PreEmptionVulnerability,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AllocationAndRetentionPriority {
        pub fn new(
            priority_level_arp: PriorityLevelARP,
            pre_emption_capability: PreEmptionCapability,
            pre_emption_vulnerability: PreEmptionVulnerability,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                priority_level_arp,
                pre_emption_capability,
                pre_emption_vulnerability,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "Allowed-CAG-List-per-PLMN")]
    pub struct AllowedCAGListPerPLMN(pub SequenceOf<CAGID>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AllowedPNINPNItemPNINPNRestricted {
        restricted = 0,
        #[rasn(identifier = "not-restricted")]
        not_restricted = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Allowed-PNI-NPN-Item")]
    #[non_exhaustive]
    pub struct AllowedPNINPNItem {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "pNI-NPN-restricted")]
        pub p_ni_npn_restricted: AllowedPNINPNItemPNINPNRestricted,
        #[rasn(identifier = "allowed-CAG-List-per-PLMN")]
        pub allowed_cag_list_per_plmn: AllowedCAGListPerPLMN,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AllowedPNINPNItem {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            p_ni_npn_restricted: AllowedPNINPNItemPNINPNRestricted,
            allowed_cag_list_per_plmn: AllowedCAGListPerPLMN,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                p_ni_npn_restricted,
                allowed_cag_list_per_plmn,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "Allowed-PNI-NPN-List")]
    pub struct AllowedPNINPNList(pub SequenceOf<AllowedPNINPNItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct AllowedNSSAI(pub SequenceOf<AllowedNSSAIItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AllowedNSSAI-Item")]
    #[non_exhaustive]
    pub struct AllowedNSSAIItem {
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AllowedNSSAIItem {
        pub fn new(s_nssai: SNSSAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                s_nssai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct AllowedPeriodicityList(pub SequenceOf<Periodicity>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct AllowedTACs(pub SequenceOf<TAC>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=8", extensible))]
    pub struct AlternativeQoSParaSetIndex(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AlternativeQoSParaSetItem {
        #[rasn(identifier = "alternativeQoSParaSetIndex")]
        pub alternative_qo_spara_set_index: AlternativeQoSParaSetIndex,
        #[rasn(identifier = "guaranteedFlowBitRateDL")]
        pub guaranteed_flow_bit_rate_dl: Option<BitRate>,
        #[rasn(identifier = "guaranteedFlowBitRateUL")]
        pub guaranteed_flow_bit_rate_ul: Option<BitRate>,
        #[rasn(identifier = "packetDelayBudget")]
        pub packet_delay_budget: Option<PacketDelayBudget>,
        #[rasn(identifier = "packetErrorRate")]
        pub packet_error_rate: Option<PacketErrorRate>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AlternativeQoSParaSetItem {
        pub fn new(
            alternative_qo_spara_set_index: AlternativeQoSParaSetIndex,
            guaranteed_flow_bit_rate_dl: Option<BitRate>,
            guaranteed_flow_bit_rate_ul: Option<BitRate>,
            packet_delay_budget: Option<PacketDelayBudget>,
            packet_error_rate: Option<PacketErrorRate>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                alternative_qo_spara_set_index,
                guaranteed_flow_bit_rate_dl,
                guaranteed_flow_bit_rate_ul,
                packet_delay_budget,
                packet_error_rate,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct AlternativeQoSParaSetList(pub SequenceOf<AlternativeQoSParaSetItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=8", extensible))]
    pub struct AlternativeQoSParaSetNotifyIndex(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("-420..=10000", extensible))]
    pub struct Altitude(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "Area-ID")]
    pub enum AreaID {
        tAI(TAI),
        globalRANNodeID(GlobalRANNodeID),
        #[rasn(identifier = "nR-CGI")]
        nR_CGI(NRCGI),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<TAI> for AreaID {
        fn from(value: TAI) -> Self {
            Self::tAI(value)
        }
    }
    impl From<GlobalRANNodeID> for AreaID {
        fn from(value: GlobalRANNodeID) -> Self {
            Self::globalRANNodeID(value)
        }
    }
    impl From<NRCGI> for AreaID {
        fn from(value: NRCGI) -> Self {
            Self::nR_CGI(value)
        }
    }
    impl From<ProtocolIEField> for AreaID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AreaOfInterest {
        #[rasn(identifier = "areaOfInterestTAIList")]
        pub area_of_interest_tailist: Option<AreaOfInterestTAIList>,
        #[rasn(identifier = "areaOfInterestCellList")]
        pub area_of_interest_cell_list: Option<AreaOfInterestCellList>,
        #[rasn(identifier = "areaOfInterestRANNodeList")]
        pub area_of_interest_rannode_list: Option<AreaOfInterestRANNodeList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AreaOfInterest {
        pub fn new(
            area_of_interest_tailist: Option<AreaOfInterestTAIList>,
            area_of_interest_cell_list: Option<AreaOfInterestCellList>,
            area_of_interest_rannode_list: Option<AreaOfInterestRANNodeList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                area_of_interest_tailist,
                area_of_interest_cell_list,
                area_of_interest_rannode_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AreaOfInterestCellItem {
        #[rasn(identifier = "nGRAN-CGI")]
        pub n_gran_cgi: NGRANCGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AreaOfInterestCellItem {
        pub fn new(
            n_gran_cgi: NGRANCGI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct AreaOfInterestCellList(pub SequenceOf<AreaOfInterestCellItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AreaOfInterestItem {
        #[rasn(identifier = "areaOfInterest")]
        pub area_of_interest: AreaOfInterest,
        #[rasn(identifier = "locationReportingReferenceID")]
        pub location_reporting_reference_id: LocationReportingReferenceID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AreaOfInterestItem {
        pub fn new(
            area_of_interest: AreaOfInterest,
            location_reporting_reference_id: LocationReportingReferenceID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                area_of_interest,
                location_reporting_reference_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct AreaOfInterestList(pub SequenceOf<AreaOfInterestItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AreaOfInterestRANNodeItem {
        #[rasn(identifier = "globalRANNodeID")]
        pub global_rannode_id: GlobalRANNodeID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AreaOfInterestRANNodeItem {
        pub fn new(
            global_rannode_id: GlobalRANNodeID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_rannode_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct AreaOfInterestRANNodeList(pub SequenceOf<AreaOfInterestRANNodeItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AreaOfInterestTAIItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AreaOfInterestTAIItem {
        pub fn new(t_ai: TAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct AreaOfInterestTAIList(pub SequenceOf<AreaOfInterestTAIItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "AreaScopeOfMDT-EUTRA")]
    pub enum AreaScopeOfMDTEUTRA {
        cellBased(CellBasedMDTEUTRA),
        tABased(TABasedMDT),
        pLMNWide(()),
        tAIBased(TAIBasedMDT),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<CellBasedMDTEUTRA> for AreaScopeOfMDTEUTRA {
        fn from(value: CellBasedMDTEUTRA) -> Self {
            Self::cellBased(value)
        }
    }
    impl From<TABasedMDT> for AreaScopeOfMDTEUTRA {
        fn from(value: TABasedMDT) -> Self {
            Self::tABased(value)
        }
    }
    impl From<()> for AreaScopeOfMDTEUTRA {
        fn from(value: ()) -> Self {
            Self::pLMNWide(value)
        }
    }
    impl From<TAIBasedMDT> for AreaScopeOfMDTEUTRA {
        fn from(value: TAIBasedMDT) -> Self {
            Self::tAIBased(value)
        }
    }
    impl From<ProtocolIEField> for AreaScopeOfMDTEUTRA {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "AreaScopeOfMDT-NR")]
    pub enum AreaScopeOfMDTNR {
        cellBased(CellBasedMDTNR),
        tABased(TABasedMDT),
        pLMNWide(()),
        tAIBased(TAIBasedMDT),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<CellBasedMDTNR> for AreaScopeOfMDTNR {
        fn from(value: CellBasedMDTNR) -> Self {
            Self::cellBased(value)
        }
    }
    impl From<TABasedMDT> for AreaScopeOfMDTNR {
        fn from(value: TABasedMDT) -> Self {
            Self::tABased(value)
        }
    }
    impl From<()> for AreaScopeOfMDTNR {
        fn from(value: ()) -> Self {
            Self::pLMNWide(value)
        }
    }
    impl From<TAIBasedMDT> for AreaScopeOfMDTNR {
        fn from(value: TAIBasedMDT) -> Self {
            Self::tAIBased(value)
        }
    }
    impl From<ProtocolIEField> for AreaScopeOfMDTNR {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AreaScopeOfNeighCellsItem {
        #[rasn(identifier = "nrFrequencyInfo")]
        pub nr_frequency_info: NRFrequencyInfo,
        #[rasn(identifier = "pciListForMDT")]
        pub pci_list_for_mdt: Option<PCIListForMDT>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AreaScopeOfNeighCellsItem {
        pub fn new(
            nr_frequency_info: NRFrequencyInfo,
            pci_list_for_mdt: Option<PCIListForMDT>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                nr_frequency_info,
                pci_list_for_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct AreaScopeOfNeighCellsList(pub SequenceOf<AreaScopeOfNeighCellsItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum AreaScopeOfQMC {
        cellBased(CellBasedQMC),
        tABased(TABasedQMC),
        tAIBased(TAIBasedQMC),
        pLMNAreaBased(PLMNAreaBasedQMC),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<CellBasedQMC> for AreaScopeOfQMC {
        fn from(value: CellBasedQMC) -> Self {
            Self::cellBased(value)
        }
    }
    impl From<TABasedQMC> for AreaScopeOfQMC {
        fn from(value: TABasedQMC) -> Self {
            Self::tABased(value)
        }
    }
    impl From<TAIBasedQMC> for AreaScopeOfQMC {
        fn from(value: TAIBasedQMC) -> Self {
            Self::tAIBased(value)
        }
    }
    impl From<PLMNAreaBasedQMC> for AreaScopeOfQMC {
        fn from(value: PLMNAreaBasedQMC) -> Self {
            Self::pLMNAreaBased(value)
        }
    }
    impl From<ProtocolIEField> for AreaScopeOfQMC {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AssistanceDataForPaging {
        #[rasn(identifier = "assistanceDataForRecommendedCells")]
        pub assistance_data_for_recommended_cells: Option<AssistanceDataForRecommendedCells>,
        #[rasn(identifier = "pagingAttemptInformation")]
        pub paging_attempt_information: Option<PagingAttemptInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AssistanceDataForPaging {
        pub fn new(
            assistance_data_for_recommended_cells: Option<AssistanceDataForRecommendedCells>,
            paging_attempt_information: Option<PagingAttemptInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                assistance_data_for_recommended_cells,
                paging_attempt_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AssistanceDataForRecommendedCells {
        #[rasn(identifier = "recommendedCellsForPaging")]
        pub recommended_cells_for_paging: RecommendedCellsForPaging,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AssistanceDataForRecommendedCells {
        pub fn new(
            recommended_cells_for_paging: RecommendedCellsForPaging,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                recommended_cells_for_paging,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "AssistanceInformationQoE-Meas",
        value("1..=16", extensible)
    )]
    pub struct AssistanceInformationQoEMeas(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AssociatedMBSQosFlowSetupRequestItem {
        #[rasn(identifier = "mBS-QosFlowIdentifier")]
        pub m_bs_qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "associatedUnicastQosFlowIdentifier")]
        pub associated_unicast_qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AssociatedMBSQosFlowSetupRequestItem {
        pub fn new(
            m_bs_qos_flow_identifier: QosFlowIdentifier,
            associated_unicast_qos_flow_identifier: QosFlowIdentifier,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_qos_flow_identifier,
                associated_unicast_qos_flow_identifier,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct AssociatedMBSQosFlowSetupRequestList(
        pub SequenceOf<AssociatedMBSQosFlowSetupRequestItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AssociatedMBSQosFlowSetuporModifyRequestItem {
        #[rasn(identifier = "mBS-QosFlowIdentifier")]
        pub m_bs_qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "associatedUnicastQosFlowIdentifier")]
        pub associated_unicast_qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AssociatedMBSQosFlowSetuporModifyRequestItem {
        pub fn new(
            m_bs_qos_flow_identifier: QosFlowIdentifier,
            associated_unicast_qos_flow_identifier: QosFlowIdentifier,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_qos_flow_identifier,
                associated_unicast_qos_flow_identifier,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct AssociatedMBSQosFlowSetuporModifyRequestList(
        pub SequenceOf<AssociatedMBSQosFlowSetuporModifyRequestItem>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AssociatedQosFlowItemQosFlowMappingIndication {
        ul = 0,
        dl = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AssociatedQosFlowItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "qosFlowMappingIndication")]
        pub qos_flow_mapping_indication: Option<AssociatedQosFlowItemQosFlowMappingIndication>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AssociatedQosFlowItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            qos_flow_mapping_indication: Option<AssociatedQosFlowItemQosFlowMappingIndication>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                qos_flow_mapping_indication,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct AssociatedQosFlowList(pub SequenceOf<AssociatedQosFlowItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct AssociatedSessionID(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AuthenticatedIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AvailableBitrateReportThresholdItem {
        #[rasn(identifier = "reportingThreshold")]
        pub reporting_threshold: ReportingThreshold,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AvailableBitrateReportThresholdItem {
        pub fn new(
            reporting_threshold: ReportingThreshold,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                reporting_threshold,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct AvailableBitrateReportThresholdList(
        pub SequenceOf<AvailableBitrateReportThresholdItem>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AvailableRANVisibleQoEMetricsApplicationLayerBufferLevelList {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AvailableRANVisibleQoEMetricsPlayoutDelayForMediaStartup {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AvailableRANVisibleQoEMetrics {
        #[rasn(identifier = "applicationLayerBufferLevelList")]
        pub application_layer_buffer_level_list:
            Option<AvailableRANVisibleQoEMetricsApplicationLayerBufferLevelList>,
        #[rasn(identifier = "playoutDelayForMediaStartup")]
        pub playout_delay_for_media_startup:
            Option<AvailableRANVisibleQoEMetricsPlayoutDelayForMediaStartup>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl AvailableRANVisibleQoEMetrics {
        pub fn new(
            application_layer_buffer_level_list: Option<
                AvailableRANVisibleQoEMetricsApplicationLayerBufferLevelList,
            >,
            playout_delay_for_media_startup: Option<
                AvailableRANVisibleQoEMetricsPlayoutDelayForMediaStartup,
            >,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                application_layer_buffer_level_list,
                playout_delay_for_media_startup,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=4095", extensible))]
    pub struct AveragingWindow(pub Integer);
    #[doc = " B"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BeamMeasurementsReportConfiguration {
        #[rasn(identifier = "beamMeasurementsReportQuantity")]
        pub beam_measurements_report_quantity: Option<BeamMeasurementsReportQuantity>,
        #[rasn(identifier = "maxNrofRS-IndexesToReport")]
        pub max_nrof_rs_indexes_to_report: Option<MaxNrofRSIndexesToReport>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl BeamMeasurementsReportConfiguration {
        pub fn new(
            beam_measurements_report_quantity: Option<BeamMeasurementsReportQuantity>,
            max_nrof_rs_indexes_to_report: Option<MaxNrofRSIndexesToReport>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                beam_measurements_report_quantity,
                max_nrof_rs_indexes_to_report,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum BeamMeasurementsReportQuantityRSRP {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(extension_addition, identifier = "false")]
        R_false = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum BeamMeasurementsReportQuantityRSRQ {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(extension_addition, identifier = "false")]
        R_false = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum BeamMeasurementsReportQuantitySINR {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(extension_addition, identifier = "false")]
        R_false = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BeamMeasurementsReportQuantity {
        #[rasn(identifier = "rSRP")]
        pub r_srp: BeamMeasurementsReportQuantityRSRP,
        #[rasn(identifier = "rSRQ")]
        pub r_srq: BeamMeasurementsReportQuantityRSRQ,
        #[rasn(identifier = "sINR")]
        pub s_inr: BeamMeasurementsReportQuantitySINR,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl BeamMeasurementsReportQuantity {
        pub fn new(
            r_srp: BeamMeasurementsReportQuantityRSRP,
            r_srq: BeamMeasurementsReportQuantityRSRQ,
            s_inr: BeamMeasurementsReportQuantitySINR,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                r_srp,
                r_srq,
                s_inr,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=4000000000000", extensible))]
    pub struct BitRate(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum BluetoothMeasConfig {
        setup = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BluetoothMeasConfigNameItem {
        #[rasn(identifier = "bluetoothName")]
        pub bluetooth_name: BluetoothName,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl BluetoothMeasConfigNameItem {
        pub fn new(
            bluetooth_name: BluetoothName,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                bluetooth_name,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=4"))]
    pub struct BluetoothMeasConfigNameList(pub SequenceOf<BluetoothMeasConfigNameItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum BluetoothMeasurementConfigurationBtRssi {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BluetoothMeasurementConfiguration {
        #[rasn(identifier = "bluetoothMeasConfig")]
        pub bluetooth_meas_config: BluetoothMeasConfig,
        #[rasn(identifier = "bluetoothMeasConfigNameList")]
        pub bluetooth_meas_config_name_list: Option<BluetoothMeasConfigNameList>,
        #[rasn(identifier = "bt-rssi")]
        pub bt_rssi: Option<BluetoothMeasurementConfigurationBtRssi>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl BluetoothMeasurementConfiguration {
        pub fn new(
            bluetooth_meas_config: BluetoothMeasConfig,
            bluetooth_meas_config_name_list: Option<BluetoothMeasConfigNameList>,
            bt_rssi: Option<BluetoothMeasurementConfigurationBtRssi>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                bluetooth_meas_config,
                bluetooth_meas_config_name_list,
                bt_rssi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=248"))]
    pub struct BluetoothName(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum BroadcastCancelledAreaList {
        cellIDCancelledEUTRA(CellIDCancelledEUTRA),
        tAICancelledEUTRA(TAICancelledEUTRA),
        emergencyAreaIDCancelledEUTRA(EmergencyAreaIDCancelledEUTRA),
        cellIDCancelledNR(CellIDCancelledNR),
        tAICancelledNR(TAICancelledNR),
        emergencyAreaIDCancelledNR(EmergencyAreaIDCancelledNR),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<CellIDCancelledEUTRA> for BroadcastCancelledAreaList {
        fn from(value: CellIDCancelledEUTRA) -> Self {
            Self::cellIDCancelledEUTRA(value)
        }
    }
    impl From<TAICancelledEUTRA> for BroadcastCancelledAreaList {
        fn from(value: TAICancelledEUTRA) -> Self {
            Self::tAICancelledEUTRA(value)
        }
    }
    impl From<EmergencyAreaIDCancelledEUTRA> for BroadcastCancelledAreaList {
        fn from(value: EmergencyAreaIDCancelledEUTRA) -> Self {
            Self::emergencyAreaIDCancelledEUTRA(value)
        }
    }
    impl From<CellIDCancelledNR> for BroadcastCancelledAreaList {
        fn from(value: CellIDCancelledNR) -> Self {
            Self::cellIDCancelledNR(value)
        }
    }
    impl From<TAICancelledNR> for BroadcastCancelledAreaList {
        fn from(value: TAICancelledNR) -> Self {
            Self::tAICancelledNR(value)
        }
    }
    impl From<EmergencyAreaIDCancelledNR> for BroadcastCancelledAreaList {
        fn from(value: EmergencyAreaIDCancelledNR) -> Self {
            Self::emergencyAreaIDCancelledNR(value)
        }
    }
    impl From<ProtocolIEField> for BroadcastCancelledAreaList {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum BroadcastCompletedAreaList {
        cellIDBroadcastEUTRA(CellIDBroadcastEUTRA),
        tAIBroadcastEUTRA(TAIBroadcastEUTRA),
        emergencyAreaIDBroadcastEUTRA(EmergencyAreaIDBroadcastEUTRA),
        cellIDBroadcastNR(CellIDBroadcastNR),
        tAIBroadcastNR(TAIBroadcastNR),
        emergencyAreaIDBroadcastNR(EmergencyAreaIDBroadcastNR),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<CellIDBroadcastEUTRA> for BroadcastCompletedAreaList {
        fn from(value: CellIDBroadcastEUTRA) -> Self {
            Self::cellIDBroadcastEUTRA(value)
        }
    }
    impl From<TAIBroadcastEUTRA> for BroadcastCompletedAreaList {
        fn from(value: TAIBroadcastEUTRA) -> Self {
            Self::tAIBroadcastEUTRA(value)
        }
    }
    impl From<EmergencyAreaIDBroadcastEUTRA> for BroadcastCompletedAreaList {
        fn from(value: EmergencyAreaIDBroadcastEUTRA) -> Self {
            Self::emergencyAreaIDBroadcastEUTRA(value)
        }
    }
    impl From<CellIDBroadcastNR> for BroadcastCompletedAreaList {
        fn from(value: CellIDBroadcastNR) -> Self {
            Self::cellIDBroadcastNR(value)
        }
    }
    impl From<TAIBroadcastNR> for BroadcastCompletedAreaList {
        fn from(value: TAIBroadcastNR) -> Self {
            Self::tAIBroadcastNR(value)
        }
    }
    impl From<EmergencyAreaIDBroadcastNR> for BroadcastCompletedAreaList {
        fn from(value: EmergencyAreaIDBroadcastNR) -> Self {
            Self::emergencyAreaIDBroadcastNR(value)
        }
    }
    impl From<ProtocolIEField> for BroadcastCompletedAreaList {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastPLMNItem {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "tAISliceSupportList")]
        pub t_aislice_support_list: SliceSupportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl BroadcastPLMNItem {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            t_aislice_support_list: SliceSupportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                t_aislice_support_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=12"))]
    pub struct BroadcastPLMNList(pub SequenceOf<BroadcastPLMNItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastTransportFailureTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        pub cause: Cause,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl BroadcastTransportFailureTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            cause: Cause,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                cause,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastTransportRequestTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-SessionTNLInfoNGRAN")]
        pub m_bs_session_tnlinfo_ngran: MBSSessionTNLInfoNGRAN,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl BroadcastTransportRequestTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_session_tnlinfo_ngran: MBSSessionTNLInfoNGRAN,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_session_tnlinfo_ngran,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastTransportResponseTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl BroadcastTransportResponseTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct BurstArrivalTime(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BurstArrivalTimeWindow {
        #[rasn(
            value("0..=640000", extensible),
            identifier = "burstArrivalTimeWindowStart"
        )]
        pub burst_arrival_time_window_start: Integer,
        #[rasn(
            value("0..=640000", extensible),
            identifier = "burstArrivalTimeWindowEnd"
        )]
        pub burst_arrival_time_window_end: Integer,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl BurstArrivalTimeWindow {
        pub fn new(
            burst_arrival_time_window_start: Integer,
            burst_arrival_time_window_end: Integer,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                burst_arrival_time_window_start,
                burst_arrival_time_window_end,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "C-RNTI")]
    pub struct CRNTI(pub FixedBitString<16usize>);
    #[doc = " C"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "CAG-ID")]
    pub struct CAGID(pub FixedBitString<32usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct CAGListforMDT(pub SequenceOf<CAGListforMDTItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CAGListforMDTItem {
        #[rasn(identifier = "plmnID")]
        pub plmn_id: PLMNIdentity,
        #[rasn(identifier = "cAGID")]
        pub c_agid: CAGID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CAGListforMDTItem {
        pub fn new(
            plmn_id: PLMNIdentity,
            c_agid: CAGID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                plmn_id,
                c_agid,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "CEmodeBSupport-Indicator")]
    #[non_exhaustive]
    pub enum CEmodeBSupportIndicator {
        supported = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CEmodeBrestricted {
        restricted = 0,
        #[rasn(identifier = "not-restricted")]
        not_restricted = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "CN-MT-CommunicationHandling")]
    #[non_exhaustive]
    pub enum CNMTCommunicationHandling {
        supported = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CNAssistedRANTuning {
        #[rasn(identifier = "expectedUEBehaviour")]
        pub expected_uebehaviour: Option<ExpectedUEBehaviour>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CNAssistedRANTuning {
        pub fn new(
            expected_uebehaviour: Option<ExpectedUEBehaviour>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                expected_uebehaviour,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=15"))]
    pub struct CNTypeRestrictionsForEquivalent(pub SequenceOf<CNTypeRestrictionsForEquivalentItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CNTypeRestrictionsForEquivalentItemCnType {
        #[rasn(identifier = "epc-forbidden")]
        epc_forbidden = 0,
        #[rasn(identifier = "fiveGC-forbidden")]
        fiveGC_forbidden = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CNTypeRestrictionsForEquivalentItem {
        #[rasn(identifier = "plmnIdentity")]
        pub plmn_identity: PLMNIdentity,
        #[rasn(identifier = "cn-Type")]
        pub cn_type: CNTypeRestrictionsForEquivalentItemCnType,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CNTypeRestrictionsForEquivalentItem {
        pub fn new(
            plmn_identity: PLMNIdentity,
            cn_type: CNTypeRestrictionsForEquivalentItemCnType,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                plmn_identity,
                cn_type,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CNTypeRestrictionsForServing {
        #[rasn(identifier = "epc-forbidden")]
        epc_forbidden = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=7", extensible))]
    pub struct CNsubgroupID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "COUNTValueForPDCP-SN12")]
    #[non_exhaustive]
    pub struct COUNTValueForPDCPSN12 {
        #[rasn(value("0..=4095"), identifier = "pDCP-SN12")]
        pub p_dcp_sn12: u16,
        #[rasn(value("0..=1048575"), identifier = "hFN-PDCP-SN12")]
        pub h_fn_pdcp_sn12: u32,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl COUNTValueForPDCPSN12 {
        pub fn new(
            p_dcp_sn12: u16,
            h_fn_pdcp_sn12: u32,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dcp_sn12,
                h_fn_pdcp_sn12,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "COUNTValueForPDCP-SN18")]
    #[non_exhaustive]
    pub struct COUNTValueForPDCPSN18 {
        #[rasn(value("0..=262143"), identifier = "pDCP-SN18")]
        pub p_dcp_sn18: u32,
        #[rasn(value("0..=16383"), identifier = "hFN-PDCP-SN18")]
        pub h_fn_pdcp_sn18: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl COUNTValueForPDCPSN18 {
        pub fn new(
            p_dcp_sn18: u32,
            h_fn_pdcp_sn18: u16,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dcp_sn18,
                h_fn_pdcp_sn18,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum CPTransportLayerInformation {
        endpointIPAddress(TransportLayerAddress),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<TransportLayerAddress> for CPTransportLayerInformation {
        fn from(value: TransportLayerAddress) -> Self {
            Self::endpointIPAddress(value)
        }
    }
    impl From<ProtocolIEField> for CPTransportLayerInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CancelAllWarningMessages {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "CancelledCellsInEAI-EUTRA")]
    pub struct CancelledCellsInEAIEUTRA(pub SequenceOf<CancelledCellsInEAIEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CancelledCellsInEAI-EUTRA-Item")]
    #[non_exhaustive]
    pub struct CancelledCellsInEAIEUTRAItem {
        #[rasn(identifier = "eUTRA-CGI")]
        pub e_utra_cgi: EUTRACGI,
        #[rasn(identifier = "numberOfBroadcasts")]
        pub number_of_broadcasts: NumberOfBroadcasts,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CancelledCellsInEAIEUTRAItem {
        pub fn new(
            e_utra_cgi: EUTRACGI,
            number_of_broadcasts: NumberOfBroadcasts,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_cgi,
                number_of_broadcasts,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "CancelledCellsInEAI-NR")]
    pub struct CancelledCellsInEAINR(pub SequenceOf<CancelledCellsInEAINRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CancelledCellsInEAI-NR-Item")]
    #[non_exhaustive]
    pub struct CancelledCellsInEAINRItem {
        #[rasn(identifier = "nR-CGI")]
        pub n_r_cgi: NRCGI,
        #[rasn(identifier = "numberOfBroadcasts")]
        pub number_of_broadcasts: NumberOfBroadcasts,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CancelledCellsInEAINRItem {
        pub fn new(
            n_r_cgi: NRCGI,
            number_of_broadcasts: NumberOfBroadcasts,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_r_cgi,
                number_of_broadcasts,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "CancelledCellsInTAI-EUTRA")]
    pub struct CancelledCellsInTAIEUTRA(pub SequenceOf<CancelledCellsInTAIEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CancelledCellsInTAI-EUTRA-Item")]
    #[non_exhaustive]
    pub struct CancelledCellsInTAIEUTRAItem {
        #[rasn(identifier = "eUTRA-CGI")]
        pub e_utra_cgi: EUTRACGI,
        #[rasn(identifier = "numberOfBroadcasts")]
        pub number_of_broadcasts: NumberOfBroadcasts,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CancelledCellsInTAIEUTRAItem {
        pub fn new(
            e_utra_cgi: EUTRACGI,
            number_of_broadcasts: NumberOfBroadcasts,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_cgi,
                number_of_broadcasts,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "CancelledCellsInTAI-NR")]
    pub struct CancelledCellsInTAINR(pub SequenceOf<CancelledCellsInTAINRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CancelledCellsInTAI-NR-Item")]
    #[non_exhaustive]
    pub struct CancelledCellsInTAINRItem {
        #[rasn(identifier = "nR-CGI")]
        pub n_r_cgi: NRCGI,
        #[rasn(identifier = "numberOfBroadcasts")]
        pub number_of_broadcasts: NumberOfBroadcasts,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CancelledCellsInTAINRItem {
        pub fn new(
            n_r_cgi: NRCGI,
            number_of_broadcasts: NumberOfBroadcasts,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_r_cgi,
                number_of_broadcasts,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum CandidateCell {
        candidateCGI(CandidateCellID),
        candidatePCI(CandidatePCI),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<CandidateCellID> for CandidateCell {
        fn from(value: CandidateCellID) -> Self {
            Self::candidateCGI(value)
        }
    }
    impl From<CandidatePCI> for CandidateCell {
        fn from(value: CandidatePCI) -> Self {
            Self::candidatePCI(value)
        }
    }
    impl From<ProtocolIEField> for CandidateCell {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CandidateCellID {
        #[rasn(identifier = "candidateCellID")]
        pub candidate_cell_id: NRCGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CandidateCellID {
        pub fn new(
            candidate_cell_id: NRCGI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                candidate_cell_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CandidateCellItem {
        #[rasn(identifier = "candidateCell")]
        pub candidate_cell: CandidateCell,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CandidateCellItem {
        pub fn new(
            candidate_cell: CandidateCell,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                candidate_cell,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct CandidateCellList(pub SequenceOf<CandidateCellItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CandidatePCI {
        #[rasn(value("0..=1007", extensible), identifier = "candidatePCI")]
        pub candidate_pci: Integer,
        #[rasn(value("0..=3279165"), identifier = "candidateNRARFCN")]
        pub candidate_nrarfcn: u32,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CandidatePCI {
        pub fn new(
            candidate_pci: Integer,
            candidate_nrarfcn: u32,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                candidate_pci,
                candidate_nrarfcn,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "CandidateRelayUE-ID")]
    pub struct CandidateRelayUEID(pub FixedBitString<24usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CandidateRelayUEInformationItem {
        #[rasn(identifier = "candidateRelayUE-Id")]
        pub candidate_relay_ue_id: CandidateRelayUEID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CandidateRelayUEInformationItem {
        pub fn new(
            candidate_relay_ue_id: CandidateRelayUEID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                candidate_relay_ue_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct CandidateRelayUEInformationList(pub SequenceOf<CandidateRelayUEInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum Cause {
        radioNetwork(CauseRadioNetwork),
        transport(CauseTransport),
        nas(CauseNas),
        protocol(CauseProtocol),
        misc(CauseMisc),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<CauseRadioNetwork> for Cause {
        fn from(value: CauseRadioNetwork) -> Self {
            Self::radioNetwork(value)
        }
    }
    impl From<CauseTransport> for Cause {
        fn from(value: CauseTransport) -> Self {
            Self::transport(value)
        }
    }
    impl From<CauseNas> for Cause {
        fn from(value: CauseNas) -> Self {
            Self::nas(value)
        }
    }
    impl From<CauseProtocol> for Cause {
        fn from(value: CauseProtocol) -> Self {
            Self::protocol(value)
        }
    }
    impl From<CauseMisc> for Cause {
        fn from(value: CauseMisc) -> Self {
            Self::misc(value)
        }
    }
    impl From<ProtocolIEField> for Cause {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseMisc {
        #[rasn(identifier = "control-processing-overload")]
        control_processing_overload = 0,
        #[rasn(identifier = "not-enough-user-plane-processing-resources")]
        not_enough_user_plane_processing_resources = 1,
        #[rasn(identifier = "hardware-failure")]
        hardware_failure = 2,
        #[rasn(identifier = "om-intervention")]
        om_intervention = 3,
        #[rasn(identifier = "unknown-PLMN-or-SNPN")]
        unknown_PLMN_or_SNPN = 4,
        unspecified = 5,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseNas {
        #[rasn(identifier = "normal-release")]
        normal_release = 0,
        #[rasn(identifier = "authentication-failure")]
        authentication_failure = 1,
        deregister = 2,
        unspecified = 3,
        #[rasn(extension_addition, identifier = "uE-not-in-PLMN-serving-area")]
        uE_not_in_PLMN_serving_area = 4,
        #[rasn(extension_addition, identifier = "mobile-IAB-not-authorized")]
        mobile_IAB_not_authorized = 5,
        #[rasn(extension_addition, identifier = "iAB-not-authorized")]
        iAB_not_authorized = 6,
        #[rasn(extension_addition, identifier = "no-aiot-NAS-response")]
        no_aiot_NAS_response = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseProtocol {
        #[rasn(identifier = "transfer-syntax-error")]
        transfer_syntax_error = 0,
        #[rasn(identifier = "abstract-syntax-error-reject")]
        abstract_syntax_error_reject = 1,
        #[rasn(identifier = "abstract-syntax-error-ignore-and-notify")]
        abstract_syntax_error_ignore_and_notify = 2,
        #[rasn(identifier = "message-not-compatible-with-receiver-state")]
        message_not_compatible_with_receiver_state = 3,
        #[rasn(identifier = "semantic-error")]
        semantic_error = 4,
        #[rasn(identifier = "abstract-syntax-error-falsely-constructed-message")]
        abstract_syntax_error_falsely_constructed_message = 5,
        unspecified = 6,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseRadioNetwork {
        unspecified = 0,
        #[rasn(identifier = "txnrelocoverall-expiry")]
        txnrelocoverall_expiry = 1,
        #[rasn(identifier = "successful-handover")]
        successful_handover = 2,
        #[rasn(identifier = "release-due-to-ngran-generated-reason")]
        release_due_to_ngran_generated_reason = 3,
        #[rasn(identifier = "release-due-to-5gc-generated-reason")]
        release_due_to_5gc_generated_reason = 4,
        #[rasn(identifier = "handover-cancelled")]
        handover_cancelled = 5,
        #[rasn(identifier = "partial-handover")]
        partial_handover = 6,
        #[rasn(identifier = "ho-failure-in-target-5GC-ngran-node-or-target-system")]
        ho_failure_in_target_5GC_ngran_node_or_target_system = 7,
        #[rasn(identifier = "ho-target-not-allowed")]
        ho_target_not_allowed = 8,
        #[rasn(identifier = "tngrelocoverall-expiry")]
        tngrelocoverall_expiry = 9,
        #[rasn(identifier = "tngrelocprep-expiry")]
        tngrelocprep_expiry = 10,
        #[rasn(identifier = "cell-not-available")]
        cell_not_available = 11,
        #[rasn(identifier = "unknown-targetID")]
        unknown_targetID = 12,
        #[rasn(identifier = "no-radio-resources-available-in-target-cell")]
        no_radio_resources_available_in_target_cell = 13,
        #[rasn(identifier = "unknown-local-UE-NGAP-ID")]
        unknown_local_UE_NGAP_ID = 14,
        #[rasn(identifier = "inconsistent-remote-UE-NGAP-ID")]
        inconsistent_remote_UE_NGAP_ID = 15,
        #[rasn(identifier = "handover-desirable-for-radio-reason")]
        handover_desirable_for_radio_reason = 16,
        #[rasn(identifier = "time-critical-handover")]
        time_critical_handover = 17,
        #[rasn(identifier = "resource-optimisation-handover")]
        resource_optimisation_handover = 18,
        #[rasn(identifier = "reduce-load-in-serving-cell")]
        reduce_load_in_serving_cell = 19,
        #[rasn(identifier = "user-inactivity")]
        user_inactivity = 20,
        #[rasn(identifier = "radio-connection-with-ue-lost")]
        radio_connection_with_ue_lost = 21,
        #[rasn(identifier = "radio-resources-not-available")]
        radio_resources_not_available = 22,
        #[rasn(identifier = "invalid-qos-combination")]
        invalid_qos_combination = 23,
        #[rasn(identifier = "failure-in-radio-interface-procedure")]
        failure_in_radio_interface_procedure = 24,
        #[rasn(identifier = "interaction-with-other-procedure")]
        interaction_with_other_procedure = 25,
        #[rasn(identifier = "unknown-PDU-session-ID")]
        unknown_PDU_session_ID = 26,
        #[rasn(identifier = "unkown-qos-flow-ID")]
        unkown_qos_flow_ID = 27,
        #[rasn(identifier = "multiple-PDU-session-ID-instances")]
        multiple_PDU_session_ID_instances = 28,
        #[rasn(identifier = "multiple-qos-flow-ID-instances")]
        multiple_qos_flow_ID_instances = 29,
        #[rasn(identifier = "encryption-and-or-integrity-protection-algorithms-not-supported")]
        encryption_and_or_integrity_protection_algorithms_not_supported = 30,
        #[rasn(identifier = "ng-intra-system-handover-triggered")]
        ng_intra_system_handover_triggered = 31,
        #[rasn(identifier = "ng-inter-system-handover-triggered")]
        ng_inter_system_handover_triggered = 32,
        #[rasn(identifier = "xn-handover-triggered")]
        xn_handover_triggered = 33,
        #[rasn(identifier = "not-supported-5QI-value")]
        not_supported_5QI_value = 34,
        #[rasn(identifier = "ue-context-transfer")]
        ue_context_transfer = 35,
        #[rasn(identifier = "ims-voice-eps-fallback-or-rat-fallback-triggered")]
        ims_voice_eps_fallback_or_rat_fallback_triggered = 36,
        #[rasn(identifier = "up-integrity-protection-not-possible")]
        up_integrity_protection_not_possible = 37,
        #[rasn(identifier = "up-confidentiality-protection-not-possible")]
        up_confidentiality_protection_not_possible = 38,
        #[rasn(identifier = "slice-not-supported")]
        slice_not_supported = 39,
        #[rasn(identifier = "ue-in-rrc-inactive-state-not-reachable")]
        ue_in_rrc_inactive_state_not_reachable = 40,
        redirection = 41,
        #[rasn(identifier = "resources-not-available-for-the-slice")]
        resources_not_available_for_the_slice = 42,
        #[rasn(identifier = "ue-max-integrity-protected-data-rate-reason")]
        ue_max_integrity_protected_data_rate_reason = 43,
        #[rasn(identifier = "release-due-to-cn-detected-mobility")]
        release_due_to_cn_detected_mobility = 44,
        #[rasn(extension_addition, identifier = "n26-interface-not-available")]
        n26_interface_not_available = 45,
        #[rasn(extension_addition, identifier = "release-due-to-pre-emption")]
        release_due_to_pre_emption = 46,
        #[rasn(
            extension_addition,
            identifier = "multiple-location-reporting-reference-ID-instances"
        )]
        multiple_location_reporting_reference_ID_instances = 47,
        #[rasn(extension_addition, identifier = "rsn-not-available-for-the-up")]
        rsn_not_available_for_the_up = 48,
        #[rasn(extension_addition, identifier = "npn-access-denied")]
        npn_access_denied = 49,
        #[rasn(extension_addition, identifier = "cag-only-access-denied")]
        cag_only_access_denied = 50,
        #[rasn(extension_addition, identifier = "insufficient-ue-capabilities")]
        insufficient_ue_capabilities = 51,
        #[rasn(extension_addition, identifier = "redcap-ue-not-supported")]
        redcap_ue_not_supported = 52,
        #[rasn(extension_addition, identifier = "unknown-MBS-Session-ID")]
        unknown_MBS_Session_ID = 53,
        #[rasn(
            extension_addition,
            identifier = "indicated-MBS-session-area-information-not-served-by-the-gNB"
        )]
        indicated_MBS_session_area_information_not_served_by_the_gNB = 54,
        #[rasn(
            extension_addition,
            identifier = "inconsistent-slice-info-for-the-session"
        )]
        inconsistent_slice_info_for_the_session = 55,
        #[rasn(
            extension_addition,
            identifier = "misaligned-association-for-multicast-unicast"
        )]
        misaligned_association_for_multicast_unicast = 56,
        #[rasn(extension_addition, identifier = "eredcap-ue-not-supported")]
        eredcap_ue_not_supported = 57,
        #[rasn(extension_addition, identifier = "two-rx-xr-ue-not-supported")]
        two_rx_xr_ue_not_supported = 58,
        #[rasn(
            extension_addition,
            identifier = "aerial-ue-flight-information-reporting-initiation-failure"
        )]
        aerial_ue_flight_information_reporting_initiation_failure = 59,
        #[rasn(extension_addition, identifier = "unknown-RAN-AIoT-Device-NGAP-ID")]
        unknown_RAN_AIoT_Device_NGAP_ID = 60,
        #[rasn(
            extension_addition,
            identifier = "requested-AIoT-service-area-information-not-served-by-the-gNB"
        )]
        requested_AIoT_service_area_information_not_served_by_the_gNB = 61,
        #[rasn(extension_addition, identifier = "unknown-AIoT-session")]
        unknown_AIoT_session = 62,
        #[rasn(extension_addition, identifier = "aiot-device-not-reachable")]
        aiot_device_not_reachable = 63,
        #[rasn(extension_addition, identifier = "multiple-AIoT-session-ID-instances")]
        multiple_AIoT_session_ID_instances = 64,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseTransport {
        #[rasn(identifier = "transport-resource-unavailable")]
        transport_resource_unavailable = 0,
        unspecified = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Cell-CAGInformation")]
    #[non_exhaustive]
    pub struct CellCAGInformation {
        #[rasn(identifier = "nGRAN-CGI")]
        pub n_gran_cgi: NGRANCGI,
        #[rasn(identifier = "cellCAGList")]
        pub cell_caglist: CellCAGList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellCAGInformation {
        pub fn new(
            n_gran_cgi: NGRANCGI,
            cell_caglist: CellCAGList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cgi,
                cell_caglist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CellBasedMDT-EUTRA")]
    #[non_exhaustive]
    pub struct CellBasedMDTEUTRA {
        #[rasn(identifier = "cellIdListforMDT")]
        pub cell_id_listfor_mdt: CellIdListforMDTEUTRA,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellBasedMDTEUTRA {
        pub fn new(
            cell_id_listfor_mdt: CellIdListforMDTEUTRA,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cell_id_listfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CellBasedMDT-NR")]
    #[non_exhaustive]
    pub struct CellBasedMDTNR {
        #[rasn(identifier = "cellIdListforMDT")]
        pub cell_id_listfor_mdt: CellIdListforMDTNR,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellBasedMDTNR {
        pub fn new(
            cell_id_listfor_mdt: CellIdListforMDTNR,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cell_id_listfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CellBasedQMC {
        #[rasn(identifier = "cellIdListforQMC")]
        pub cell_id_listfor_qmc: CellIdListforQMC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellBasedQMC {
        pub fn new(
            cell_id_listfor_qmc: CellIdListforQMC,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cell_id_listfor_qmc,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct CellCAGList(pub SequenceOf<CAGID>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CellIDBroadcastEUTRA(pub SequenceOf<CellIDBroadcastEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CellIDBroadcastEUTRA-Item")]
    #[non_exhaustive]
    pub struct CellIDBroadcastEUTRAItem {
        #[rasn(identifier = "eUTRA-CGI")]
        pub e_utra_cgi: EUTRACGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellIDBroadcastEUTRAItem {
        pub fn new(
            e_utra_cgi: EUTRACGI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CellIDBroadcastNR(pub SequenceOf<CellIDBroadcastNRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CellIDBroadcastNR-Item")]
    #[non_exhaustive]
    pub struct CellIDBroadcastNRItem {
        #[rasn(identifier = "nR-CGI")]
        pub n_r_cgi: NRCGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellIDBroadcastNRItem {
        pub fn new(n_r_cgi: NRCGI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                n_r_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CellIDCancelledEUTRA(pub SequenceOf<CellIDCancelledEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CellIDCancelledEUTRA-Item")]
    #[non_exhaustive]
    pub struct CellIDCancelledEUTRAItem {
        #[rasn(identifier = "eUTRA-CGI")]
        pub e_utra_cgi: EUTRACGI,
        #[rasn(identifier = "numberOfBroadcasts")]
        pub number_of_broadcasts: NumberOfBroadcasts,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellIDCancelledEUTRAItem {
        pub fn new(
            e_utra_cgi: EUTRACGI,
            number_of_broadcasts: NumberOfBroadcasts,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_cgi,
                number_of_broadcasts,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CellIDCancelledNR(pub SequenceOf<CellIDCancelledNRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CellIDCancelledNR-Item")]
    #[non_exhaustive]
    pub struct CellIDCancelledNRItem {
        #[rasn(identifier = "nR-CGI")]
        pub n_r_cgi: NRCGI,
        #[rasn(identifier = "numberOfBroadcasts")]
        pub number_of_broadcasts: NumberOfBroadcasts,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellIDCancelledNRItem {
        pub fn new(
            n_r_cgi: NRCGI,
            number_of_broadcasts: NumberOfBroadcasts,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_r_cgi,
                number_of_broadcasts,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum CellIDListForRestart {
        #[rasn(identifier = "eUTRA-CGIListforRestart")]
        eUTRA_CGIListforRestart(EUTRACGIList),
        #[rasn(identifier = "nR-CGIListforRestart")]
        nR_CGIListforRestart(NRCGIList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<EUTRACGIList> for CellIDListForRestart {
        fn from(value: EUTRACGIList) -> Self {
            Self::eUTRA_CGIListforRestart(value)
        }
    }
    impl From<NRCGIList> for CellIDListForRestart {
        fn from(value: NRCGIList) -> Self {
            Self::nR_CGIListforRestart(value)
        }
    }
    impl From<ProtocolIEField> for CellIDListForRestart {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"), identifier = "CellIdListforMDT-EUTRA")]
    pub struct CellIdListforMDTEUTRA(pub SequenceOf<EUTRACGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"), identifier = "CellIdListforMDT-NR")]
    pub struct CellIdListforMDTNR(pub SequenceOf<NRCGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct CellIdListforQMC(pub SequenceOf<NGRANCGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CellSize {
        verysmall = 0,
        small = 1,
        medium = 2,
        large = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CellType {
        #[rasn(identifier = "cellSize")]
        pub cell_size: CellSize,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CellType {
        pub fn new(
            cell_size: CellSize,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cell_size,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16384"))]
    pub struct CellsToActivateList(pub SequenceOf<NGRANCGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum ClockAccuracy {
        #[rasn(value("1..=40000000", extensible))]
        clockAccuracyValue(Integer),
        #[rasn(value("32..=47", extensible))]
        clockAccuracyIndex(Integer),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<ProtocolIEField> for ClockAccuracy {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ClockQualityAcceptanceCriteriaTraceabletoUTC {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ClockQualityAcceptanceCriteriaTraceabletoGNSS {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ClockQualityAcceptanceCriteria {
        #[rasn(size("8", extensible), identifier = "synchronisationState")]
        pub synchronisation_state: Option<BitString>,
        #[rasn(identifier = "traceabletoUTC")]
        pub traceableto_utc: Option<ClockQualityAcceptanceCriteriaTraceabletoUTC>,
        #[rasn(identifier = "traceabletoGNSS")]
        pub traceableto_gnss: Option<ClockQualityAcceptanceCriteriaTraceabletoGNSS>,
        #[rasn(size("16"), identifier = "clockFrequencyStability")]
        pub clock_frequency_stability: Option<BitString>,
        #[rasn(value("1..=40000000", extensible), identifier = "clockAccuracy")]
        pub clock_accuracy: Option<Integer>,
        #[rasn(size("16", extensible), identifier = "parentTImeSource")]
        pub parent_time_source: Option<BitString>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ClockQualityAcceptanceCriteria {
        pub fn new(
            synchronisation_state: Option<BitString>,
            traceableto_utc: Option<ClockQualityAcceptanceCriteriaTraceabletoUTC>,
            traceableto_gnss: Option<ClockQualityAcceptanceCriteriaTraceabletoGNSS>,
            clock_frequency_stability: Option<BitString>,
            clock_accuracy: Option<Integer>,
            parent_time_source: Option<BitString>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                synchronisation_state,
                traceableto_utc,
                traceableto_gnss,
                clock_frequency_stability,
                clock_accuracy,
                parent_time_source,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ClockQualityAcceptanceIndication {
        #[rasn(identifier = "clockQualityAcceptanceCriteria")]
        pub clock_quality_acceptance_criteria: ClockQualityAcceptanceCriteria,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ClockQualityAcceptanceIndication {
        pub fn new(
            clock_quality_acceptance_criteria: ClockQualityAcceptanceCriteria,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                clock_quality_acceptance_criteria,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum ClockQualityDetailLevel {
        clockQualityMetrics(()),
        clockQualityAcceptanceIndication(ClockQualityAcceptanceIndication),
        #[rasn(identifier = "choice-extensions")]
        choice_extensions(ProtocolIEField),
    }
    impl From<()> for ClockQualityDetailLevel {
        fn from(value: ()) -> Self {
            Self::clockQualityMetrics(value)
        }
    }
    impl From<ClockQualityAcceptanceIndication> for ClockQualityDetailLevel {
        fn from(value: ClockQualityAcceptanceIndication) -> Self {
            Self::clockQualityAcceptanceIndication(value)
        }
    }
    impl From<ProtocolIEField> for ClockQualityDetailLevel {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ClockQualityReportingControlInfo {
        #[rasn(identifier = "clockQualityDetailLevel")]
        pub clock_quality_detail_level: ClockQualityDetailLevel,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ClockQualityReportingControlInfo {
        pub fn new(
            clock_quality_detail_level: ClockQualityDetailLevel,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                clock_quality_detail_level,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CommServiceType {
        #[rasn(identifier = "mbs-broadcast")]
        mbs_broadcast = 0,
        #[rasn(identifier = "mbs-multicast")]
        mbs_multicast = 1,
        #[rasn(extension_addition)]
        unicast = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CommandFailureTransfer {
        #[rasn(identifier = "correlationIdentifier")]
        pub correlation_identifier: AIoTCorrelationIdentifier,
        #[rasn(identifier = "rAN-AIOT-Device-NGAP-ID")]
        pub r_an_aiot_device_ngap_id: RANAIOTDeviceNGAPID,
        pub cause: Cause,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CommandFailureTransfer {
        pub fn new(
            correlation_identifier: AIoTCorrelationIdentifier,
            r_an_aiot_device_ngap_id: RANAIOTDeviceNGAPID,
            cause: Cause,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                correlation_identifier,
                r_an_aiot_device_ngap_id,
                cause,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CommandRequestTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl CommandRequestTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CommandResponseTransfer {
        #[rasn(identifier = "correlationIdentifier")]
        pub correlation_identifier: AIoTCorrelationIdentifier,
        #[rasn(identifier = "rAN-AIOT-Device-NGAP-ID")]
        pub r_an_aiot_device_ngap_id: RANAIOTDeviceNGAPID,
        #[rasn(identifier = "aIoT-NASPDU")]
        pub a_io_t_naspdu: AIoTNASPDU,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CommandResponseTransfer {
        pub fn new(
            correlation_identifier: AIoTCorrelationIdentifier,
            r_an_aiot_device_ngap_id: RANAIOTDeviceNGAPID,
            a_io_t_naspdu: AIoTNASPDU,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                correlation_identifier,
                r_an_aiot_device_ngap_id,
                a_io_t_naspdu,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct CommonNetworkInstance(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "CompletedCellsInEAI-EUTRA")]
    pub struct CompletedCellsInEAIEUTRA(pub SequenceOf<CompletedCellsInEAIEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CompletedCellsInEAI-EUTRA-Item")]
    #[non_exhaustive]
    pub struct CompletedCellsInEAIEUTRAItem {
        #[rasn(identifier = "eUTRA-CGI")]
        pub e_utra_cgi: EUTRACGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CompletedCellsInEAIEUTRAItem {
        pub fn new(
            e_utra_cgi: EUTRACGI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "CompletedCellsInEAI-NR")]
    pub struct CompletedCellsInEAINR(pub SequenceOf<CompletedCellsInEAINRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CompletedCellsInEAI-NR-Item")]
    #[non_exhaustive]
    pub struct CompletedCellsInEAINRItem {
        #[rasn(identifier = "nR-CGI")]
        pub n_r_cgi: NRCGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CompletedCellsInEAINRItem {
        pub fn new(n_r_cgi: NRCGI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                n_r_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "CompletedCellsInTAI-EUTRA")]
    pub struct CompletedCellsInTAIEUTRA(pub SequenceOf<CompletedCellsInTAIEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CompletedCellsInTAI-EUTRA-Item")]
    #[non_exhaustive]
    pub struct CompletedCellsInTAIEUTRAItem {
        #[rasn(identifier = "eUTRA-CGI")]
        pub e_utra_cgi: EUTRACGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CompletedCellsInTAIEUTRAItem {
        pub fn new(
            e_utra_cgi: EUTRACGI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "CompletedCellsInTAI-NR")]
    pub struct CompletedCellsInTAINR(pub SequenceOf<CompletedCellsInTAINRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CompletedCellsInTAI-NR-Item")]
    #[non_exhaustive]
    pub struct CompletedCellsInTAINRItem {
        #[rasn(identifier = "nR-CGI")]
        pub n_r_cgi: NRCGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CompletedCellsInTAINRItem {
        pub fn new(n_r_cgi: NRCGI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                n_r_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CompositeAvailableCapacity {
        #[rasn(value("1..=100", extensible), identifier = "cellCapacityClassValue")]
        pub cell_capacity_class_value: Option<Integer>,
        #[rasn(value("0..=100"), identifier = "capacityValue")]
        pub capacity_value: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CompositeAvailableCapacity {
        pub fn new(
            cell_capacity_class_value: Option<Integer>,
            capacity_value: u8,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cell_capacity_class_value,
                capacity_value,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ConcurrentWarningMessageInd {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ConfidentialityProtectionIndication {
        required = 0,
        preferred = 1,
        #[rasn(identifier = "not-needed")]
        not_needed = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ConfidentialityProtectionResult {
        performed = 0,
        #[rasn(identifier = "not-performed")]
        not_performed = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct ConfiguredNSSAI(pub FixedOctetString<128usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ConfiguredTACIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CongestionInformationRequest {
        ul = 0,
        dl = 1,
        both = 2,
        stop = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CoreNetworkAssistanceInformationForInactive {
        #[rasn(identifier = "uEIdentityIndexValue")]
        pub u_eidentity_index_value: UEIdentityIndexValue,
        #[rasn(identifier = "uESpecificDRX")]
        pub u_especific_drx: Option<PagingDRX>,
        #[rasn(identifier = "periodicRegistrationUpdateTimer")]
        pub periodic_registration_update_timer: PeriodicRegistrationUpdateTimer,
        #[rasn(identifier = "mICOModeIndication")]
        pub m_icomode_indication: Option<MICOModeIndication>,
        #[rasn(identifier = "tAIListForInactive")]
        pub t_ailist_for_inactive: TAIListForInactive,
        #[rasn(identifier = "expectedUEBehaviour")]
        pub expected_uebehaviour: Option<ExpectedUEBehaviour>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CoreNetworkAssistanceInformationForInactive {
        pub fn new(
            u_eidentity_index_value: UEIdentityIndexValue,
            u_especific_drx: Option<PagingDRX>,
            periodic_registration_update_timer: PeriodicRegistrationUpdateTimer,
            m_icomode_indication: Option<MICOModeIndication>,
            t_ailist_for_inactive: TAIListForInactive,
            expected_uebehaviour: Option<ExpectedUEBehaviour>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_eidentity_index_value,
                u_especific_drx,
                periodic_registration_update_timer,
                m_icomode_indication,
                t_ailist_for_inactive,
                expected_uebehaviour,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct CoverageEnhancementLevel(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CriticalityDiagnostics {
        #[rasn(identifier = "procedureCode")]
        pub procedure_code: Option<ProcedureCode>,
        #[rasn(identifier = "triggeringMessage")]
        pub triggering_message: Option<TriggeringMessage>,
        #[rasn(identifier = "procedureCriticality")]
        pub procedure_criticality: Option<Criticality>,
        #[rasn(identifier = "iEsCriticalityDiagnostics")]
        pub i_es_criticality_diagnostics: Option<CriticalityDiagnosticsIEList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CriticalityDiagnostics {
        pub fn new(
            procedure_code: Option<ProcedureCode>,
            triggering_message: Option<TriggeringMessage>,
            procedure_criticality: Option<Criticality>,
            i_es_criticality_diagnostics: Option<CriticalityDiagnosticsIEList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                procedure_code,
                triggering_message,
                procedure_criticality,
                i_es_criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CriticalityDiagnostics-IE-Item")]
    #[non_exhaustive]
    pub struct CriticalityDiagnosticsIEItem {
        #[rasn(identifier = "iECriticality")]
        pub i_ecriticality: Criticality,
        #[rasn(identifier = "iE-ID")]
        pub i_e_id: ProtocolIEID,
        #[rasn(identifier = "typeOfError")]
        pub type_of_error: TypeOfError,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl CriticalityDiagnosticsIEItem {
        pub fn new(
            i_ecriticality: Criticality,
            i_e_id: ProtocolIEID,
            type_of_error: TypeOfError,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                i_ecriticality,
                i_e_id,
                type_of_error,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=256"),
        identifier = "CriticalityDiagnostics-IE-List"
    )]
    pub struct CriticalityDiagnosticsIEList(pub SequenceOf<CriticalityDiagnosticsIEItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DAPSRequestInfoDAPSIndicator {
        #[rasn(identifier = "daps-ho-required")]
        daps_ho_required = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DAPSRequestInfo {
        #[rasn(identifier = "dAPSIndicator")]
        pub d_apsindicator: DAPSRequestInfoDAPSIndicator,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl DAPSRequestInfo {
        pub fn new(
            d_apsindicator: DAPSRequestInfoDAPSIndicator,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_apsindicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DAPSResponseInfoDapsresponseindicator {
        #[rasn(identifier = "daps-ho-accepted")]
        daps_ho_accepted = 0,
        #[rasn(identifier = "daps-ho-not-accepted")]
        daps_ho_not_accepted = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DAPSResponseInfo {
        pub dapsresponseindicator: DAPSResponseInfoDapsresponseindicator,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl DAPSResponseInfo {
        pub fn new(
            dapsresponseindicator: DAPSResponseInfoDapsresponseindicator,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                dapsresponseindicator,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DAPSResponseInfoItem {
        #[rasn(identifier = "dRB-ID")]
        pub d_rb_id: DRBID,
        #[rasn(identifier = "dAPSResponseInfo")]
        pub d_apsresponse_info: DAPSResponseInfo,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DAPSResponseInfoItem {
        pub fn new(
            d_rb_id: DRBID,
            d_apsresponse_info: DAPSResponseInfo,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_rb_id,
                d_apsresponse_info,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct DAPSResponseInfoList(pub SequenceOf<DAPSResponseInfoItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DL-CP-SecurityInformation")]
    #[non_exhaustive]
    pub struct DLCPSecurityInformation {
        #[rasn(identifier = "dl-NAS-MAC")]
        pub dl_nas_mac: DLNASMAC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl DLCPSecurityInformation {
        pub fn new(
            dl_nas_mac: DLNASMAC,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                dl_nas_mac,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "DL-NAS-MAC")]
    pub struct DLNASMAC(pub FixedBitString<16usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "DL-NGU-TNLInformationReused")]
    #[non_exhaustive]
    pub enum DLNGUTNLInformationReused {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "DL-Signalling")]
    #[non_exhaustive]
    pub enum DLSignalling {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum DLCountChoice {
        count12bits(COUNTValueForPDCPSN12),
        count18bits(COUNTValueForPDCPSN18),
        #[rasn(identifier = "choice-extension")]
        choice_extension(ProtocolIEField),
    }
    impl From<COUNTValueForPDCPSN12> for DLCountChoice {
        fn from(value: COUNTValueForPDCPSN12) -> Self {
            Self::count12bits(value)
        }
    }
    impl From<COUNTValueForPDCPSN18> for DLCountChoice {
        fn from(value: COUNTValueForPDCPSN18) -> Self {
            Self::count18bits(value)
        }
    }
    impl From<ProtocolIEField> for DLCountChoice {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_extension(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DLDiscarding {
        #[rasn(identifier = "dRBsSubjectToDLDiscarding")]
        pub d_rbs_subject_to_dldiscarding: DRBsSubjectToDLDiscardingList,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DLDiscarding {
        pub fn new(
            d_rbs_subject_to_dldiscarding: DRBsSubjectToDLDiscardingList,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_rbs_subject_to_dldiscarding,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DLForwarding {
        #[rasn(identifier = "dl-forwarding-proposed")]
        dl_forwarding_proposed = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DLPDUSetInformationMarkingSupportIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "DRB-ID", value("1..=32", extensible))]
    pub struct DRBID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum DRBStatusDL {
        dRBStatusDL12(DRBStatusDL12),
        dRBStatusDL18(DRBStatusDL18),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<DRBStatusDL12> for DRBStatusDL {
        fn from(value: DRBStatusDL12) -> Self {
            Self::dRBStatusDL12(value)
        }
    }
    impl From<DRBStatusDL18> for DRBStatusDL {
        fn from(value: DRBStatusDL18) -> Self {
            Self::dRBStatusDL18(value)
        }
    }
    impl From<ProtocolIEField> for DRBStatusDL {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DRBStatusDL12 {
        #[rasn(identifier = "dL-COUNTValue")]
        pub d_l_countvalue: COUNTValueForPDCPSN12,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DRBStatusDL12 {
        pub fn new(
            d_l_countvalue: COUNTValueForPDCPSN12,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_l_countvalue,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DRBStatusDL18 {
        #[rasn(identifier = "dL-COUNTValue")]
        pub d_l_countvalue: COUNTValueForPDCPSN18,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DRBStatusDL18 {
        pub fn new(
            d_l_countvalue: COUNTValueForPDCPSN18,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_l_countvalue,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum DRBStatusUL {
        dRBStatusUL12(DRBStatusUL12),
        dRBStatusUL18(DRBStatusUL18),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<DRBStatusUL12> for DRBStatusUL {
        fn from(value: DRBStatusUL12) -> Self {
            Self::dRBStatusUL12(value)
        }
    }
    impl From<DRBStatusUL18> for DRBStatusUL {
        fn from(value: DRBStatusUL18) -> Self {
            Self::dRBStatusUL18(value)
        }
    }
    impl From<ProtocolIEField> for DRBStatusUL {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DRBStatusUL12 {
        #[rasn(identifier = "uL-COUNTValue")]
        pub u_l_countvalue: COUNTValueForPDCPSN12,
        #[rasn(size("1..=2048"), identifier = "receiveStatusOfUL-PDCP-SDUs")]
        pub receive_status_of_ul_pdcp_sdus: Option<BitString>,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DRBStatusUL12 {
        pub fn new(
            u_l_countvalue: COUNTValueForPDCPSN12,
            receive_status_of_ul_pdcp_sdus: Option<BitString>,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_l_countvalue,
                receive_status_of_ul_pdcp_sdus,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DRBStatusUL18 {
        #[rasn(identifier = "uL-COUNTValue")]
        pub u_l_countvalue: COUNTValueForPDCPSN18,
        #[rasn(size("1..=131072"), identifier = "receiveStatusOfUL-PDCP-SDUs")]
        pub receive_status_of_ul_pdcp_sdus: Option<BitString>,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DRBStatusUL18 {
        pub fn new(
            u_l_countvalue: COUNTValueForPDCPSN18,
            receive_status_of_ul_pdcp_sdus: Option<BitString>,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_l_countvalue,
                receive_status_of_ul_pdcp_sdus,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DRBsSubjectToDLDiscarding-Item")]
    #[non_exhaustive]
    pub struct DRBsSubjectToDLDiscardingItem {
        #[rasn(identifier = "drbID")]
        pub drb_id: DRBID,
        #[rasn(identifier = "dlCount")]
        pub dl_count: DLCountChoice,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DRBsSubjectToDLDiscardingItem {
        pub fn new(
            drb_id: DRBID,
            dl_count: DLCountChoice,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                drb_id,
                dl_count,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "DRBsSubjectToDLDiscarding-List"
    )]
    pub struct DRBsSubjectToDLDiscardingList(pub SequenceOf<DRBsSubjectToDLDiscardingItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DRBsSubjectToEarlyStatusTransfer-Item")]
    #[non_exhaustive]
    pub struct DRBsSubjectToEarlyStatusTransferItem {
        #[rasn(identifier = "dRB-ID")]
        pub d_rb_id: DRBID,
        #[rasn(identifier = "firstDLCOUNT")]
        pub first_dlcount: DRBStatusDL,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DRBsSubjectToEarlyStatusTransferItem {
        pub fn new(
            d_rb_id: DRBID,
            first_dlcount: DRBStatusDL,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_rb_id,
                first_dlcount,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "DRBsSubjectToEarlyStatusTransfer-List"
    )]
    pub struct DRBsSubjectToEarlyStatusTransferList(
        pub SequenceOf<DRBsSubjectToEarlyStatusTransferItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DRBsSubjectToStatusTransferItem {
        #[rasn(identifier = "dRB-ID")]
        pub d_rb_id: DRBID,
        #[rasn(identifier = "dRBStatusUL")]
        pub d_rbstatus_ul: DRBStatusUL,
        #[rasn(identifier = "dRBStatusDL")]
        pub d_rbstatus_dl: DRBStatusDL,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl DRBsSubjectToStatusTransferItem {
        pub fn new(
            d_rb_id: DRBID,
            d_rbstatus_ul: DRBStatusUL,
            d_rbstatus_dl: DRBStatusDL,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_rb_id,
                d_rbstatus_ul,
                d_rbstatus_dl,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct DRBsSubjectToStatusTransferList(pub SequenceOf<DRBsSubjectToStatusTransferItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DRBsToQosFlowsMappingItem {
        #[rasn(identifier = "dRB-ID")]
        pub d_rb_id: DRBID,
        #[rasn(identifier = "associatedQosFlowList")]
        pub associated_qos_flow_list: AssociatedQosFlowList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl DRBsToQosFlowsMappingItem {
        pub fn new(
            d_rb_id: DRBID,
            associated_qos_flow_list: AssociatedQosFlowList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_rb_id,
                associated_qos_flow_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct DRBsToQosFlowsMappingList(pub SequenceOf<DRBsToQosFlowsMappingItem>);
    #[doc = " D"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct DataCodingScheme(pub FixedBitString<8usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DataForwardingAccepted {
        #[rasn(identifier = "data-forwarding-accepted")]
        data_forwarding_accepted = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DataForwardingNotPossible {
        #[rasn(identifier = "data-forwarding-not-possible")]
        data_forwarding_not_possible = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DataForwardingResponseDRBItem {
        #[rasn(identifier = "dRB-ID")]
        pub d_rb_id: DRBID,
        #[rasn(identifier = "dLForwardingUP-TNLInformation")]
        pub d_lforwarding_up_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "uLForwardingUP-TNLInformation")]
        pub u_lforwarding_up_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl DataForwardingResponseDRBItem {
        pub fn new(
            d_rb_id: DRBID,
            d_lforwarding_up_tnlinformation: Option<UPTransportLayerInformation>,
            u_lforwarding_up_tnlinformation: Option<UPTransportLayerInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_rb_id,
                d_lforwarding_up_tnlinformation,
                u_lforwarding_up_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct DataForwardingResponseDRBList(pub SequenceOf<DataForwardingResponseDRBItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct DataForwardingResponseERABList(pub SequenceOf<DataForwardingResponseERABListItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DataForwardingResponseERABListItem {
        #[rasn(identifier = "e-RAB-ID")]
        pub e_rab_id: ERABID,
        #[rasn(identifier = "dLForwardingUP-TNLInformation")]
        pub d_lforwarding_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl DataForwardingResponseERABListItem {
        pub fn new(
            e_rab_id: ERABID,
            d_lforwarding_up_tnlinformation: UPTransportLayerInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_rab_id,
                d_lforwarding_up_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DelayCritical {
        #[rasn(identifier = "delay-critical")]
        delay_critical = 0,
        #[rasn(identifier = "non-delay-critical")]
        non_delay_critical = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DirectForwardingPathAvailability {
        #[rasn(identifier = "direct-path-available")]
        direct_path_available = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct Dynamic5QIDescriptor {
        #[rasn(identifier = "priorityLevelQos")]
        pub priority_level_qos: PriorityLevelQos,
        #[rasn(identifier = "packetDelayBudget")]
        pub packet_delay_budget: PacketDelayBudget,
        #[rasn(identifier = "packetErrorRate")]
        pub packet_error_rate: PacketErrorRate,
        #[rasn(identifier = "fiveQI")]
        pub five_qi: Option<FiveQI>,
        #[rasn(identifier = "delayCritical")]
        pub delay_critical: Option<DelayCritical>,
        #[rasn(identifier = "averagingWindow")]
        pub averaging_window: Option<AveragingWindow>,
        #[rasn(identifier = "maximumDataBurstVolume")]
        pub maximum_data_burst_volume: Option<MaximumDataBurstVolume>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl Dynamic5QIDescriptor {
        pub fn new(
            priority_level_qos: PriorityLevelQos,
            packet_delay_budget: PacketDelayBudget,
            packet_error_rate: PacketErrorRate,
            five_qi: Option<FiveQI>,
            delay_critical: Option<DelayCritical>,
            averaging_window: Option<AveragingWindow>,
            maximum_data_burst_volume: Option<MaximumDataBurstVolume>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                priority_level_qos,
                packet_delay_budget,
                packet_error_rate,
                five_qi,
                delay_critical,
                averaging_window,
                maximum_data_burst_volume,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "E-RAB-ID", value("0..=15", extensible))]
    pub struct ERABID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "E-RABInformationItem")]
    #[non_exhaustive]
    pub struct ERABInformationItem {
        #[rasn(identifier = "e-RAB-ID")]
        pub e_rab_id: ERABID,
        #[rasn(identifier = "dLForwarding")]
        pub d_lforwarding: Option<DLForwarding>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ERABInformationItem {
        pub fn new(
            e_rab_id: ERABID,
            d_lforwarding: Option<DLForwarding>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_rab_id,
                d_lforwarding,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "E-RABInformationList")]
    pub struct ERABInformationList(pub SequenceOf<ERABInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ECNMarkingAtRANRequest {
        ul = 0,
        dl = 1,
        both = 2,
        stop = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ECNMarkingAtUPFRequest {
        ul = 0,
        dl = 1,
        both = 2,
        stop = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum ECNMarkingorCongestionInformationReportingRequest {
        eCNMarkingAtRANRequest(ECNMarkingAtRANRequest),
        eCNMarkingAtUPFRequest(ECNMarkingAtUPFRequest),
        congestionInformationRequest(CongestionInformationRequest),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<ECNMarkingAtRANRequest> for ECNMarkingorCongestionInformationReportingRequest {
        fn from(value: ECNMarkingAtRANRequest) -> Self {
            Self::eCNMarkingAtRANRequest(value)
        }
    }
    impl From<ECNMarkingAtUPFRequest> for ECNMarkingorCongestionInformationReportingRequest {
        fn from(value: ECNMarkingAtUPFRequest) -> Self {
            Self::eCNMarkingAtUPFRequest(value)
        }
    }
    impl From<CongestionInformationRequest> for ECNMarkingorCongestionInformationReportingRequest {
        fn from(value: CongestionInformationRequest) -> Self {
            Self::congestionInformationRequest(value)
        }
    }
    impl From<ProtocolIEField> for ECNMarkingorCongestionInformationReportingRequest {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct ECNMarkingorCongestionInformationReportingStatus(
        pub SequenceOf<ECNMarkingorCongestionInformationReportingStatusItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "ECNMarkingorCongestionInformationReportingStatus-Item"
    )]
    #[non_exhaustive]
    pub struct ECNMarkingorCongestionInformationReportingStatusItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "activationStatus")]
        pub activation_status: ActivationStatus,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl ECNMarkingorCongestionInformationReportingStatusItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            activation_status: ActivationStatus,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                activation_status,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "EDT-Session")]
    #[non_exhaustive]
    pub enum EDTSession {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "EN-DCSONConfigurationTransfer")]
    pub struct ENDCSONConfigurationTransfer(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "ENB-ID")]
    pub enum ENBID {
        #[rasn(size("20"), identifier = "macroENB-ID")]
        macroENB_ID(BitString),
        #[rasn(size("28"), identifier = "homeENB-ID")]
        homeENB_ID(BitString),
        #[rasn(size("18"), identifier = "short-macroENB-ID")]
        short_macroENB_ID(BitString),
        #[rasn(size("21"), identifier = "long-macroENB-ID")]
        long_macroENB_ID(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<ProtocolIEField> for ENBID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "EPS-TAC")]
    pub struct EPSTAC(pub FixedOctetString<2usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EPS-TAI")]
    #[non_exhaustive]
    pub struct EPSTAI {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "ePS-TAC")]
        pub e_ps_tac: EPSTAC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EPSTAI {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            e_ps_tac: EPSTAC,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                e_ps_tac,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ERedCapIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EUTRA-CGI")]
    #[non_exhaustive]
    pub struct EUTRACGI {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "eUTRACellIdentity")]
        pub e_utracell_identity: EUTRACellIdentity,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EUTRACGI {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            e_utracell_identity: EUTRACellIdentity,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                e_utracell_identity,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "EUTRA-CGIList")]
    pub struct EUTRACGIList(pub SequenceOf<EUTRACGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "EUTRA-CGIListForWarning")]
    pub struct EUTRACGIListForWarning(pub SequenceOf<EUTRACGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "EUTRA-Paging-Time-Window")]
    #[non_exhaustive]
    pub enum EUTRAPagingTimeWindow {
        s1 = 0,
        s2 = 1,
        s3 = 2,
        s4 = 3,
        s5 = 4,
        s6 = 5,
        s7 = 6,
        s8 = 7,
        s9 = 8,
        s10 = 9,
        s11 = 10,
        s12 = 11,
        s13 = 12,
        s14 = 13,
        s15 = 14,
        s16 = 15,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "EUTRA-Paging-eDRX-Cycle")]
    #[non_exhaustive]
    pub enum EUTRAPagingEDRXCycle {
        hfhalf = 0,
        hf1 = 1,
        hf2 = 2,
        hf4 = 3,
        hf6 = 4,
        hf8 = 5,
        hf10 = 6,
        hf12 = 7,
        hf14 = 8,
        hf16 = 9,
        hf32 = 10,
        hf64 = 11,
        hf128 = 12,
        hf256 = 13,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EUTRA-PagingeDRXInformation")]
    #[non_exhaustive]
    pub struct EUTRAPagingeDRXInformation {
        #[rasn(identifier = "eUTRA-paging-eDRX-Cycle")]
        pub e_utra_paging_e_drx_cycle: EUTRAPagingEDRXCycle,
        #[rasn(identifier = "eUTRA-paging-Time-Window")]
        pub e_utra_paging_time_window: Option<EUTRAPagingTimeWindow>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EUTRAPagingeDRXInformation {
        pub fn new(
            e_utra_paging_e_drx_cycle: EUTRAPagingEDRXCycle,
            e_utra_paging_time_window: Option<EUTRAPagingTimeWindow>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_paging_e_drx_cycle,
                e_utra_paging_time_window,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct EUTRACellIdentity(pub FixedBitString<28usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EUTRAN-CellReportItem")]
    #[non_exhaustive]
    pub struct EUTRANCellReportItem {
        #[rasn(identifier = "eCGI")]
        pub e_cgi: EUTRACGI,
        #[rasn(identifier = "eUTRAN-CompositeAvailableCapacityGroup")]
        pub e_utran_composite_available_capacity_group: EUTRANCompositeAvailableCapacityGroup,
        #[rasn(identifier = "eUTRAN-NumberOfActiveUEs")]
        pub e_utran_number_of_active_ues: Option<EUTRANNumberOfActiveUEs>,
        #[rasn(identifier = "eUTRAN-NoofRRCConnections")]
        pub e_utran_noof_rrcconnections: Option<NGRANNoofRRCConnections>,
        #[rasn(identifier = "eUTRAN-RadioResourceStatus")]
        pub e_utran_radio_resource_status: Option<EUTRANRadioResourceStatus>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EUTRANCellReportItem {
        pub fn new(
            e_cgi: EUTRACGI,
            e_utran_composite_available_capacity_group: EUTRANCompositeAvailableCapacityGroup,
            e_utran_number_of_active_ues: Option<EUTRANNumberOfActiveUEs>,
            e_utran_noof_rrcconnections: Option<NGRANNoofRRCConnections>,
            e_utran_radio_resource_status: Option<EUTRANRadioResourceStatus>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_cgi,
                e_utran_composite_available_capacity_group,
                e_utran_number_of_active_ues,
                e_utran_noof_rrcconnections,
                e_utran_radio_resource_status,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "EUTRAN-CellReportList")]
    pub struct EUTRANCellReportList(pub SequenceOf<EUTRANCellReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EUTRAN-CellToReportItem")]
    #[non_exhaustive]
    pub struct EUTRANCellToReportItem {
        #[rasn(identifier = "eCGI")]
        pub e_cgi: EUTRACGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EUTRANCellToReportItem {
        pub fn new(e_cgi: EUTRACGI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                e_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "EUTRAN-CellToReportList")]
    pub struct EUTRANCellToReportList(pub SequenceOf<EUTRANCellToReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EUTRAN-CompositeAvailableCapacityGroup")]
    #[non_exhaustive]
    pub struct EUTRANCompositeAvailableCapacityGroup {
        #[rasn(identifier = "dL-CompositeAvailableCapacity")]
        pub d_l_composite_available_capacity: CompositeAvailableCapacity,
        #[rasn(identifier = "uL-CompositeAvailableCapacity")]
        pub u_l_composite_available_capacity: CompositeAvailableCapacity,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EUTRANCompositeAvailableCapacityGroup {
        pub fn new(
            d_l_composite_available_capacity: CompositeAvailableCapacity,
            u_l_composite_available_capacity: CompositeAvailableCapacity,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_l_composite_available_capacity,
                u_l_composite_available_capacity,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "EUTRAN-NumberOfActiveUEs",
        value("0..=16777215", extensible)
    )]
    pub struct EUTRANNumberOfActiveUEs(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EUTRAN-RadioResourceStatus")]
    #[non_exhaustive]
    pub struct EUTRANRadioResourceStatus {
        #[rasn(value("0..=100"), identifier = "dL-GBR-PRB-usage")]
        pub d_l_gbr_prb_usage: u8,
        #[rasn(value("0..=100"), identifier = "uL-GBR-PRB-usage")]
        pub u_l_gbr_prb_usage: u8,
        #[rasn(value("0..=100"), identifier = "dL-non-GBR-PRB-usage")]
        pub d_l_non_gbr_prb_usage: u8,
        #[rasn(value("0..=100"), identifier = "uL-non-GBR-PRB-usage")]
        pub u_l_non_gbr_prb_usage: u8,
        #[rasn(value("0..=100"), identifier = "dL-Total-PRB-usage")]
        pub d_l_total_prb_usage: u8,
        #[rasn(value("0..=100"), identifier = "uL-Total-PRB-usage")]
        pub u_l_total_prb_usage: u8,
        #[rasn(value("0..=100"), identifier = "dL-scheduling-PDCCH-CCE-usage")]
        pub d_l_scheduling_pdcch_cce_usage: Option<u8>,
        #[rasn(value("0..=100"), identifier = "uL-scheduling-PDCCH-CCE-usage")]
        pub u_l_scheduling_pdcch_cce_usage: Option<u8>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EUTRANRadioResourceStatus {
        pub fn new(
            d_l_gbr_prb_usage: u8,
            u_l_gbr_prb_usage: u8,
            d_l_non_gbr_prb_usage: u8,
            u_l_non_gbr_prb_usage: u8,
            d_l_total_prb_usage: u8,
            u_l_total_prb_usage: u8,
            d_l_scheduling_pdcch_cce_usage: Option<u8>,
            u_l_scheduling_pdcch_cce_usage: Option<u8>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_l_gbr_prb_usage,
                u_l_gbr_prb_usage,
                d_l_non_gbr_prb_usage,
                u_l_non_gbr_prb_usage,
                d_l_total_prb_usage,
                u_l_total_prb_usage,
                d_l_scheduling_pdcch_cce_usage,
                u_l_scheduling_pdcch_cce_usage,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EUTRAN-ReportingStatusIEs")]
    #[non_exhaustive]
    pub struct EUTRANReportingStatusIEs {
        #[rasn(identifier = "eUTRAN-CellReportList")]
        pub e_utran_cell_report_list: EUTRANCellReportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EUTRANReportingStatusIEs {
        pub fn new(
            e_utran_cell_report_list: EUTRANCellReportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utran_cell_report_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EUTRAN-ReportingSystemIEs")]
    #[non_exhaustive]
    pub struct EUTRANReportingSystemIEs {
        #[rasn(identifier = "eUTRAN-CellToReportList")]
        pub e_utran_cell_to_report_list: EUTRANCellToReportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EUTRANReportingSystemIEs {
        pub fn new(
            e_utran_cell_to_report_list: EUTRANCellToReportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utran_cell_to_report_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("16", extensible))]
    pub struct EUTRAencryptionAlgorithms(pub BitString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("16", extensible))]
    pub struct EUTRAintegrityProtectionAlgorithms(pub BitString);
    #[doc = " E"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum EarlyMeasurement {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "EarlyStatusTransfer-TransparentContainer"
    )]
    #[non_exhaustive]
    pub struct EarlyStatusTransferTransparentContainer {
        #[rasn(identifier = "procedureStage")]
        pub procedure_stage: ProcedureStageChoice,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EarlyStatusTransferTransparentContainer {
        pub fn new(
            procedure_stage: ProcedureStageChoice,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                procedure_stage,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct EmergencyAreaID(pub FixedOctetString<3usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct EmergencyAreaIDBroadcastEUTRA(pub SequenceOf<EmergencyAreaIDBroadcastEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EmergencyAreaIDBroadcastEUTRA-Item")]
    #[non_exhaustive]
    pub struct EmergencyAreaIDBroadcastEUTRAItem {
        #[rasn(identifier = "emergencyAreaID")]
        pub emergency_area_id: EmergencyAreaID,
        #[rasn(identifier = "completedCellsInEAI-EUTRA")]
        pub completed_cells_in_eai_eutra: CompletedCellsInEAIEUTRA,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EmergencyAreaIDBroadcastEUTRAItem {
        pub fn new(
            emergency_area_id: EmergencyAreaID,
            completed_cells_in_eai_eutra: CompletedCellsInEAIEUTRA,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                emergency_area_id,
                completed_cells_in_eai_eutra,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct EmergencyAreaIDBroadcastNR(pub SequenceOf<EmergencyAreaIDBroadcastNRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EmergencyAreaIDBroadcastNR-Item")]
    #[non_exhaustive]
    pub struct EmergencyAreaIDBroadcastNRItem {
        #[rasn(identifier = "emergencyAreaID")]
        pub emergency_area_id: EmergencyAreaID,
        #[rasn(identifier = "completedCellsInEAI-NR")]
        pub completed_cells_in_eai_nr: CompletedCellsInEAINR,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EmergencyAreaIDBroadcastNRItem {
        pub fn new(
            emergency_area_id: EmergencyAreaID,
            completed_cells_in_eai_nr: CompletedCellsInEAINR,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                emergency_area_id,
                completed_cells_in_eai_nr,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct EmergencyAreaIDCancelledEUTRA(pub SequenceOf<EmergencyAreaIDCancelledEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EmergencyAreaIDCancelledEUTRA-Item")]
    #[non_exhaustive]
    pub struct EmergencyAreaIDCancelledEUTRAItem {
        #[rasn(identifier = "emergencyAreaID")]
        pub emergency_area_id: EmergencyAreaID,
        #[rasn(identifier = "cancelledCellsInEAI-EUTRA")]
        pub cancelled_cells_in_eai_eutra: CancelledCellsInEAIEUTRA,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EmergencyAreaIDCancelledEUTRAItem {
        pub fn new(
            emergency_area_id: EmergencyAreaID,
            cancelled_cells_in_eai_eutra: CancelledCellsInEAIEUTRA,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                emergency_area_id,
                cancelled_cells_in_eai_eutra,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct EmergencyAreaIDCancelledNR(pub SequenceOf<EmergencyAreaIDCancelledNRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "EmergencyAreaIDCancelledNR-Item")]
    #[non_exhaustive]
    pub struct EmergencyAreaIDCancelledNRItem {
        #[rasn(identifier = "emergencyAreaID")]
        pub emergency_area_id: EmergencyAreaID,
        #[rasn(identifier = "cancelledCellsInEAI-NR")]
        pub cancelled_cells_in_eai_nr: CancelledCellsInEAINR,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EmergencyAreaIDCancelledNRItem {
        pub fn new(
            emergency_area_id: EmergencyAreaID,
            cancelled_cells_in_eai_nr: CancelledCellsInEAINR,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                emergency_area_id,
                cancelled_cells_in_eai_nr,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct EmergencyAreaIDList(pub SequenceOf<EmergencyAreaID>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct EmergencyAreaIDListForRestart(pub SequenceOf<EmergencyAreaID>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct EmergencyFallbackIndicator {
        #[rasn(identifier = "emergencyFallbackRequestIndicator")]
        pub emergency_fallback_request_indicator: EmergencyFallbackRequestIndicator,
        #[rasn(identifier = "emergencyServiceTargetCN")]
        pub emergency_service_target_cn: Option<EmergencyServiceTargetCN>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EmergencyFallbackIndicator {
        pub fn new(
            emergency_fallback_request_indicator: EmergencyFallbackRequestIndicator,
            emergency_service_target_cn: Option<EmergencyServiceTargetCN>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                emergency_fallback_request_indicator,
                emergency_service_target_cn,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum EmergencyFallbackRequestIndicator {
        #[rasn(identifier = "emergency-fallback-requested")]
        emergency_fallback_requested = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum EmergencyServiceTargetCN {
        fiveGC = 0,
        epc = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum EndIndication {
        #[rasn(identifier = "no-further-data")]
        no_further_data = 0,
        #[rasn(identifier = "further-data-exists")]
        further_data_exists = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct EndpointIPAddressAndPort {
        #[rasn(identifier = "endpointIPAddress")]
        pub endpoint_ipaddress: TransportLayerAddress,
        #[rasn(identifier = "portNumber")]
        pub port_number: PortNumber,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EndpointIPAddressAndPort {
        pub fn new(
            endpoint_ipaddress: TransportLayerAddress,
            port_number: PortNumber,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                endpoint_ipaddress,
                port_number,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Enhanced-CoverageRestriction")]
    #[non_exhaustive]
    pub enum EnhancedCoverageRestriction {
        restricted = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=15"))]
    pub struct EquivalentPLMNs(pub SequenceOf<PLMNIdentity>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct EquivalentSNPNsItem {
        #[rasn(identifier = "plmnIdentity")]
        pub plmn_identity: PLMNIdentity,
        #[rasn(identifier = "nID")]
        pub n_id: NID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EquivalentSNPNsItem {
        pub fn new(
            plmn_identity: PLMNIdentity,
            n_id: NID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                plmn_identity,
                n_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=15"))]
    pub struct EquivalentSNPNsList(pub SequenceOf<EquivalentSNPNsItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct EventBasedReportingIEs {
        #[rasn(identifier = "intersystemResourceThresholdLow")]
        pub intersystem_resource_threshold_low: IntersystemResourceThreshold,
        #[rasn(identifier = "intersystemResourceThresholdHigh")]
        pub intersystem_resource_threshold_high: IntersystemResourceThreshold,
        #[rasn(identifier = "numberOfMeasurementReportingLevels")]
        pub number_of_measurement_reporting_levels: NumberOfMeasurementReportingLevels,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EventBasedReportingIEs {
        pub fn new(
            intersystem_resource_threshold_low: IntersystemResourceThreshold,
            intersystem_resource_threshold_high: IntersystemResourceThreshold,
            number_of_measurement_reporting_levels: NumberOfMeasurementReportingLevels,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                intersystem_resource_threshold_low,
                intersystem_resource_threshold_high,
                number_of_measurement_reporting_levels,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct EventL1LoggedMDTConfig {
        #[rasn(identifier = "l1Threshold")]
        pub l1_threshold: MeasurementThresholdL1LoggedMDT,
        pub hysteresis: Hysteresis,
        #[rasn(identifier = "timeToTrigger")]
        pub time_to_trigger: TimeToTrigger,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl EventL1LoggedMDTConfig {
        pub fn new(
            l1_threshold: MeasurementThresholdL1LoggedMDT,
            hysteresis: Hysteresis,
            time_to_trigger: TimeToTrigger,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                l1_threshold,
                hysteresis,
                time_to_trigger,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum EventTriggerOutOfCoverage {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum EventTrigger {
        outOfCoverage(EventTriggerOutOfCoverage),
        eventL1LoggedMDTConfig(EventL1LoggedMDTConfig),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<EventTriggerOutOfCoverage> for EventTrigger {
        fn from(value: EventTriggerOutOfCoverage) -> Self {
            Self::outOfCoverage(value)
        }
    }
    impl From<EventL1LoggedMDTConfig> for EventTrigger {
        fn from(value: EventL1LoggedMDTConfig) -> Self {
            Self::eventL1LoggedMDTConfig(value)
        }
    }
    impl From<ProtocolIEField> for EventTrigger {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum EventType {
        direct = 0,
        #[rasn(identifier = "change-of-serve-cell")]
        change_of_serve_cell = 1,
        #[rasn(identifier = "ue-presence-in-area-of-interest")]
        ue_presence_in_area_of_interest = 2,
        #[rasn(identifier = "stop-change-of-serve-cell")]
        stop_change_of_serve_cell = 3,
        #[rasn(identifier = "stop-ue-presence-in-area-of-interest")]
        stop_ue_presence_in_area_of_interest = 4,
        #[rasn(identifier = "cancel-location-reporting-for-the-ue")]
        cancel_location_reporting_for_the_ue = 5,
        #[rasn(
            extension_addition,
            identifier = "change-of-serving-cell-and-UE-presence-in-the-Area-of-Interest"
        )]
        change_of_serving_cell_and_UE_presence_in_the_Area_of_Interest = 6,
        #[rasn(
            extension_addition,
            identifier = "report-the-Aerial-UE-flight-information"
        )]
        report_the_Aerial_UE_flight_information = 7,
        #[rasn(
            extension_addition,
            identifier = "cancel-the-Aerial-UE-flight-information-reporting"
        )]
        cancel_the_Aerial_UE_flight_information_reporting = 8,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=255"))]
    pub struct ExcessPacketDelayThresholdConfiguration(
        pub SequenceOf<ExcessPacketDelayThresholdItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ExcessPacketDelayThresholdItem {
        #[rasn(identifier = "fiveQi")]
        pub five_qi: FiveQI,
        #[rasn(identifier = "excessPacketDelayThresholdValue")]
        pub excess_packet_delay_threshold_value: ExcessPacketDelayThresholdValue,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ExcessPacketDelayThresholdItem {
        pub fn new(
            five_qi: FiveQI,
            excess_packet_delay_threshold_value: ExcessPacketDelayThresholdValue,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                five_qi,
                excess_packet_delay_threshold_value,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ExcessPacketDelayThresholdValue {
        ms0dot25 = 0,
        ms0dot5 = 1,
        ms1 = 2,
        ms2 = 3,
        ms4 = 4,
        ms5 = 5,
        ms10 = 6,
        ms20 = 7,
        ms30 = 8,
        ms40 = 9,
        ms50 = 10,
        ms60 = 11,
        ms70 = 12,
        ms80 = 13,
        ms90 = 14,
        ms100 = 15,
        ms150 = 16,
        ms300 = 17,
        ms500 = 18,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=181", extensible))]
    pub struct ExpectedActivityPeriod(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ExpectedHOInterval {
        sec15 = 0,
        sec30 = 1,
        sec60 = 2,
        sec90 = 3,
        sec120 = 4,
        sec180 = 5,
        #[rasn(identifier = "long-time")]
        long_time = 6,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=181", extensible))]
    pub struct ExpectedIdlePeriod(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ExpectedUEActivityBehaviour {
        #[rasn(identifier = "expectedActivityPeriod")]
        pub expected_activity_period: Option<ExpectedActivityPeriod>,
        #[rasn(identifier = "expectedIdlePeriod")]
        pub expected_idle_period: Option<ExpectedIdlePeriod>,
        #[rasn(identifier = "sourceOfUEActivityBehaviourInformation")]
        pub source_of_ueactivity_behaviour_information:
            Option<SourceOfUEActivityBehaviourInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ExpectedUEActivityBehaviour {
        pub fn new(
            expected_activity_period: Option<ExpectedActivityPeriod>,
            expected_idle_period: Option<ExpectedIdlePeriod>,
            source_of_ueactivity_behaviour_information: Option<
                SourceOfUEActivityBehaviourInformation,
            >,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                expected_activity_period,
                expected_idle_period,
                source_of_ueactivity_behaviour_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ExpectedUEBehaviour {
        #[rasn(identifier = "expectedUEActivityBehaviour")]
        pub expected_ueactivity_behaviour: Option<ExpectedUEActivityBehaviour>,
        #[rasn(identifier = "expectedHOInterval")]
        pub expected_hointerval: Option<ExpectedHOInterval>,
        #[rasn(identifier = "expectedUEMobility")]
        pub expected_uemobility: Option<ExpectedUEMobility>,
        #[rasn(identifier = "expectedUEMovingTrajectory")]
        pub expected_uemoving_trajectory: Option<ExpectedUEMovingTrajectory>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ExpectedUEBehaviour {
        pub fn new(
            expected_ueactivity_behaviour: Option<ExpectedUEActivityBehaviour>,
            expected_hointerval: Option<ExpectedHOInterval>,
            expected_uemobility: Option<ExpectedUEMobility>,
            expected_uemoving_trajectory: Option<ExpectedUEMovingTrajectory>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                expected_ueactivity_behaviour,
                expected_hointerval,
                expected_uemobility,
                expected_uemoving_trajectory,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ExpectedUEMobility {
        stationary = 0,
        mobile = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct ExpectedUEMovingTrajectory(pub SequenceOf<ExpectedUEMovingTrajectoryItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ExpectedUEMovingTrajectoryItem {
        #[rasn(identifier = "nGRAN-CGI")]
        pub n_gran_cgi: NGRANCGI,
        #[rasn(value("0..=4095"), identifier = "timeStayedInCell")]
        pub time_stayed_in_cell: Option<u16>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ExpectedUEMovingTrajectoryItem {
        pub fn new(
            n_gran_cgi: NGRANCGI,
            time_stayed_in_cell: Option<u16>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cgi,
                time_stayed_in_cell,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Extended-AMFName")]
    #[non_exhaustive]
    pub struct ExtendedAMFName {
        #[rasn(identifier = "aMFNameVisibleString")]
        pub a_mfname_visible_string: Option<AMFNameVisibleString>,
        #[rasn(identifier = "aMFNameUTF8String")]
        pub a_mfname_utf8_string: Option<AMFNameUTF8String>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ExtendedAMFName {
        pub fn new(
            a_mfname_visible_string: Option<AMFNameVisibleString>,
            a_mfname_utf8_string: Option<AMFNameUTF8String>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mfname_visible_string,
                a_mfname_utf8_string,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "Extended-ConnectedTime", value("0..=255"))]
    pub struct ExtendedConnectedTime(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Extended-RANNodeName")]
    #[non_exhaustive]
    pub struct ExtendedRANNodeName {
        #[rasn(identifier = "rANNodeNameVisibleString")]
        pub r_annode_name_visible_string: Option<RANNodeNameVisibleString>,
        #[rasn(identifier = "rANNodeNameUTF8String")]
        pub r_annode_name_utf8_string: Option<RANNodeNameUTF8String>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ExtendedRANNodeName {
        pub fn new(
            r_annode_name_visible_string: Option<RANNodeNameVisibleString>,
            r_annode_name_utf8_string: Option<RANNodeNameUTF8String>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                r_annode_name_visible_string,
                r_annode_name_utf8_string,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct ExtendedMobilityInformation(pub FixedBitString<32usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=65535", extensible))]
    pub struct ExtendedPacketDelayBudget(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ExtendedRATRestrictionInformation {
        #[rasn(size("8", extensible), identifier = "primaryRATRestriction")]
        pub primary_ratrestriction: BitString,
        #[rasn(size("8", extensible), identifier = "secondaryRATRestriction")]
        pub secondary_ratrestriction: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ExtendedRATRestrictionInformation {
        pub fn new(
            primary_ratrestriction: BitString,
            secondary_ratrestriction: BitString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                primary_ratrestriction,
                secondary_ratrestriction,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "ExtendedRNC-ID", value("4096..=65535"))]
    pub struct ExtendedRNCID(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ExtendedReportIntervalMDT {
        ms20480 = 0,
        ms40960 = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ExtendedSliceSupportList(pub SequenceOf<SliceSupportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct ExtendedUEIdentityIndexValue(pub FixedBitString<16usize>);
    #[doc = " F"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct FailureIndication {
        #[rasn(identifier = "uERLFReportContainer")]
        pub u_erlfreport_container: UERLFReportContainer,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl FailureIndication {
        pub fn new(
            u_erlfreport_container: UERLFReportContainer,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_erlfreport_container,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct FirstDLCount {
        #[rasn(identifier = "dRBsSubjectToEarlyStatusTransfer")]
        pub d_rbs_subject_to_early_status_transfer: DRBsSubjectToEarlyStatusTransferList,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl FirstDLCount {
        pub fn new(
            d_rbs_subject_to_early_status_transfer: DRBsSubjectToEarlyStatusTransferList,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_rbs_subject_to_early_status_transfer,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "FiveG-ProSeAuthorized")]
    #[non_exhaustive]
    pub struct FiveGProSeAuthorized {
        #[rasn(identifier = "fiveGProSeDirectDiscovery")]
        pub five_gpro_se_direct_discovery: Option<FiveGProSeDirectDiscovery>,
        #[rasn(identifier = "fiveGProSeDirectCommunication")]
        pub five_gpro_se_direct_communication: Option<FiveGProSeDirectCommunication>,
        #[rasn(identifier = "fiveGProSeLayer2UEtoNetworkRelay")]
        pub five_gpro_se_layer2_ueto_network_relay: Option<FiveGProSeLayer2UEtoNetworkRelay>,
        #[rasn(identifier = "fiveGProSeLayer3UEtoNetworkRelay")]
        pub five_gpro_se_layer3_ueto_network_relay: Option<FiveGProSeLayer3UEtoNetworkRelay>,
        #[rasn(identifier = "fiveGProSeLayer2RemoteUE")]
        pub five_gpro_se_layer2_remote_ue: Option<FiveGProSeLayer2RemoteUE>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl FiveGProSeAuthorized {
        pub fn new(
            five_gpro_se_direct_discovery: Option<FiveGProSeDirectDiscovery>,
            five_gpro_se_direct_communication: Option<FiveGProSeDirectCommunication>,
            five_gpro_se_layer2_ueto_network_relay: Option<FiveGProSeLayer2UEtoNetworkRelay>,
            five_gpro_se_layer3_ueto_network_relay: Option<FiveGProSeLayer3UEtoNetworkRelay>,
            five_gpro_se_layer2_remote_ue: Option<FiveGProSeLayer2RemoteUE>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                five_gpro_se_direct_discovery,
                five_gpro_se_direct_communication,
                five_gpro_se_layer2_ueto_network_relay,
                five_gpro_se_layer3_ueto_network_relay,
                five_gpro_se_layer2_remote_ue,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "FiveG-ProSePC5QoSParameters")]
    #[non_exhaustive]
    pub struct FiveGProSePC5QoSParameters {
        #[rasn(identifier = "fiveGProSepc5QoSFlowList")]
        pub five_gpro_sepc5_qo_sflow_list: FiveGProSePC5QoSFlowList,
        #[rasn(identifier = "fiveGProSepc5LinkAggregateBitRates")]
        pub five_gpro_sepc5_link_aggregate_bit_rates: Option<BitRate>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl FiveGProSePC5QoSParameters {
        pub fn new(
            five_gpro_sepc5_qo_sflow_list: FiveGProSePC5QoSFlowList,
            five_gpro_sepc5_link_aggregate_bit_rates: Option<BitRate>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                five_gpro_sepc5_qo_sflow_list,
                five_gpro_sepc5_link_aggregate_bit_rates,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "FiveG-S-TMSI")]
    #[non_exhaustive]
    pub struct FiveGSTMSI {
        #[rasn(identifier = "aMFSetID")]
        pub a_mfset_id: AMFSetID,
        #[rasn(identifier = "aMFPointer")]
        pub a_mfpointer: AMFPointer,
        #[rasn(identifier = "fiveG-TMSI")]
        pub five_g_tmsi: FiveGTMSI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl FiveGSTMSI {
        pub fn new(
            a_mfset_id: AMFSetID,
            a_mfpointer: AMFPointer,
            five_g_tmsi: FiveGTMSI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mfset_id,
                a_mfpointer,
                five_g_tmsi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "FiveG-TMSI")]
    pub struct FiveGTMSI(pub FixedOctetString<4usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum FiveGCAction {
        hLComActivate(HLComActivate),
        hLComDeactivate(HLComDeactivate),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<HLComActivate> for FiveGCAction {
        fn from(value: HLComActivate) -> Self {
            Self::hLComActivate(value)
        }
    }
    impl From<HLComDeactivate> for FiveGCAction {
        fn from(value: HLComDeactivate) -> Self {
            Self::hLComDeactivate(value)
        }
    }
    impl From<ProtocolIEField> for FiveGCAction {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeDirectCommunication {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeDirectDiscovery {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer2MHIntermediateUEtoNetworkRelay {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer2MHRemote {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer2MHUEtoNetworkRelay {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer2Multipath {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer2RemoteUE {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer2UEtoNetworkRelay {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer2UEtoUERelay {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer2UEtoUERemote {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer3MHUEtoNetworkRelay {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum FiveGProSeLayer3UEtoNetworkRelay {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct FiveGProSePC5FlowBitRates {
        #[rasn(identifier = "fiveGproSeguaranteedFlowBitRate")]
        pub five_gpro_seguaranteed_flow_bit_rate: BitRate,
        #[rasn(identifier = "fiveGproSemaximumFlowBitRate")]
        pub five_gpro_semaximum_flow_bit_rate: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl FiveGProSePC5FlowBitRates {
        pub fn new(
            five_gpro_seguaranteed_flow_bit_rate: BitRate,
            five_gpro_semaximum_flow_bit_rate: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                five_gpro_seguaranteed_flow_bit_rate,
                five_gpro_semaximum_flow_bit_rate,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct FiveGProSePC5QoSFlowItem {
        #[rasn(identifier = "fiveGproSepQI")]
        pub five_gpro_sep_qi: FiveQI,
        #[rasn(identifier = "fiveGproSepc5FlowBitRates")]
        pub five_gpro_sepc5_flow_bit_rates: Option<FiveGProSePC5FlowBitRates>,
        #[rasn(identifier = "fiveGproSerange")]
        pub five_gpro_serange: Option<Range>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl FiveGProSePC5QoSFlowItem {
        pub fn new(
            five_gpro_sep_qi: FiveQI,
            five_gpro_sepc5_flow_bit_rates: Option<FiveGProSePC5FlowBitRates>,
            five_gpro_serange: Option<Range>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                five_gpro_sep_qi,
                five_gpro_sepc5_flow_bit_rates,
                five_gpro_serange,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=2048"))]
    pub struct FiveGProSePC5QoSFlowList(pub SequenceOf<FiveGProSePC5QoSFlowItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255", extensible))]
    pub struct FiveQI(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct ForbiddenAreaInformation(pub SequenceOf<ForbiddenAreaInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "ForbiddenAreaInformation-Item")]
    #[non_exhaustive]
    pub struct ForbiddenAreaInformationItem {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "forbiddenTACs")]
        pub forbidden_tacs: ForbiddenTACs,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ForbiddenAreaInformationItem {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            forbidden_tacs: ForbiddenTACs,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                forbidden_tacs,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=4096"))]
    pub struct ForbiddenTACs(pub SequenceOf<TAC>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct FromEUTRANtoNGRAN {
        #[rasn(identifier = "sourceeNBID")]
        pub sourcee_nbid: IntersystemSONeNBID,
        #[rasn(identifier = "targetNGRANnodeID")]
        pub target_ngrannode_id: IntersystemSONNGRANnodeID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl FromEUTRANtoNGRAN {
        pub fn new(
            sourcee_nbid: IntersystemSONeNBID,
            target_ngrannode_id: IntersystemSONNGRANnodeID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                sourcee_nbid,
                target_ngrannode_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct FromNGRANtoEUTRAN {
        #[rasn(identifier = "sourceNGRANnodeID")]
        pub source_ngrannode_id: IntersystemSONNGRANnodeID,
        #[rasn(identifier = "targeteNBID")]
        pub targete_nbid: IntersystemSONeNBID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl FromNGRANtoEUTRAN {
        pub fn new(
            source_ngrannode_id: IntersystemSONNGRANnodeID,
            targete_nbid: IntersystemSONeNBID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                source_ngrannode_id,
                targete_nbid,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct FurtherExtendedUEIdentityIndexValue(pub FixedBitString<20usize>);
    #[doc = " G"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GBR-QosInformation")]
    #[non_exhaustive]
    pub struct GBRQosInformation {
        #[rasn(identifier = "maximumFlowBitRateDL")]
        pub maximum_flow_bit_rate_dl: BitRate,
        #[rasn(identifier = "maximumFlowBitRateUL")]
        pub maximum_flow_bit_rate_ul: BitRate,
        #[rasn(identifier = "guaranteedFlowBitRateDL")]
        pub guaranteed_flow_bit_rate_dl: BitRate,
        #[rasn(identifier = "guaranteedFlowBitRateUL")]
        pub guaranteed_flow_bit_rate_ul: BitRate,
        #[rasn(identifier = "notificationControl")]
        pub notification_control: Option<NotificationControl>,
        #[rasn(identifier = "maximumPacketLossRateDL")]
        pub maximum_packet_loss_rate_dl: Option<PacketLossRate>,
        #[rasn(identifier = "maximumPacketLossRateUL")]
        pub maximum_packet_loss_rate_ul: Option<PacketLossRate>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GBRQosInformation {
        pub fn new(
            maximum_flow_bit_rate_dl: BitRate,
            maximum_flow_bit_rate_ul: BitRate,
            guaranteed_flow_bit_rate_dl: BitRate,
            guaranteed_flow_bit_rate_ul: BitRate,
            notification_control: Option<NotificationControl>,
            maximum_packet_loss_rate_dl: Option<PacketLossRate>,
            maximum_packet_loss_rate_ul: Option<PacketLossRate>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                maximum_flow_bit_rate_dl,
                maximum_flow_bit_rate_ul,
                guaranteed_flow_bit_rate_dl,
                guaranteed_flow_bit_rate_ul,
                notification_control,
                maximum_packet_loss_rate_dl,
                maximum_packet_loss_rate_ul,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "GNB-ID")]
    pub enum GNBID {
        #[rasn(size("22..=32"), identifier = "gNB-ID")]
        gNB_ID(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<BitString> for GNBID {
        fn from(value: BitString) -> Self {
            Self::gNB_ID(value)
        }
    }
    impl From<ProtocolIEField> for GNBID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct GNBSetID(pub FixedBitString<22usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GTP-TEID")]
    pub struct GTPTEID(pub FixedOctetString<4usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GTPTunnel {
        #[rasn(identifier = "transportLayerAddress")]
        pub transport_layer_address: TransportLayerAddress,
        #[rasn(identifier = "gTP-TEID")]
        pub g_tp_teid: GTPTEID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GTPTunnel {
        pub fn new(
            transport_layer_address: TransportLayerAddress,
            g_tp_teid: GTPTEID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                transport_layer_address,
                g_tp_teid,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GUAMI {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "aMFRegionID")]
        pub a_mfregion_id: AMFRegionID,
        #[rasn(identifier = "aMFSetID")]
        pub a_mfset_id: AMFSetID,
        #[rasn(identifier = "aMFPointer")]
        pub a_mfpointer: AMFPointer,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GUAMI {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            a_mfregion_id: AMFRegionID,
            a_mfset_id: AMFSetID,
            a_mfpointer: AMFPointer,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                a_mfregion_id,
                a_mfset_id,
                a_mfpointer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct GUAMIList(pub SequenceOf<GUAMIListItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GUAMIList-Item")]
    #[non_exhaustive]
    pub struct GUAMIListItem {
        #[rasn(identifier = "gUAMI")]
        pub g_uami: GUAMI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GUAMIListItem {
        pub fn new(g_uami: GUAMI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                g_uami,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum GUAMIType {
        native = 0,
        mapped = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "GW-Context-Release-Indication")]
    #[non_exhaustive]
    pub enum GWContextReleaseIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GeographyBasedMDT {
        #[rasn(identifier = "nTN-Geographical-Area")]
        pub n_tn_geographical_area: NTNGeographicalAreaList,
        #[rasn(identifier = "nTN-PLMN-List")]
        pub n_tn_plmn_list: Option<MDTPLMNList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GeographyBasedMDT {
        pub fn new(
            n_tn_geographical_area: NTNGeographicalAreaList,
            n_tn_plmn_list: Option<MDTPLMNList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_tn_geographical_area,
                n_tn_plmn_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GlobalCable-ID")]
    pub struct GlobalCableID(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalCable-ID-new")]
    #[non_exhaustive]
    pub struct GlobalCableIDNew {
        #[rasn(identifier = "globalCable-ID")]
        pub global_cable_id: GlobalCableID,
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalCableIDNew {
        pub fn new(
            global_cable_id: GlobalCableID,
            t_ai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_cable_id,
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalENB-ID")]
    #[non_exhaustive]
    pub struct GlobalENBID {
        #[rasn(identifier = "pLMNidentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "eNB-ID")]
        pub e_nb_id: ENBID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalENBID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            e_nb_id: ENBID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                e_nb_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalGNB-ID")]
    #[non_exhaustive]
    pub struct GlobalGNBID {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "gNB-ID")]
        pub g_nb_id: GNBID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalGNBID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            g_nb_id: GNBID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                g_nb_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalLine-ID")]
    #[non_exhaustive]
    pub struct GlobalLineID {
        #[rasn(identifier = "globalLineIdentity")]
        pub global_line_identity: GlobalLineIdentity,
        #[rasn(identifier = "lineType")]
        pub line_type: Option<LineType>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalLineID {
        pub fn new(
            global_line_identity: GlobalLineIdentity,
            line_type: Option<LineType>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_line_identity,
                line_type,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct GlobalLineIdentity(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalN3IWF-ID")]
    #[non_exhaustive]
    pub struct GlobalN3IWFID {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "n3IWF-ID")]
        pub n3_iwf_id: N3IWFID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalN3IWFID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            n3_iwf_id: N3IWFID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                n3_iwf_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalNgENB-ID")]
    #[non_exhaustive]
    pub struct GlobalNgENBID {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "ngENB-ID")]
        pub ng_enb_id: NgENBID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalNgENBID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            ng_enb_id: NgENBID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                ng_enb_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum GlobalRANNodeID {
        #[rasn(identifier = "globalGNB-ID")]
        globalGNB_ID(GlobalGNBID),
        #[rasn(identifier = "globalNgENB-ID")]
        globalNgENB_ID(GlobalNgENBID),
        #[rasn(identifier = "globalN3IWF-ID")]
        globalN3IWF_ID(GlobalN3IWFID),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<GlobalGNBID> for GlobalRANNodeID {
        fn from(value: GlobalGNBID) -> Self {
            Self::globalGNB_ID(value)
        }
    }
    impl From<GlobalNgENBID> for GlobalRANNodeID {
        fn from(value: GlobalNgENBID) -> Self {
            Self::globalNgENB_ID(value)
        }
    }
    impl From<GlobalN3IWFID> for GlobalRANNodeID {
        fn from(value: GlobalN3IWFID) -> Self {
            Self::globalN3IWF_ID(value)
        }
    }
    impl From<ProtocolIEField> for GlobalRANNodeID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalTNGF-ID")]
    #[non_exhaustive]
    pub struct GlobalTNGFID {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "tNGF-ID")]
        pub t_ngf_id: TNGFID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalTNGFID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            t_ngf_id: TNGFID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                t_ngf_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalTWIF-ID")]
    #[non_exhaustive]
    pub struct GlobalTWIFID {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "tWIF-ID")]
        pub t_wif_id: TWIFID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalTWIFID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            t_wif_id: TWIFID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                t_wif_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GlobalW-AGF-ID")]
    #[non_exhaustive]
    pub struct GlobalWAGFID {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "w-AGF-ID")]
        pub w_agf_id: WAGFID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl GlobalWAGFID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            w_agf_id: WAGFID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                w_agf_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "HFCNode-ID")]
    pub struct HFCNodeID(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "HFCNode-ID-new")]
    #[non_exhaustive]
    pub struct HFCNodeIDNew {
        #[rasn(identifier = "hFCNode-ID")]
        pub h_fcnode_id: HFCNodeID,
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HFCNodeIDNew {
        pub fn new(
            h_fcnode_id: HFCNodeID,
            t_ai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                h_fcnode_id,
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HLComActivate {
        #[rasn(identifier = "nR-Paging-Long-eDRX-Information-for-RRC-INACTIVE")]
        pub n_r_paging_long_e_drx_information_for_rrc_inactive:
            NRPagingLongEDRXInformationForRRCINACTIVE,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HLComActivate {
        pub fn new(
            n_r_paging_long_e_drx_information_for_rrc_inactive : NRPagingLongEDRXInformationForRRCINACTIVE,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_r_paging_long_e_drx_information_for_rrc_inactive,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum HLComDeactivateUEReachabilityIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HLComDeactivate {
        #[rasn(identifier = "uEReachabilityIndication")]
        pub u_ereachability_indication: HLComDeactivateUEReachabilityIndication,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HLComDeactivate {
        pub fn new(
            u_ereachability_indication: HLComDeactivateUEReachabilityIndication,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_ereachability_indication,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum HOReportHandoverReportType {
        #[rasn(identifier = "ho-too-early")]
        ho_too_early = 0,
        #[rasn(identifier = "ho-to-wrong-cell")]
        ho_to_wrong_cell = 1,
        #[rasn(identifier = "intersystem-ping-pong")]
        intersystem_ping_pong = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HOReport {
        #[rasn(identifier = "handoverReportType")]
        pub handover_report_type: HOReportHandoverReportType,
        #[rasn(identifier = "handoverCause")]
        pub handover_cause: Cause,
        #[rasn(identifier = "sourcecellCGI")]
        pub sourcecell_cgi: NGRANCGI,
        #[rasn(identifier = "targetcellCGI")]
        pub targetcell_cgi: NGRANCGI,
        #[rasn(identifier = "reestablishmentcellCGI")]
        pub reestablishmentcell_cgi: Option<NGRANCGI>,
        #[rasn(size("16"), identifier = "sourcecellC-RNTI")]
        pub sourcecell_c_rnti: Option<BitString>,
        #[rasn(identifier = "targetcellinE-UTRAN")]
        pub targetcellin_e_utran: Option<EUTRACGI>,
        #[rasn(identifier = "mobilityInformation")]
        pub mobility_information: Option<MobilityInformation>,
        #[rasn(identifier = "uERLFReportContainer")]
        pub u_erlfreport_container: Option<UERLFReportContainer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HOReport {
        pub fn new(
            handover_report_type: HOReportHandoverReportType,
            handover_cause: Cause,
            sourcecell_cgi: NGRANCGI,
            targetcell_cgi: NGRANCGI,
            reestablishmentcell_cgi: Option<NGRANCGI>,
            sourcecell_c_rnti: Option<BitString>,
            targetcellin_e_utran: Option<EUTRACGI>,
            mobility_information: Option<MobilityInformation>,
            u_erlfreport_container: Option<UERLFReportContainer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                handover_report_type,
                handover_cause,
                sourcecell_cgi,
                targetcell_cgi,
                reestablishmentcell_cgi,
                sourcecell_c_rnti,
                targetcellin_e_utran,
                mobility_information,
                u_erlfreport_container,
                i_e_extensions,
            }
        }
    }
    #[doc = " H"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverCommandTransfer {
        #[rasn(identifier = "dLForwardingUP-TNLInformation")]
        pub d_lforwarding_up_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "qosFlowToBeForwardedList")]
        pub qos_flow_to_be_forwarded_list: Option<QosFlowToBeForwardedList>,
        #[rasn(identifier = "dataForwardingResponseDRBList")]
        pub data_forwarding_response_drblist: Option<DataForwardingResponseDRBList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HandoverCommandTransfer {
        pub fn new(
            d_lforwarding_up_tnlinformation: Option<UPTransportLayerInformation>,
            qos_flow_to_be_forwarded_list: Option<QosFlowToBeForwardedList>,
            data_forwarding_response_drblist: Option<DataForwardingResponseDRBList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_lforwarding_up_tnlinformation,
                qos_flow_to_be_forwarded_list,
                data_forwarding_response_drblist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum HandoverFlag {
        #[rasn(identifier = "handover-preparation")]
        handover_preparation = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverPreparationUnsuccessfulTransfer {
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HandoverPreparationUnsuccessfulTransfer {
        pub fn new(cause: Cause, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverRequestAcknowledgeTransfer {
        #[rasn(identifier = "dL-NGU-UP-TNLInformation")]
        pub d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "dLForwardingUP-TNLInformation")]
        pub d_lforwarding_up_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "securityResult")]
        pub security_result: Option<SecurityResult>,
        #[rasn(identifier = "qosFlowSetupResponseList")]
        pub qos_flow_setup_response_list: QosFlowListWithDataForwarding,
        #[rasn(identifier = "qosFlowFailedToSetupList")]
        pub qos_flow_failed_to_setup_list: Option<QosFlowListWithCause>,
        #[rasn(identifier = "dataForwardingResponseDRBList")]
        pub data_forwarding_response_drblist: Option<DataForwardingResponseDRBList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HandoverRequestAcknowledgeTransfer {
        pub fn new(
            d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
            d_lforwarding_up_tnlinformation: Option<UPTransportLayerInformation>,
            security_result: Option<SecurityResult>,
            qos_flow_setup_response_list: QosFlowListWithDataForwarding,
            qos_flow_failed_to_setup_list: Option<QosFlowListWithCause>,
            data_forwarding_response_drblist: Option<DataForwardingResponseDRBList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_l_ngu_up_tnlinformation,
                d_lforwarding_up_tnlinformation,
                security_result,
                qos_flow_setup_response_list,
                qos_flow_failed_to_setup_list,
                data_forwarding_response_drblist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverRequiredTransfer {
        #[rasn(identifier = "directForwardingPathAvailability")]
        pub direct_forwarding_path_availability: Option<DirectForwardingPathAvailability>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HandoverRequiredTransfer {
        pub fn new(
            direct_forwarding_path_availability: Option<DirectForwardingPathAvailability>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                direct_forwarding_path_availability,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverResourceAllocationUnsuccessfulTransfer {
        pub cause: Cause,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl HandoverResourceAllocationUnsuccessfulTransfer {
        pub fn new(
            cause: Cause,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cause,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum HandoverType {
        intra5gs = 0,
        #[rasn(identifier = "fivegs-to-eps")]
        fivegs_to_eps = 1,
        #[rasn(identifier = "eps-to-5gs")]
        eps_to_5gs = 2,
        #[rasn(extension_addition, identifier = "fivegs-to-utran")]
        fivegs_to_utran = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=6000"))]
    pub struct HandoverWindowDuration(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=549755813887"))]
    pub struct HandoverWindowStart(pub u64);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("13", extensible))]
    pub struct HashedUEIdentityIndexValue(pub BitString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=30"))]
    pub struct Hysteresis(pub u8);
    #[doc = " I"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "IAB-Authorized")]
    #[non_exhaustive]
    pub enum IABAuthorized {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "IAB-Supported")]
    #[non_exhaustive]
    pub enum IABSupported {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum IABNodeIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum IMSVoiceSupportIndicator {
        supported = 0,
        #[rasn(identifier = "not-supported")]
        not_supported = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ImmediateMDTNr {
        #[rasn(identifier = "measurementsToActivate")]
        pub measurements_to_activate: MeasurementsToActivate,
        #[rasn(identifier = "m1Configuration")]
        pub m1_configuration: Option<M1Configuration>,
        #[rasn(identifier = "m4Configuration")]
        pub m4_configuration: Option<M4Configuration>,
        #[rasn(identifier = "m5Configuration")]
        pub m5_configuration: Option<M5Configuration>,
        #[rasn(identifier = "m6Configuration")]
        pub m6_configuration: Option<M6Configuration>,
        #[rasn(identifier = "m7Configuration")]
        pub m7_configuration: Option<M7Configuration>,
        #[rasn(identifier = "bluetoothMeasurementConfiguration")]
        pub bluetooth_measurement_configuration: Option<BluetoothMeasurementConfiguration>,
        #[rasn(identifier = "wLANMeasurementConfiguration")]
        pub w_lanmeasurement_configuration: Option<WLANMeasurementConfiguration>,
        #[rasn(identifier = "mDT-Location-Info")]
        pub m_dt_location_info: Option<MDTLocationInfo>,
        #[rasn(identifier = "sensorMeasurementConfiguration")]
        pub sensor_measurement_configuration: Option<SensorMeasurementConfiguration>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ImmediateMDTNr {
        pub fn new(
            measurements_to_activate: MeasurementsToActivate,
            m1_configuration: Option<M1Configuration>,
            m4_configuration: Option<M4Configuration>,
            m5_configuration: Option<M5Configuration>,
            m6_configuration: Option<M6Configuration>,
            m7_configuration: Option<M7Configuration>,
            bluetooth_measurement_configuration: Option<BluetoothMeasurementConfiguration>,
            w_lanmeasurement_configuration: Option<WLANMeasurementConfiguration>,
            m_dt_location_info: Option<MDTLocationInfo>,
            sensor_measurement_configuration: Option<SensorMeasurementConfiguration>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                measurements_to_activate,
                m1_configuration,
                m4_configuration,
                m5_configuration,
                m6_configuration,
                m7_configuration,
                bluetooth_measurement_configuration,
                w_lanmeasurement_configuration,
                m_dt_location_info,
                sensor_measurement_configuration,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum IncludeBeamMeasurementsIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=256", extensible))]
    pub struct IndexToRFSP(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Indication-of-Bitrate-Adaptation")]
    #[non_exhaustive]
    pub enum IndicationOfBitrateAdaptation {
        uplink = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InfoOnRecommendedCellsAndRANNodesForPaging {
        #[rasn(identifier = "recommendedCellsForPaging")]
        pub recommended_cells_for_paging: RecommendedCellsForPaging,
        #[rasn(identifier = "recommendRANNodesForPaging")]
        pub recommend_rannodes_for_paging: RecommendedRANNodesForPaging,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl InfoOnRecommendedCellsAndRANNodesForPaging {
        pub fn new(
            recommended_cells_for_paging: RecommendedCellsForPaging,
            recommend_rannodes_for_paging: RecommendedRANNodesForPaging,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                recommended_cells_for_paging,
                recommend_rannodes_for_paging,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum IntegrityProtectionIndication {
        required = 0,
        preferred = 1,
        #[rasn(identifier = "not-needed")]
        not_needed = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum IntegrityProtectionResult {
        performed = 0,
        #[rasn(identifier = "not-performed")]
        not_performed = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=16", extensible))]
    pub struct IntendedNumberOfPagingAttempts(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct IntendedServiceAreaCoordinates(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InterSystemFailureIndication {
        #[rasn(identifier = "uERLFReportContainer")]
        pub u_erlfreport_container: Option<UERLFReportContainer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl InterSystemFailureIndication {
        pub fn new(
            u_erlfreport_container: Option<UERLFReportContainer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_erlfreport_container,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InterSystemHOReport {
        #[rasn(identifier = "handoverReportType")]
        pub handover_report_type: InterSystemHandoverReportType,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl InterSystemHOReport {
        pub fn new(
            handover_report_type: InterSystemHandoverReportType,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                handover_report_type,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum InterSystemHandoverReportType {
        tooearlyIntersystemHO(TooearlyIntersystemHO),
        intersystemUnnecessaryHO(IntersystemUnnecessaryHO),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<TooearlyIntersystemHO> for InterSystemHandoverReportType {
        fn from(value: TooearlyIntersystemHO) -> Self {
            Self::tooearlyIntersystemHO(value)
        }
    }
    impl From<IntersystemUnnecessaryHO> for InterSystemHandoverReportType {
        fn from(value: IntersystemUnnecessaryHO) -> Self {
            Self::intersystemUnnecessaryHO(value)
        }
    }
    impl From<ProtocolIEField> for InterSystemHandoverReportType {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct InterfacesToTrace(pub FixedBitString<8usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemCellActivationReply {
        #[rasn(identifier = "activatedCellList")]
        pub activated_cell_list: ActivatedCellList,
        #[rasn(value("0..=16384", extensible), identifier = "activation-ID")]
        pub activation_id: Integer,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemCellActivationReply {
        pub fn new(
            activated_cell_list: ActivatedCellList,
            activation_id: Integer,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                activated_cell_list,
                activation_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemCellActivationRequest {
        #[rasn(value("0..=16384", extensible), identifier = "activationID")]
        pub activation_id: Integer,
        #[rasn(identifier = "cellsToActivateList")]
        pub cells_to_activate_list: CellsToActivateList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemCellActivationRequest {
        pub fn new(
            activation_id: Integer,
            cells_to_activate_list: CellsToActivateList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                activation_id,
                cells_to_activate_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemCellStateIndication {
        #[rasn(identifier = "notificationCellList")]
        pub notification_cell_list: NotificationCellList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemCellStateIndication {
        pub fn new(
            notification_cell_list: NotificationCellList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                notification_cell_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemMobilityFailureforVoiceFallback {
        #[rasn(identifier = "sourcecellID")]
        pub sourcecell_id: NGRANCGI,
        #[rasn(identifier = "targetcellID")]
        pub targetcell_id: EUTRACGI,
        #[rasn(identifier = "reconnectCellID")]
        pub reconnect_cell_id: Option<EUTRACGI>,
        #[rasn(identifier = "uERLFReportContainer")]
        pub u_erlfreport_container: Option<UERLFReportContainer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemMobilityFailureforVoiceFallback {
        pub fn new(
            sourcecell_id: NGRANCGI,
            targetcell_id: EUTRACGI,
            reconnect_cell_id: Option<EUTRACGI>,
            u_erlfreport_container: Option<UERLFReportContainer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                sourcecell_id,
                targetcell_id,
                reconnect_cell_id,
                u_erlfreport_container,
                i_e_extensions,
            }
        }
    }
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = " Inter System Resource Status Reply"]
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemResourceStatusReply {
        pub reportingsystem: ReportingSystem,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemResourceStatusReply {
        pub fn new(
            reportingsystem: ReportingSystem,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                reportingsystem,
                i_e_extensions,
            }
        }
    }
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = " Inter System Resource Status Report"]
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemResourceStatusReport {
        #[rasn(identifier = "reportingSystem")]
        pub reporting_system: ResourceStatusReportingSystem,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemResourceStatusReport {
        pub fn new(
            reporting_system: ResourceStatusReportingSystem,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                reporting_system,
                i_e_extensions,
            }
        }
    }
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = " Inter System Resource Status Request"]
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemResourceStatusRequest {
        #[rasn(identifier = "reportingSystem")]
        pub reporting_system: ReportingSystem,
        #[rasn(identifier = "reportCharacteristics")]
        pub report_characteristics: ReportCharacteristics,
        #[rasn(identifier = "reportType")]
        pub report_type: ReportType,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemResourceStatusRequest {
        pub fn new(
            reporting_system: ReportingSystem,
            report_characteristics: ReportCharacteristics,
            report_type: ReportType,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                reporting_system,
                report_characteristics,
                report_type,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=100"))]
    pub struct IntersystemResourceThreshold(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemSONConfigurationTransfer {
        #[rasn(identifier = "transferType")]
        pub transfer_type: IntersystemSONTransferType,
        #[rasn(identifier = "intersystemSONInformation")]
        pub intersystem_soninformation: IntersystemSONInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemSONConfigurationTransfer {
        pub fn new(
            transfer_type: IntersystemSONTransferType,
            intersystem_soninformation: IntersystemSONInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                transfer_type,
                intersystem_soninformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum IntersystemSONInformation {
        intersystemSONInformationReport(IntersystemSONInformationReport),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<IntersystemSONInformationReport> for IntersystemSONInformation {
        fn from(value: IntersystemSONInformationReport) -> Self {
            Self::intersystemSONInformationReport(value)
        }
    }
    impl From<ProtocolIEField> for IntersystemSONInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = " INTER SYSTEM SON INFORMATION REPLY"]
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum IntersystemSONInformationReply {
        #[rasn(identifier = "nGRAN-CellActivation")]
        nGRAN_CellActivation(IntersystemCellActivationReply),
        resourceStatus(IntersystemResourceStatusReply),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<IntersystemCellActivationReply> for IntersystemSONInformationReply {
        fn from(value: IntersystemCellActivationReply) -> Self {
            Self::nGRAN_CellActivation(value)
        }
    }
    impl From<IntersystemResourceStatusReply> for IntersystemSONInformationReply {
        fn from(value: IntersystemResourceStatusReply) -> Self {
            Self::resourceStatus(value)
        }
    }
    impl From<ProtocolIEField> for IntersystemSONInformationReply {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = " INTER SYSTEM SON INFORMATION REPORT"]
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum IntersystemSONInformationReport {
        hOReportInformation(InterSystemHOReport),
        failureIndicationInformation(InterSystemFailureIndication),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<InterSystemHOReport> for IntersystemSONInformationReport {
        fn from(value: InterSystemHOReport) -> Self {
            Self::hOReportInformation(value)
        }
    }
    impl From<InterSystemFailureIndication> for IntersystemSONInformationReport {
        fn from(value: InterSystemFailureIndication) -> Self {
            Self::failureIndicationInformation(value)
        }
    }
    impl From<ProtocolIEField> for IntersystemSONInformationReport {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = " INTER SYSTEM SON INFORMATION REQUEST"]
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum IntersystemSONInformationRequest {
        #[rasn(identifier = "nGRAN-CellActivation")]
        nGRAN_CellActivation(IntersystemCellActivationRequest),
        resourceStatus(IntersystemResourceStatusRequest),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<IntersystemCellActivationRequest> for IntersystemSONInformationRequest {
        fn from(value: IntersystemCellActivationRequest) -> Self {
            Self::nGRAN_CellActivation(value)
        }
    }
    impl From<IntersystemResourceStatusRequest> for IntersystemSONInformationRequest {
        fn from(value: IntersystemResourceStatusRequest) -> Self {
            Self::resourceStatus(value)
        }
    }
    impl From<ProtocolIEField> for IntersystemSONInformationRequest {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemSONNGRANnodeID {
        #[rasn(identifier = "globalRANNodeID")]
        pub global_rannode_id: GlobalRANNodeID,
        #[rasn(identifier = "selectedTAI")]
        pub selected_tai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemSONNGRANnodeID {
        pub fn new(
            global_rannode_id: GlobalRANNodeID,
            selected_tai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_rannode_id,
                selected_tai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum IntersystemSONTransferType {
        fromEUTRANtoNGRAN(FromEUTRANtoNGRAN),
        fromNGRANtoEUTRAN(FromNGRANtoEUTRAN),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<FromEUTRANtoNGRAN> for IntersystemSONTransferType {
        fn from(value: FromEUTRANtoNGRAN) -> Self {
            Self::fromEUTRANtoNGRAN(value)
        }
    }
    impl From<FromNGRANtoEUTRAN> for IntersystemSONTransferType {
        fn from(value: FromNGRANtoEUTRAN) -> Self {
            Self::fromNGRANtoEUTRAN(value)
        }
    }
    impl From<ProtocolIEField> for IntersystemSONTransferType {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemSONeNBID {
        #[rasn(identifier = "globaleNBID")]
        pub globale_nbid: GlobalENBID,
        #[rasn(identifier = "selectedEPSTAI")]
        pub selected_epstai: EPSTAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemSONeNBID {
        pub fn new(
            globale_nbid: GlobalENBID,
            selected_epstai: EPSTAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                globale_nbid,
                selected_epstai,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum IntersystemUnnecessaryHOEarlyIRATHO {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(identifier = "false")]
        R_false = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IntersystemUnnecessaryHO {
        #[rasn(identifier = "sourcecellID")]
        pub sourcecell_id: NGRANCGI,
        #[rasn(identifier = "targetcellID")]
        pub targetcell_id: EUTRACGI,
        #[rasn(identifier = "earlyIRATHO")]
        pub early_iratho: IntersystemUnnecessaryHOEarlyIRATHO,
        #[rasn(identifier = "candidateCellList")]
        pub candidate_cell_list: CandidateCellList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl IntersystemUnnecessaryHO {
        pub fn new(
            sourcecell_id: NGRANCGI,
            targetcell_id: EUTRACGI,
            early_iratho: IntersystemUnnecessaryHOEarlyIRATHO,
            candidate_cell_list: CandidateCellList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                sourcecell_id,
                targetcell_id,
                early_iratho,
                candidate_cell_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InventoryFailureTransfer {
        #[rasn(identifier = "correlationIdentifier")]
        pub correlation_identifier: AIoTCorrelationIdentifier,
        pub cause: Cause,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl InventoryFailureTransfer {
        pub fn new(
            correlation_identifier: AIoTCorrelationIdentifier,
            cause: Cause,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                correlation_identifier,
                cause,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum InventoryReportTransferInventoryCompleteIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InventoryReportTransfer {
        #[rasn(identifier = "correlationIdentifier")]
        pub correlation_identifier: AIoTCorrelationIdentifier,
        #[rasn(identifier = "globalgNB-ID")]
        pub globalg_nb_id: GlobalGNBID,
        #[rasn(identifier = "readerReportList")]
        pub reader_report_list: Option<AIoTReaderReportList>,
        #[rasn(identifier = "inventoryCompleteIndication")]
        pub inventory_complete_indication:
            Option<InventoryReportTransferInventoryCompleteIndication>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl InventoryReportTransfer {
        pub fn new(
            correlation_identifier: AIoTCorrelationIdentifier,
            globalg_nb_id: GlobalGNBID,
            reader_report_list: Option<AIoTReaderReportList>,
            inventory_complete_indication: Option<
                InventoryReportTransferInventoryCompleteIndication,
            >,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                correlation_identifier,
                globalg_nb_id,
                reader_report_list,
                inventory_complete_indication,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InventoryRequestTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InventoryRequestTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InventoryResponseTransfer {
        #[rasn(identifier = "correlationIdentifier")]
        pub correlation_identifier: AIoTCorrelationIdentifier,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl InventoryResponseTransfer {
        pub fn new(
            correlation_identifier: AIoTCorrelationIdentifier,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                correlation_identifier,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[doc = " J"]
    #[doc = " K"]
    #[doc = " L"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct LAC(pub FixedOctetString<2usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LAI {
        #[rasn(identifier = "pLMNidentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "lAC")]
        pub l_ac: LAC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LAI {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            l_ac: LAC,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                l_ac,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=30", extensible))]
    pub struct LPWUSCNsubgroupID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum LPWUSDisableIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LPWUSPSAssistanceInformation {
        #[rasn(identifier = "lPWUScNsubgroupID")]
        pub l_pwusc_nsubgroup_id: LPWUSCNsubgroupID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LPWUSPSAssistanceInformation {
        pub fn new(
            l_pwusc_nsubgroup_id: LPWUSCNsubgroupID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                l_pwusc_nsubgroup_id,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum LTEA2XServicesAuthorizedAerialUE {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum LTEA2XServicesAuthorizedAerialControllerUE {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "LTE-A2X-ServicesAuthorized")]
    #[non_exhaustive]
    pub struct LTEA2XServicesAuthorized {
        #[rasn(identifier = "aerialUE")]
        pub aerial_ue: Option<LTEA2XServicesAuthorizedAerialUE>,
        #[rasn(identifier = "aerialControllerUE")]
        pub aerial_controller_ue: Option<LTEA2XServicesAuthorizedAerialControllerUE>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LTEA2XServicesAuthorized {
        pub fn new(
            aerial_ue: Option<LTEA2XServicesAuthorizedAerialUE>,
            aerial_controller_ue: Option<LTEA2XServicesAuthorizedAerialControllerUE>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                aerial_ue,
                aerial_controller_ue,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "LTEM-Indication")]
    #[non_exhaustive]
    pub enum LTEMIndication {
        #[rasn(identifier = "lte-m")]
        lte_m = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct LTEUERLFReportContainer(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LTEUESidelinkAggregateMaximumBitrate {
        #[rasn(identifier = "uESidelinkAggregateMaximumBitRate")]
        pub u_esidelink_aggregate_maximum_bit_rate: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LTEUESidelinkAggregateMaximumBitrate {
        pub fn new(
            u_esidelink_aggregate_maximum_bit_rate: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_esidelink_aggregate_maximum_bit_rate,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LTEV2XServicesAuthorized {
        #[rasn(identifier = "vehicleUE")]
        pub vehicle_ue: Option<VehicleUE>,
        #[rasn(identifier = "pedestrianUE")]
        pub pedestrian_ue: Option<PedestrianUE>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LTEV2XServicesAuthorized {
        pub fn new(
            vehicle_ue: Option<VehicleUE>,
            pedestrian_ue: Option<PedestrianUE>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                vehicle_ue,
                pedestrian_ue,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum LastVisitedCellInformation {
        nGRANCell(LastVisitedNGRANCellInformation),
        eUTRANCell(LastVisitedEUTRANCellInformation),
        uTRANCell(LastVisitedUTRANCellInformation),
        gERANCell(LastVisitedGERANCellInformation),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<LastVisitedNGRANCellInformation> for LastVisitedCellInformation {
        fn from(value: LastVisitedNGRANCellInformation) -> Self {
            Self::nGRANCell(value)
        }
    }
    impl From<LastVisitedEUTRANCellInformation> for LastVisitedCellInformation {
        fn from(value: LastVisitedEUTRANCellInformation) -> Self {
            Self::eUTRANCell(value)
        }
    }
    impl From<LastVisitedUTRANCellInformation> for LastVisitedCellInformation {
        fn from(value: LastVisitedUTRANCellInformation) -> Self {
            Self::uTRANCell(value)
        }
    }
    impl From<LastVisitedGERANCellInformation> for LastVisitedCellInformation {
        fn from(value: LastVisitedGERANCellInformation) -> Self {
            Self::gERANCell(value)
        }
    }
    impl From<ProtocolIEField> for LastVisitedCellInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LastVisitedCellItem {
        #[rasn(identifier = "lastVisitedCellInformation")]
        pub last_visited_cell_information: LastVisitedCellInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LastVisitedCellItem {
        pub fn new(
            last_visited_cell_information: LastVisitedCellInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                last_visited_cell_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct LastVisitedEUTRANCellInformation(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct LastVisitedGERANCellInformation(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LastVisitedNGRANCellInformation {
        #[rasn(identifier = "globalCellID")]
        pub global_cell_id: NGRANCGI,
        #[rasn(identifier = "cellType")]
        pub cell_type: CellType,
        #[rasn(identifier = "timeUEStayedInCell")]
        pub time_uestayed_in_cell: TimeUEStayedInCell,
        #[rasn(identifier = "timeUEStayedInCellEnhancedGranularity")]
        pub time_uestayed_in_cell_enhanced_granularity:
            Option<TimeUEStayedInCellEnhancedGranularity>,
        #[rasn(identifier = "hOCauseValue")]
        pub h_ocause_value: Option<Cause>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LastVisitedNGRANCellInformation {
        pub fn new(
            global_cell_id: NGRANCGI,
            cell_type: CellType,
            time_uestayed_in_cell: TimeUEStayedInCell,
            time_uestayed_in_cell_enhanced_granularity: Option<
                TimeUEStayedInCellEnhancedGranularity,
            >,
            h_ocause_value: Option<Cause>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_cell_id,
                cell_type,
                time_uestayed_in_cell,
                time_uestayed_in_cell_enhanced_granularity,
                h_ocause_value,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LastVisitedPSCellInformation {
        #[rasn(identifier = "pSCellID")]
        pub p_scell_id: Option<NGRANCGI>,
        #[rasn(value("0..=40950"), identifier = "timeStay")]
        pub time_stay: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LastVisitedPSCellInformation {
        pub fn new(
            p_scell_id: Option<NGRANCGI>,
            time_stay: u16,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_scell_id,
                time_stay,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct LastVisitedPSCellList(pub SequenceOf<LastVisitedPSCellInformation>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct LastVisitedUTRANCellInformation(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum LineType {
        dsl = 0,
        pon = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Links-to-log")]
    #[non_exhaustive]
    pub enum LinksToLog {
        uplink = 0,
        downlink = 1,
        #[rasn(identifier = "both-uplink-and-downlink")]
        both_uplink_and_downlink = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum LocationReportingAdditionalInfo {
        includePSCell = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=64", extensible))]
    pub struct LocationReportingReferenceID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LocationReportingRequestType {
        #[rasn(identifier = "eventType")]
        pub event_type: EventType,
        #[rasn(identifier = "reportArea")]
        pub report_area: ReportArea,
        #[rasn(identifier = "areaOfInterestList")]
        pub area_of_interest_list: Option<AreaOfInterestList>,
        #[rasn(identifier = "locationReportingReferenceIDToBeCancelled")]
        pub location_reporting_reference_idto_be_cancelled: Option<LocationReportingReferenceID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LocationReportingRequestType {
        pub fn new(
            event_type: EventType,
            report_area: ReportArea,
            area_of_interest_list: Option<AreaOfInterestList>,
            location_reporting_reference_idto_be_cancelled: Option<LocationReportingReferenceID>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                event_type,
                report_area,
                area_of_interest_list,
                location_reporting_reference_idto_be_cancelled,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LoggedMDTNr {
        #[rasn(identifier = "loggingInterval")]
        pub logging_interval: LoggingInterval,
        #[rasn(identifier = "loggingDuration")]
        pub logging_duration: LoggingDuration,
        #[rasn(identifier = "loggedMDTTrigger")]
        pub logged_mdttrigger: LoggedMDTTrigger,
        #[rasn(identifier = "bluetoothMeasurementConfiguration")]
        pub bluetooth_measurement_configuration: Option<BluetoothMeasurementConfiguration>,
        #[rasn(identifier = "wLANMeasurementConfiguration")]
        pub w_lanmeasurement_configuration: Option<WLANMeasurementConfiguration>,
        #[rasn(identifier = "sensorMeasurementConfiguration")]
        pub sensor_measurement_configuration: Option<SensorMeasurementConfiguration>,
        #[rasn(identifier = "areaScopeOfNeighCellsList")]
        pub area_scope_of_neigh_cells_list: Option<AreaScopeOfNeighCellsList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl LoggedMDTNr {
        pub fn new(
            logging_interval: LoggingInterval,
            logging_duration: LoggingDuration,
            logged_mdttrigger: LoggedMDTTrigger,
            bluetooth_measurement_configuration: Option<BluetoothMeasurementConfiguration>,
            w_lanmeasurement_configuration: Option<WLANMeasurementConfiguration>,
            sensor_measurement_configuration: Option<SensorMeasurementConfiguration>,
            area_scope_of_neigh_cells_list: Option<AreaScopeOfNeighCellsList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                logging_interval,
                logging_duration,
                logged_mdttrigger,
                bluetooth_measurement_configuration,
                w_lanmeasurement_configuration,
                sensor_measurement_configuration,
                area_scope_of_neigh_cells_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum LoggedMDTTrigger {
        periodical(()),
        eventTrigger(EventTrigger),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<()> for LoggedMDTTrigger {
        fn from(value: ()) -> Self {
            Self::periodical(value)
        }
    }
    impl From<EventTrigger> for LoggedMDTTrigger {
        fn from(value: EventTrigger) -> Self {
            Self::eventTrigger(value)
        }
    }
    impl From<ProtocolIEField> for LoggedMDTTrigger {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum LoggingDuration {
        m10 = 0,
        m20 = 1,
        m40 = 2,
        m60 = 3,
        m90 = 4,
        m120 = 5,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum LoggingInterval {
        ms320 = 0,
        ms640 = 1,
        ms1280 = 2,
        ms2560 = 3,
        ms5120 = 4,
        ms10240 = 5,
        ms20480 = 6,
        ms30720 = 7,
        ms40960 = 8,
        ms61440 = 9,
        infinity = 10,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct M1Configuration {
        #[rasn(identifier = "m1reportingTrigger")]
        pub m1reporting_trigger: M1ReportingTrigger,
        #[rasn(identifier = "m1thresholdEventA2")]
        pub m1threshold_event_a2: Option<M1ThresholdEventA2>,
        #[rasn(identifier = "m1periodicReporting")]
        pub m1periodic_reporting: Option<M1PeriodicReporting>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl M1Configuration {
        pub fn new(
            m1reporting_trigger: M1ReportingTrigger,
            m1threshold_event_a2: Option<M1ThresholdEventA2>,
            m1periodic_reporting: Option<M1PeriodicReporting>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m1reporting_trigger,
                m1threshold_event_a2,
                m1periodic_reporting,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct M1PeriodicReporting {
        #[rasn(identifier = "reportInterval")]
        pub report_interval: ReportIntervalMDT,
        #[rasn(identifier = "reportAmount")]
        pub report_amount: ReportAmountMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl M1PeriodicReporting {
        pub fn new(
            report_interval: ReportIntervalMDT,
            report_amount: ReportAmountMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                report_interval,
                report_amount,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum M1ReportingTrigger {
        periodic = 0,
        a2eventtriggered = 1,
        #[rasn(identifier = "a2eventtriggered-periodic")]
        a2eventtriggered_periodic = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct M1ThresholdEventA2 {
        #[rasn(identifier = "m1ThresholdType")]
        pub m1_threshold_type: M1ThresholdType,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl M1ThresholdEventA2 {
        pub fn new(
            m1_threshold_type: M1ThresholdType,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m1_threshold_type,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum M1ThresholdType {
        #[rasn(identifier = "threshold-RSRP")]
        threshold_RSRP(ThresholdRSRP),
        #[rasn(identifier = "threshold-RSRQ")]
        threshold_RSRQ(ThresholdRSRQ),
        #[rasn(identifier = "threshold-SINR")]
        threshold_SINR(ThresholdSINR),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<ThresholdRSRP> for M1ThresholdType {
        fn from(value: ThresholdRSRP) -> Self {
            Self::threshold_RSRP(value)
        }
    }
    impl From<ThresholdRSRQ> for M1ThresholdType {
        fn from(value: ThresholdRSRQ) -> Self {
            Self::threshold_RSRQ(value)
        }
    }
    impl From<ThresholdSINR> for M1ThresholdType {
        fn from(value: ThresholdSINR) -> Self {
            Self::threshold_SINR(value)
        }
    }
    impl From<ProtocolIEField> for M1ThresholdType {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct M4Configuration {
        pub m4period: M4period,
        #[rasn(identifier = "m4-links-to-log")]
        pub m4_links_to_log: LinksToLog,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl M4Configuration {
        pub fn new(
            m4period: M4period,
            m4_links_to_log: LinksToLog,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m4period,
                m4_links_to_log,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum M4ReportAmountMDT {
        r1 = 0,
        r2 = 1,
        r4 = 2,
        r8 = 3,
        r16 = 4,
        r32 = 5,
        r64 = 6,
        infinity = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum M4period {
        ms1024 = 0,
        ms2048 = 1,
        ms5120 = 2,
        ms10240 = 3,
        min1 = 4,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct M5Configuration {
        pub m5period: M5period,
        #[rasn(identifier = "m5-links-to-log")]
        pub m5_links_to_log: LinksToLog,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl M5Configuration {
        pub fn new(
            m5period: M5period,
            m5_links_to_log: LinksToLog,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m5period,
                m5_links_to_log,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum M5ReportAmountMDT {
        r1 = 0,
        r2 = 1,
        r4 = 2,
        r8 = 3,
        r16 = 4,
        r32 = 5,
        r64 = 6,
        infinity = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum M5period {
        ms1024 = 0,
        ms2048 = 1,
        ms5120 = 2,
        ms10240 = 3,
        min1 = 4,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct M6Configuration {
        #[rasn(identifier = "m6report-Interval")]
        pub m6report_interval: M6reportInterval,
        #[rasn(identifier = "m6-links-to-log")]
        pub m6_links_to_log: LinksToLog,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl M6Configuration {
        pub fn new(
            m6report_interval: M6reportInterval,
            m6_links_to_log: LinksToLog,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m6report_interval,
                m6_links_to_log,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum M6ReportAmountMDT {
        r1 = 0,
        r2 = 1,
        r4 = 2,
        r8 = 3,
        r16 = 4,
        r32 = 5,
        r64 = 6,
        infinity = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "M6report-Interval")]
    #[non_exhaustive]
    pub enum M6reportInterval {
        ms120 = 0,
        ms240 = 1,
        ms480 = 2,
        ms640 = 3,
        ms1024 = 4,
        ms2048 = 5,
        ms5120 = 6,
        ms10240 = 7,
        ms20480 = 8,
        ms40960 = 9,
        min1 = 10,
        min6 = 11,
        min12 = 12,
        min30 = 13,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct M7Configuration {
        pub m7period: M7period,
        #[rasn(identifier = "m7-links-to-log")]
        pub m7_links_to_log: LinksToLog,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl M7Configuration {
        pub fn new(
            m7period: M7period,
            m7_links_to_log: LinksToLog,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m7period,
                m7_links_to_log,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum M7ReportAmountMDT {
        r1 = 0,
        r2 = 1,
        r4 = 2,
        r8 = 3,
        r16 = 4,
        r32 = 5,
        r64 = 6,
        infinity = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=60", extensible))]
    pub struct M7period(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "MBS-ActiveSessionInformation-SourcetoTargetItem"
    )]
    #[non_exhaustive]
    pub struct MBSActiveSessionInformationSourcetoTargetItem {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        #[rasn(identifier = "mBS-ServiceArea")]
        pub m_bs_service_area: Option<MBSServiceArea>,
        #[rasn(identifier = "mBS-QoSFlowsToBeSetupList")]
        pub m_bs_qo_sflows_to_be_setup_list: MBSQoSFlowsToBeSetupList,
        #[rasn(identifier = "mBS-MappingandDataForwardingRequestList")]
        pub m_bs_mappingand_data_forwarding_request_list:
            Option<MBSMappingandDataForwardingRequestList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSActiveSessionInformationSourcetoTargetItem {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            m_bs_service_area: Option<MBSServiceArea>,
            m_bs_qo_sflows_to_be_setup_list: MBSQoSFlowsToBeSetupList,
            m_bs_mappingand_data_forwarding_request_list: Option<
                MBSMappingandDataForwardingRequestList,
            >,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                m_bs_service_area,
                m_bs_qo_sflows_to_be_setup_list,
                m_bs_mappingand_data_forwarding_request_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=256"),
        identifier = "MBS-ActiveSessionInformation-SourcetoTargetList"
    )]
    pub struct MBSActiveSessionInformationSourcetoTargetList(
        pub SequenceOf<MBSActiveSessionInformationSourcetoTargetItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "MBS-ActiveSessionInformation-TargettoSourceItem"
    )]
    #[non_exhaustive]
    pub struct MBSActiveSessionInformationTargettoSourceItem {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-DataForwardingResponseMRBList")]
        pub m_bs_data_forwarding_response_mrblist: Option<MBSDataForwardingResponseMRBList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSActiveSessionInformationTargettoSourceItem {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_data_forwarding_response_mrblist: Option<MBSDataForwardingResponseMRBList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_data_forwarding_response_mrblist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=256"),
        identifier = "MBS-ActiveSessionInformation-TargettoSourceList"
    )]
    pub struct MBSActiveSessionInformationTargettoSourceList(
        pub SequenceOf<MBSActiveSessionInformationTargettoSourceItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "MBS-AreaSessionID",
        value("0..=65535", extensible)
    )]
    pub struct MBSAreaSessionID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "MBS-AreaTAIList")]
    pub struct MBSAreaTAIList(pub SequenceOf<TAI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "MBS-AssistanceInformation")]
    #[non_exhaustive]
    pub enum MBSAssistanceInformation {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-DataForwardingResponseMRBItem")]
    #[non_exhaustive]
    pub struct MBSDataForwardingResponseMRBItem {
        #[rasn(identifier = "mRB-ID")]
        pub m_rb_id: MRBID,
        #[rasn(identifier = "dL-Forwarding-UPTNLInformation")]
        pub d_l_forwarding_uptnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "mRB-ProgressInformation")]
        pub m_rb_progress_information: Option<MRBProgressInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSDataForwardingResponseMRBItem {
        pub fn new(
            m_rb_id: MRBID,
            d_l_forwarding_uptnlinformation: UPTransportLayerInformation,
            m_rb_progress_information: Option<MRBProgressInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_rb_id,
                d_l_forwarding_uptnlinformation,
                m_rb_progress_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "MBS-DataForwardingResponseMRBList"
    )]
    pub struct MBSDataForwardingResponseMRBList(pub SequenceOf<MBSDataForwardingResponseMRBItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-DistributionReleaseRequestTransfer")]
    #[non_exhaustive]
    pub struct MBSDistributionReleaseRequestTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        #[rasn(identifier = "sharedNGU-UnicastTNLInformation")]
        pub shared_ngu_unicast_tnlinformation: Option<UPTransportLayerInformation>,
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSDistributionReleaseRequestTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            shared_ngu_unicast_tnlinformation: Option<UPTransportLayerInformation>,
            cause: Cause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                shared_ngu_unicast_tnlinformation,
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-DistributionSetupRequestTransfer")]
    #[non_exhaustive]
    pub struct MBSDistributionSetupRequestTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        #[rasn(identifier = "sharedNGU-UnicastTNLInformation")]
        pub shared_ngu_unicast_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSDistributionSetupRequestTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            shared_ngu_unicast_tnlinformation: Option<UPTransportLayerInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                shared_ngu_unicast_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-DistributionSetupResponseTransfer")]
    #[non_exhaustive]
    pub struct MBSDistributionSetupResponseTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        #[rasn(identifier = "sharedNGU-MulticastTNLInformation")]
        pub shared_ngu_multicast_tnlinformation: Option<SharedNGUMulticastTNLInformation>,
        #[rasn(identifier = "mBS-QoSFlowsToBeSetupList")]
        pub m_bs_qo_sflows_to_be_setup_list: MBSQoSFlowsToBeSetupList,
        #[rasn(identifier = "mBSSessionStatus")]
        pub m_bssession_status: MBSSessionStatus,
        #[rasn(identifier = "mBS-ServiceArea")]
        pub m_bs_service_area: Option<MBSServiceArea>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSDistributionSetupResponseTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            shared_ngu_multicast_tnlinformation: Option<SharedNGUMulticastTNLInformation>,
            m_bs_qo_sflows_to_be_setup_list: MBSQoSFlowsToBeSetupList,
            m_bssession_status: MBSSessionStatus,
            m_bs_service_area: Option<MBSServiceArea>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                shared_ngu_multicast_tnlinformation,
                m_bs_qo_sflows_to_be_setup_list,
                m_bssession_status,
                m_bs_service_area,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "MBS-DistributionSetupUnsuccessfulTransfer"
    )]
    #[non_exhaustive]
    pub struct MBSDistributionSetupUnsuccessfulTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        pub cause: Cause,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSDistributionSetupUnsuccessfulTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            cause: Cause,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                cause,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=65536"),
        identifier = "MBS-IntendedServiceAreaList"
    )]
    pub struct MBSIntendedServiceAreaList(pub SequenceOf<IntendedServiceAreaCoordinates>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-MappingandDataForwardingRequestItem")]
    #[non_exhaustive]
    pub struct MBSMappingandDataForwardingRequestItem {
        #[rasn(identifier = "mRB-ID")]
        pub m_rb_id: MRBID,
        #[rasn(identifier = "mBS-QoSFlowList")]
        pub m_bs_qo_sflow_list: MBSQoSFlowList,
        #[rasn(identifier = "mRB-ProgressInformation")]
        pub m_rb_progress_information: Option<MRBProgressInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSMappingandDataForwardingRequestItem {
        pub fn new(
            m_rb_id: MRBID,
            m_bs_qo_sflow_list: MBSQoSFlowList,
            m_rb_progress_information: Option<MRBProgressInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_rb_id,
                m_bs_qo_sflow_list,
                m_rb_progress_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "MBS-MappingandDataForwardingRequestList"
    )]
    pub struct MBSMappingandDataForwardingRequestList(
        pub SequenceOf<MBSMappingandDataForwardingRequestItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "MBS-NGUFailureIndication")]
    pub enum MBSNGUFailureIndication {
        locationindependent(MBSUPFailureIndication),
        locationdependent(MBSUPFailureIndicationList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<MBSUPFailureIndication> for MBSNGUFailureIndication {
        fn from(value: MBSUPFailureIndication) -> Self {
            Self::locationindependent(value)
        }
    }
    impl From<MBSUPFailureIndicationList> for MBSNGUFailureIndication {
        fn from(value: MBSUPFailureIndicationList) -> Self {
            Self::locationdependent(value)
        }
    }
    impl From<ProtocolIEField> for MBSNGUFailureIndication {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "MBS-QoSFlowList")]
    pub struct MBSQoSFlowList(pub SequenceOf<QosFlowIdentifier>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-QoSFlowsToBeSetupItem")]
    #[non_exhaustive]
    pub struct MBSQoSFlowsToBeSetupItem {
        #[rasn(identifier = "mBSqosFlowIdentifier")]
        pub m_bsqos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "mBSqosFlowLevelQosParameters")]
        pub m_bsqos_flow_level_qos_parameters: QosFlowLevelQosParameters,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSQoSFlowsToBeSetupItem {
        pub fn new(
            m_bsqos_flow_identifier: QosFlowIdentifier,
            m_bsqos_flow_level_qos_parameters: QosFlowLevelQosParameters,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bsqos_flow_identifier,
                m_bsqos_flow_level_qos_parameters,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "MBS-QoSFlowsToBeSetupList")]
    pub struct MBSQoSFlowsToBeSetupList(pub SequenceOf<MBSQoSFlowsToBeSetupItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "MBS-ServiceArea")]
    pub enum MBSServiceArea {
        locationindependent(MBSServiceAreaInformation),
        locationdependent(MBSServiceAreaInformationList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<MBSServiceAreaInformation> for MBSServiceArea {
        fn from(value: MBSServiceAreaInformation) -> Self {
            Self::locationindependent(value)
        }
    }
    impl From<MBSServiceAreaInformationList> for MBSServiceArea {
        fn from(value: MBSServiceAreaInformationList) -> Self {
            Self::locationdependent(value)
        }
    }
    impl From<ProtocolIEField> for MBSServiceArea {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8192"), identifier = "MBS-ServiceAreaCellList")]
    pub struct MBSServiceAreaCellList(pub SequenceOf<NRCGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-ServiceAreaInformation")]
    #[non_exhaustive]
    pub struct MBSServiceAreaInformation {
        #[rasn(identifier = "mBS-ServiceAreaCellList")]
        pub m_bs_service_area_cell_list: Option<MBSServiceAreaCellList>,
        #[rasn(identifier = "mBS-ServiceAreaTAIList")]
        pub m_bs_service_area_tailist: Option<MBSServiceAreaTAIList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSServiceAreaInformation {
        pub fn new(
            m_bs_service_area_cell_list: Option<MBSServiceAreaCellList>,
            m_bs_service_area_tailist: Option<MBSServiceAreaTAIList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_service_area_cell_list,
                m_bs_service_area_tailist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-ServiceAreaInformationItem")]
    #[non_exhaustive]
    pub struct MBSServiceAreaInformationItem {
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: MBSAreaSessionID,
        #[rasn(identifier = "mBS-ServiceAreaInformation")]
        pub m_bs_service_area_information: MBSServiceAreaInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSServiceAreaInformationItem {
        pub fn new(
            m_bs_area_session_id: MBSAreaSessionID,
            m_bs_service_area_information: MBSServiceAreaInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_area_session_id,
                m_bs_service_area_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=256"),
        identifier = "MBS-ServiceAreaInformationList"
    )]
    pub struct MBSServiceAreaInformationList(pub SequenceOf<MBSServiceAreaInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"), identifier = "MBS-ServiceAreaTAIList")]
    pub struct MBSServiceAreaTAIList(pub SequenceOf<TAI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "MBS-SessionFSAID")]
    pub struct MBSSessionFSAID(pub FixedOctetString<3usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "MBS-SessionFSAIDList")]
    pub struct MBSSessionFSAIDList(pub SequenceOf<MBSSessionFSAID>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-SessionID")]
    #[non_exhaustive]
    pub struct MBSSessionID {
        #[rasn(identifier = "tMGI")]
        pub t_mgi: TMGI,
        #[rasn(identifier = "nID")]
        pub n_id: Option<NID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionID {
        pub fn new(
            t_mgi: TMGI,
            n_id: Option<NID>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_mgi,
                n_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "MBS-SessionTNLInfo5GC")]
    pub enum MBSSessionTNLInfo5GC {
        locationindependent(SharedNGUMulticastTNLInformation),
        locationdependent(MBSSessionTNLInfo5GCList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<SharedNGUMulticastTNLInformation> for MBSSessionTNLInfo5GC {
        fn from(value: SharedNGUMulticastTNLInformation) -> Self {
            Self::locationindependent(value)
        }
    }
    impl From<MBSSessionTNLInfo5GCList> for MBSSessionTNLInfo5GC {
        fn from(value: MBSSessionTNLInfo5GCList) -> Self {
            Self::locationdependent(value)
        }
    }
    impl From<ProtocolIEField> for MBSSessionTNLInfo5GC {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-SessionTNLInfo5GCItem")]
    #[non_exhaustive]
    pub struct MBSSessionTNLInfo5GCItem {
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: MBSAreaSessionID,
        #[rasn(identifier = "sharedNGU-MulticastTNLInformation")]
        pub shared_ngu_multicast_tnlinformation: SharedNGUMulticastTNLInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionTNLInfo5GCItem {
        pub fn new(
            m_bs_area_session_id: MBSAreaSessionID,
            shared_ngu_multicast_tnlinformation: SharedNGUMulticastTNLInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_area_session_id,
                shared_ngu_multicast_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "MBS-SessionTNLInfo5GCList")]
    pub struct MBSSessionTNLInfo5GCList(pub SequenceOf<MBSSessionTNLInfo5GCItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "MBS-SessionTNLInfoNGRAN")]
    pub enum MBSSessionTNLInfoNGRAN {
        locationindependent(UPTransportLayerInformation),
        locationdependent(MBSSessionTNLInfoNGRANList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<UPTransportLayerInformation> for MBSSessionTNLInfoNGRAN {
        fn from(value: UPTransportLayerInformation) -> Self {
            Self::locationindependent(value)
        }
    }
    impl From<MBSSessionTNLInfoNGRANList> for MBSSessionTNLInfoNGRAN {
        fn from(value: MBSSessionTNLInfoNGRANList) -> Self {
            Self::locationdependent(value)
        }
    }
    impl From<ProtocolIEField> for MBSSessionTNLInfoNGRAN {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-SessionTNLInfoNGRANItem")]
    #[non_exhaustive]
    pub struct MBSSessionTNLInfoNGRANItem {
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: MBSAreaSessionID,
        #[rasn(identifier = "sharedNGU-UnicastTNLInformation")]
        pub shared_ngu_unicast_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionTNLInfoNGRANItem {
        pub fn new(
            m_bs_area_session_id: MBSAreaSessionID,
            shared_ngu_unicast_tnlinformation: Option<UPTransportLayerInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_area_session_id,
                shared_ngu_unicast_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "MBS-SessionTNLInfoNGRANList")]
    pub struct MBSSessionTNLInfoNGRANList(pub SequenceOf<MBSSessionTNLInfoNGRANItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "MBS-SupportIndicator")]
    #[non_exhaustive]
    pub enum MBSSupportIndicator {
        #[rasn(identifier = "multicast-supported")]
        multicast_supported = 0,
        #[rasn(
            extension_addition,
            identifier = "multicast-supported-with-reception-in-RRC-inactive"
        )]
        multicast_supported_with_reception_in_RRC_inactive = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "MBS-UP-FailureIndication")]
    #[non_exhaustive]
    pub enum MBSUPFailureIndication {
        #[rasn(identifier = "ng-u-path-failure-detected")]
        ng_u_path_failure_detected = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBS-UP-FailureIndicationItem")]
    #[non_exhaustive]
    pub struct MBSUPFailureIndicationItem {
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: MBSAreaSessionID,
        #[rasn(identifier = "mBS-UP-FailureIndication")]
        pub m_bs_up_failure_indication: MBSUPFailureIndication,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSUPFailureIndicationItem {
        pub fn new(
            m_bs_area_session_id: MBSAreaSessionID,
            m_bs_up_failure_indication: MBSUPFailureIndication,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_area_session_id,
                m_bs_up_failure_indication,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "MBS-UP-FailureIndicationList")]
    pub struct MBSUPFailureIndicationList(pub SequenceOf<MBSUPFailureIndicationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionFailedtoSetupItem {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionFailedtoSetupItem {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            cause: Cause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct MBSSessionFailedtoSetupList(pub SequenceOf<MBSSessionFailedtoSetupItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionReleaseResponseTransfer {
        #[rasn(identifier = "mBS-SessionTNLInfoNGRAN")]
        pub m_bs_session_tnlinfo_ngran: Option<MBSSessionTNLInfoNGRAN>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionReleaseResponseTransfer {
        pub fn new(
            m_bs_session_tnlinfo_ngran: Option<MBSSessionTNLInfoNGRAN>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_tnlinfo_ngran,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionSetupOrModFailureTransfer {
        pub cause: Cause,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionSetupOrModFailureTransfer {
        pub fn new(
            cause: Cause,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cause,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionSetupOrModRequestTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MBSSessionSetupOrModRequestTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionSetupOrModResponseTransfer {
        #[rasn(identifier = "mBS-SessionTNLInfoNGRAN")]
        pub m_bs_session_tnlinfo_ngran: Option<MBSSessionTNLInfoNGRAN>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionSetupOrModResponseTransfer {
        pub fn new(
            m_bs_session_tnlinfo_ngran: Option<MBSSessionTNLInfoNGRAN>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_tnlinfo_ngran,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionSetupRequestItem {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        #[rasn(identifier = "associatedMBSQosFlowSetupRequestList")]
        pub associated_mbsqos_flow_setup_request_list: Option<AssociatedMBSQosFlowSetupRequestList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionSetupRequestItem {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            associated_mbsqos_flow_setup_request_list: Option<AssociatedMBSQosFlowSetupRequestList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                associated_mbsqos_flow_setup_request_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct MBSSessionSetupRequestList(pub SequenceOf<MBSSessionSetupRequestItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionSetupResponseItem {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionSetupResponseItem {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct MBSSessionSetupResponseList(pub SequenceOf<MBSSessionSetupResponseItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionSetuporModifyRequestItem {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "mBS-AreaSessionID")]
        pub m_bs_area_session_id: Option<MBSAreaSessionID>,
        #[rasn(identifier = "associatedMBSQosFlowSetuporModifyRequestList")]
        pub associated_mbsqos_flow_setupor_modify_request_list:
            Option<AssociatedMBSQosFlowSetuporModifyRequestList>,
        #[rasn(identifier = "mBS-QosFlowToReleaseList")]
        pub m_bs_qos_flow_to_release_list: Option<QosFlowListWithCause>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionSetuporModifyRequestItem {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            m_bs_area_session_id: Option<MBSAreaSessionID>,
            associated_mbsqos_flow_setupor_modify_request_list: Option<
                AssociatedMBSQosFlowSetuporModifyRequestList,
            >,
            m_bs_qos_flow_to_release_list: Option<QosFlowListWithCause>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                m_bs_area_session_id,
                associated_mbsqos_flow_setupor_modify_request_list,
                m_bs_qos_flow_to_release_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct MBSSessionSetuporModifyRequestList(
        pub SequenceOf<MBSSessionSetuporModifyRequestItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum MBSSessionStatus {
        activated = 0,
        deactivated = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MBSSessionToReleaseItem {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MBSSessionToReleaseItem {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            cause: Cause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct MBSSessionToReleaseList(pub SequenceOf<MBSSessionToReleaseItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "MDT-Activation")]
    #[non_exhaustive]
    pub enum MDTActivation {
        #[rasn(identifier = "immediate-MDT-only")]
        immediate_MDT_only = 0,
        #[rasn(identifier = "logged-MDT-only")]
        logged_MDT_only = 1,
        #[rasn(identifier = "immediate-MDT-and-Trace")]
        immediate_MDT_and_Trace = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "MDT-AlignmentInfo")]
    pub enum MDTAlignmentInfo {
        #[rasn(identifier = "s-basedMDT")]
        s_basedMDT(NGRANTraceID),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<NGRANTraceID> for MDTAlignmentInfo {
        fn from(value: NGRANTraceID) -> Self {
            Self::s_basedMDT(value)
        }
    }
    impl From<ProtocolIEField> for MDTAlignmentInfo {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MDT-Configuration")]
    #[non_exhaustive]
    pub struct MDTConfiguration {
        #[rasn(identifier = "mdt-Config-NR")]
        pub mdt_config_nr: Option<MDTConfigurationNR>,
        #[rasn(identifier = "mdt-Config-EUTRA")]
        pub mdt_config_eutra: Option<MDTConfigurationEUTRA>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MDTConfiguration {
        pub fn new(
            mdt_config_nr: Option<MDTConfigurationNR>,
            mdt_config_eutra: Option<MDTConfigurationEUTRA>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                mdt_config_nr,
                mdt_config_eutra,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MDT-Configuration-EUTRA")]
    #[non_exhaustive]
    pub struct MDTConfigurationEUTRA {
        #[rasn(identifier = "mdt-Activation")]
        pub mdt_activation: MDTActivation,
        #[rasn(identifier = "areaScopeOfMDT")]
        pub area_scope_of_mdt: AreaScopeOfMDTEUTRA,
        #[rasn(identifier = "mDTMode")]
        pub m_dtmode: MDTModeEutra,
        #[rasn(identifier = "signallingBasedMDTPLMNList")]
        pub signalling_based_mdtplmnlist: Option<MDTPLMNList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MDTConfigurationEUTRA {
        pub fn new(
            mdt_activation: MDTActivation,
            area_scope_of_mdt: AreaScopeOfMDTEUTRA,
            m_dtmode: MDTModeEutra,
            signalling_based_mdtplmnlist: Option<MDTPLMNList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                mdt_activation,
                area_scope_of_mdt,
                m_dtmode,
                signalling_based_mdtplmnlist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MDT-Configuration-NR")]
    #[non_exhaustive]
    pub struct MDTConfigurationNR {
        #[rasn(identifier = "mdt-Activation")]
        pub mdt_activation: MDTActivation,
        #[rasn(identifier = "areaScopeOfMDT")]
        pub area_scope_of_mdt: AreaScopeOfMDTNR,
        #[rasn(identifier = "mDTModeNr")]
        pub m_dtmode_nr: MDTModeNr,
        #[rasn(identifier = "signallingBasedMDTPLMNList")]
        pub signalling_based_mdtplmnlist: Option<MDTPLMNList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MDTConfigurationNR {
        pub fn new(
            mdt_activation: MDTActivation,
            area_scope_of_mdt: AreaScopeOfMDTNR,
            m_dtmode_nr: MDTModeNr,
            signalling_based_mdtplmnlist: Option<MDTPLMNList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                mdt_activation,
                area_scope_of_mdt,
                m_dtmode_nr,
                signalling_based_mdtplmnlist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MDT-Location-Info")]
    #[non_exhaustive]
    pub struct MDTLocationInfo {
        #[rasn(identifier = "mDT-Location-Information")]
        pub m_dt_location_information: MDTLocationInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MDTLocationInfo {
        pub fn new(
            m_dt_location_information: MDTLocationInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_dt_location_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "MDT-Location-Information")]
    pub struct MDTLocationInformation(pub FixedBitString<8usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MDT-circle")]
    #[non_exhaustive]
    pub struct MDTCircle {
        #[rasn(identifier = "reference-location")]
        pub reference_location: OctetString,
        #[rasn(value("1..=65535"), identifier = "distance-radius")]
        pub distance_radius: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MDTCircle {
        pub fn new(
            reference_location: OctetString,
            distance_radius: u16,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                reference_location,
                distance_radius,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "MDT-polygon")]
    pub struct MDTPolygon(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct MDTModeEutra(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum MDTModeNr {
        immediateMDTNr(ImmediateMDTNr),
        loggedMDTNr(LoggedMDTNr),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<ImmediateMDTNr> for MDTModeNr {
        fn from(value: ImmediateMDTNr) -> Self {
            Self::immediateMDTNr(value)
        }
    }
    impl From<LoggedMDTNr> for MDTModeNr {
        fn from(value: LoggedMDTNr) -> Self {
            Self::loggedMDTNr(value)
        }
    }
    impl From<ProtocolIEField> for MDTModeNr {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct MDTPLMNList(pub SequenceOf<PLMNIdentity>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=16"))]
    pub struct MDTPLMNModificationList(pub SequenceOf<PLMNIdentity>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum MICOModeIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct MMSID(pub FixedOctetString<1usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "MN-only-MDT-collection")]
    #[non_exhaustive]
    pub enum MNOnlyMDTCollection {
        #[rasn(identifier = "mn-only")]
        mn_only = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "MRB-ID", value("1..=512", extensible))]
    pub struct MRBID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "MRB-ProgressInformation")]
    pub enum MRBProgressInformation {
        #[rasn(value("0..=4095"), identifier = "pDCP-SN-Length12")]
        pDCP_SN_Length12(u16),
        #[rasn(value("0..=262143"), identifier = "pDCP-SN-Length18")]
        pDCP_SN_Length18(u32),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<u16> for MRBProgressInformation {
        fn from(value: u16) -> Self {
            Self::pDCP_SN_Length12(value)
        }
    }
    impl From<u32> for MRBProgressInformation {
        fn from(value: u32) -> Self {
            Self::pDCP_SN_Length18(value)
        }
    }
    impl From<ProtocolIEField> for MRBProgressInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[doc = " M"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct MaskedIMEISV(pub FixedBitString<64usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "MaxNrofRS-IndexesToReport",
        value("1..=64", extensible)
    )]
    pub struct MaxNrofRSIndexesToReport(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=4095", extensible))]
    pub struct MaximumDataBurstVolume(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum MaximumIntegrityProtectedDataRate {
        bitrate64kbs = 0,
        #[rasn(identifier = "maximum-UE-rate")]
        maximum_UE_rate = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum MeasurementThresholdL1LoggedMDT {
        #[rasn(identifier = "threshold-RSRP")]
        threshold_RSRP(ThresholdRSRP),
        #[rasn(identifier = "threshold-RSRQ")]
        threshold_RSRQ(ThresholdRSRQ),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<ThresholdRSRP> for MeasurementThresholdL1LoggedMDT {
        fn from(value: ThresholdRSRP) -> Self {
            Self::threshold_RSRP(value)
        }
    }
    impl From<ThresholdRSRQ> for MeasurementThresholdL1LoggedMDT {
        fn from(value: ThresholdRSRQ) -> Self {
            Self::threshold_RSRQ(value)
        }
    }
    impl From<ProtocolIEField> for MeasurementThresholdL1LoggedMDT {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct MeasurementsToActivate(pub FixedBitString<8usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct MessageIdentifier(pub FixedBitString<16usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum MicoAllPLMN {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "MobileIAB-Authorized")]
    #[non_exhaustive]
    pub enum MobileIABAuthorized {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MobileIAB-MTUserLocationInformation")]
    #[non_exhaustive]
    pub struct MobileIABMTUserLocationInformation {
        #[rasn(identifier = "nRCGI")]
        pub n_rcgi: NRCGI,
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MobileIABMTUserLocationInformation {
        pub fn new(
            n_rcgi: NRCGI,
            t_ai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_rcgi,
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "MobileIAB-Supported")]
    #[non_exhaustive]
    pub enum MobileIABSupported {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum MobileIABNodeIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct MobilityInformation(pub FixedBitString<16usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MobilityRestrictionList {
        #[rasn(identifier = "servingPLMN")]
        pub serving_plmn: PLMNIdentity,
        #[rasn(identifier = "equivalentPLMNs")]
        pub equivalent_plmns: Option<EquivalentPLMNs>,
        #[rasn(identifier = "rATRestrictions")]
        pub r_atrestrictions: Option<RATRestrictions>,
        #[rasn(identifier = "forbiddenAreaInformation")]
        pub forbidden_area_information: Option<ForbiddenAreaInformation>,
        #[rasn(identifier = "serviceAreaInformation")]
        pub service_area_information: Option<ServiceAreaInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MobilityRestrictionList {
        pub fn new(
            serving_plmn: PLMNIdentity,
            equivalent_plmns: Option<EquivalentPLMNs>,
            r_atrestrictions: Option<RATRestrictions>,
            forbidden_area_information: Option<ForbiddenAreaInformation>,
            service_area_information: Option<ServiceAreaInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                serving_plmn,
                equivalent_plmns,
                r_atrestrictions,
                forbidden_area_information,
                service_area_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum MonitoringRequest {
        ul = 0,
        dl = 1,
        both = 2,
        stop = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MonitoringRequestonAvailableBitrate {
        #[rasn(identifier = "monitoringRequest")]
        pub monitoring_request: MonitoringRequest,
        #[rasn(identifier = "dlAvailableBitrateReportThresholds")]
        pub dl_available_bitrate_report_thresholds: Option<AvailableBitrateReportThresholdList>,
        #[rasn(identifier = "ulAvailableBitrateReportThresholds")]
        pub ul_available_bitrate_report_thresholds: Option<AvailableBitrateReportThresholdList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MonitoringRequestonAvailableBitrate {
        pub fn new(
            monitoring_request: MonitoringRequest,
            dl_available_bitrate_report_thresholds: Option<AvailableBitrateReportThresholdList>,
            ul_available_bitrate_report_thresholds: Option<AvailableBitrateReportThresholdList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                monitoring_request,
                dl_available_bitrate_report_thresholds,
                ul_available_bitrate_report_thresholds,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastGroupPagingArea {
        #[rasn(identifier = "mBS-AreaTAIList")]
        pub m_bs_area_tailist: MBSAreaTAIList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MulticastGroupPagingArea {
        pub fn new(
            m_bs_area_tailist: MBSAreaTAIList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_area_tailist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastGroupPagingAreaItem {
        #[rasn(identifier = "multicastGroupPagingArea")]
        pub multicast_group_paging_area: MulticastGroupPagingArea,
        #[rasn(identifier = "uE-PagingList")]
        pub u_e_paging_list: Option<UEPagingList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MulticastGroupPagingAreaItem {
        pub fn new(
            multicast_group_paging_area: MulticastGroupPagingArea,
            u_e_paging_list: Option<UEPagingList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                multicast_group_paging_area,
                u_e_paging_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct MulticastGroupPagingAreaList(pub SequenceOf<MulticastGroupPagingAreaItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionActivationRequestTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MulticastSessionActivationRequestTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionDeactivationRequestTransfer {
        #[rasn(identifier = "mBS-SessionID")]
        pub m_bs_session_id: MBSSessionID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl MulticastSessionDeactivationRequestTransfer {
        pub fn new(
            m_bs_session_id: MBSSessionID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                m_bs_session_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionUpdateRequestTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionUpdateRequestTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " N"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "N3IWF-ID")]
    pub enum N3IWFID {
        #[rasn(size("16"), identifier = "n3IWF-ID")]
        n3IWF_ID(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<BitString> for N3IWFID {
        fn from(value: BitString) -> Self {
            Self::n3IWF_ID(value)
        }
    }
    impl From<ProtocolIEField> for N3IWFID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct N6JitterInformation {
        #[rasn(value("-127..=127"), identifier = "n6JitterLowerBound")]
        pub n6_jitter_lower_bound: i8,
        #[rasn(value("-127..=127"), identifier = "n6JitterUpperBound")]
        pub n6_jitter_upper_bound: i8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl N6JitterInformation {
        pub fn new(
            n6_jitter_lower_bound: i8,
            n6_jitter_upper_bound: i8,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n6_jitter_lower_bound,
                n6_jitter_upper_bound,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "NAS-PDU")]
    pub struct NASPDU(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct NASSecurityParametersFromNGRAN(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "NB-IoT-DefaultPagingDRX")]
    #[non_exhaustive]
    pub enum NBIoTDefaultPagingDRX {
        rf128 = 0,
        rf256 = 1,
        rf512 = 2,
        rf1024 = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "NB-IoT-Paging-TimeWindow")]
    #[non_exhaustive]
    pub enum NBIoTPagingTimeWindow {
        s1 = 0,
        s2 = 1,
        s3 = 2,
        s4 = 3,
        s5 = 4,
        s6 = 5,
        s7 = 6,
        s8 = 7,
        s9 = 8,
        s10 = 9,
        s11 = 10,
        s12 = 11,
        s13 = 12,
        s14 = 13,
        s15 = 14,
        s16 = 15,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "NB-IoT-Paging-eDRXCycle")]
    #[non_exhaustive]
    pub enum NBIoTPagingEDRXCycle {
        hf2 = 0,
        hf4 = 1,
        hf6 = 2,
        hf8 = 3,
        hf10 = 4,
        hf12 = 5,
        hf14 = 6,
        hf16 = 7,
        hf32 = 8,
        hf64 = 9,
        hf128 = 10,
        hf256 = 11,
        hf512 = 12,
        hf1024 = 13,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NB-IoT-Paging-eDRXInfo")]
    #[non_exhaustive]
    pub struct NBIoTPagingEDRXInfo {
        #[rasn(identifier = "nB-IoT-Paging-eDRXCycle")]
        pub n_b_io_t_paging_e_drxcycle: NBIoTPagingEDRXCycle,
        #[rasn(identifier = "nB-IoT-Paging-TimeWindow")]
        pub n_b_io_t_paging_time_window: Option<NBIoTPagingTimeWindow>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NBIoTPagingEDRXInfo {
        pub fn new(
            n_b_io_t_paging_e_drxcycle: NBIoTPagingEDRXCycle,
            n_b_io_t_paging_time_window: Option<NBIoTPagingTimeWindow>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_b_io_t_paging_e_drxcycle,
                n_b_io_t_paging_time_window,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "NB-IoT-PagingDRX")]
    #[non_exhaustive]
    pub enum NBIoTPagingDRX {
        rf32 = 0,
        rf64 = 1,
        rf128 = 2,
        rf256 = 3,
        rf512 = 4,
        rf1024 = 5,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "NB-IoT-UEPriority",
        value("0..=255", extensible)
    )]
    pub struct NBIoTUEPriority(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGAPIESupportInformationRequestItem {
        #[rasn(identifier = "ngap-ProtocolIE-Id")]
        pub ngap_protocol_ie_id: ProtocolIEID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NGAPIESupportInformationRequestItem {
        pub fn new(
            ngap_protocol_ie_id: ProtocolIEID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                ngap_protocol_ie_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct NGAPIESupportInformationRequestList(
        pub SequenceOf<NGAPIESupportInformationRequestItem>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NGAPIESupportInformationResponseItemNgapProtocolIESupportInfo {
        supported = 0,
        #[rasn(identifier = "not-supported")]
        not_supported = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NGAPIESupportInformationResponseItemNgapProtocolIEPresenceInfo {
        present = 0,
        #[rasn(identifier = "not-present")]
        not_present = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGAPIESupportInformationResponseItem {
        #[rasn(identifier = "ngap-ProtocolIE-Id")]
        pub ngap_protocol_ie_id: ProtocolIEID,
        #[rasn(identifier = "ngap-ProtocolIESupportInfo")]
        pub ngap_protocol_iesupport_info:
            NGAPIESupportInformationResponseItemNgapProtocolIESupportInfo,
        #[rasn(identifier = "ngap-ProtocolIEPresenceInfo")]
        pub ngap_protocol_iepresence_info:
            NGAPIESupportInformationResponseItemNgapProtocolIEPresenceInfo,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NGAPIESupportInformationResponseItem {
        pub fn new(
            ngap_protocol_ie_id: ProtocolIEID,
            ngap_protocol_iesupport_info : NGAPIESupportInformationResponseItemNgapProtocolIESupportInfo,
            ngap_protocol_iepresence_info : NGAPIESupportInformationResponseItemNgapProtocolIEPresenceInfo,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                ngap_protocol_ie_id,
                ngap_protocol_iesupport_info,
                ngap_protocol_iepresence_info,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct NGAPIESupportInformationResponseList(
        pub SequenceOf<NGAPIESupportInformationResponseItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "NGRAN-CGI")]
    pub enum NGRANCGI {
        #[rasn(identifier = "nR-CGI")]
        nR_CGI(NRCGI),
        #[rasn(identifier = "eUTRA-CGI")]
        eUTRA_CGI(EUTRACGI),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<NRCGI> for NGRANCGI {
        fn from(value: NRCGI) -> Self {
            Self::nR_CGI(value)
        }
    }
    impl From<EUTRACGI> for NGRANCGI {
        fn from(value: EUTRACGI) -> Self {
            Self::eUTRA_CGI(value)
        }
    }
    impl From<ProtocolIEField> for NGRANCGI {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NGRAN-CellReportItem")]
    #[non_exhaustive]
    pub struct NGRANCellReportItem {
        #[rasn(identifier = "nGRAN-CGI")]
        pub n_gran_cgi: NGRANCGI,
        #[rasn(identifier = "nGRAN-CompositeAvailableCapacityGroup")]
        pub n_gran_composite_available_capacity_group: EUTRANCompositeAvailableCapacityGroup,
        #[rasn(identifier = "nGRAN-NumberOfActiveUEs")]
        pub n_gran_number_of_active_ues: Option<NGRANNumberOfActiveUEs>,
        #[rasn(identifier = "nGRAN-NoofRRCConnections")]
        pub n_gran_noof_rrcconnections: Option<NGRANNoofRRCConnections>,
        #[rasn(identifier = "nGRAN-RadioResourceStatus")]
        pub n_gran_radio_resource_status: Option<NGRANRadioResourceStatus>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NGRANCellReportItem {
        pub fn new(
            n_gran_cgi: NGRANCGI,
            n_gran_composite_available_capacity_group: EUTRANCompositeAvailableCapacityGroup,
            n_gran_number_of_active_ues: Option<NGRANNumberOfActiveUEs>,
            n_gran_noof_rrcconnections: Option<NGRANNoofRRCConnections>,
            n_gran_radio_resource_status: Option<NGRANRadioResourceStatus>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cgi,
                n_gran_composite_available_capacity_group,
                n_gran_number_of_active_ues,
                n_gran_noof_rrcconnections,
                n_gran_radio_resource_status,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "NGRAN-CellReportList")]
    pub struct NGRANCellReportList(pub SequenceOf<NGRANCellReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NGRAN-CellToReportItem")]
    #[non_exhaustive]
    pub struct NGRANCellToReportItem {
        #[rasn(identifier = "nGRAN-CGI")]
        pub n_gran_cgi: NGRANCGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NGRANCellToReportItem {
        pub fn new(
            n_gran_cgi: NGRANCGI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"), identifier = "NGRAN-CellToReportList")]
    pub struct NGRANCellToReportList(pub SequenceOf<NGRANCellToReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "NGRAN-NoofRRCConnections",
        value("1..=65536", extensible)
    )]
    pub struct NGRANNoofRRCConnections(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "NGRAN-NumberOfActiveUEs",
        value("0..=16777215", extensible)
    )]
    pub struct NGRANNumberOfActiveUEs(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NGRAN-RadioResourceStatus")]
    #[non_exhaustive]
    pub struct NGRANRadioResourceStatus {
        #[rasn(value("0..=100"), identifier = "dL-GBR-PRB-usage-for-MIMO")]
        pub d_l_gbr_prb_usage_for_mimo: u8,
        #[rasn(value("0..=100"), identifier = "uL-GBR-PRB-usage-for-MIMO")]
        pub u_l_gbr_prb_usage_for_mimo: u8,
        #[rasn(value("0..=100"), identifier = "dL-non-GBR-PRB-usage-for-MIMO")]
        pub d_l_non_gbr_prb_usage_for_mimo: u8,
        #[rasn(value("0..=100"), identifier = "uL-non-GBR-PRB-usage-for-MIMO")]
        pub u_l_non_gbr_prb_usage_for_mimo: u8,
        #[rasn(value("0..=100"), identifier = "dL-Total-PRB-usage-for-MIMO")]
        pub d_l_total_prb_usage_for_mimo: u8,
        #[rasn(value("0..=100"), identifier = "uL-Total-PRB-usage-for-MIMO")]
        pub u_l_total_prb_usage_for_mimo: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NGRANRadioResourceStatus {
        pub fn new(
            d_l_gbr_prb_usage_for_mimo: u8,
            u_l_gbr_prb_usage_for_mimo: u8,
            d_l_non_gbr_prb_usage_for_mimo: u8,
            u_l_non_gbr_prb_usage_for_mimo: u8,
            d_l_total_prb_usage_for_mimo: u8,
            u_l_total_prb_usage_for_mimo: u8,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_l_gbr_prb_usage_for_mimo,
                u_l_gbr_prb_usage_for_mimo,
                d_l_non_gbr_prb_usage_for_mimo,
                u_l_non_gbr_prb_usage_for_mimo,
                d_l_total_prb_usage_for_mimo,
                u_l_total_prb_usage_for_mimo,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NGRAN-ReportingStatusIEs")]
    #[non_exhaustive]
    pub struct NGRANReportingStatusIEs {
        #[rasn(identifier = "nGRAN-CellReportList")]
        pub n_gran_cell_report_list: NGRANCellReportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NGRANReportingStatusIEs {
        pub fn new(
            n_gran_cell_report_list: NGRANCellReportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cell_report_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NGRAN-ReportingSystemIEs")]
    #[non_exhaustive]
    pub struct NGRANReportingSystemIEs {
        #[rasn(identifier = "nGRAN-CellToReportList")]
        pub n_gran_cell_to_report_list: NGRANCellToReportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NGRANReportingSystemIEs {
        pub fn new(
            n_gran_cell_to_report_list: NGRANCellToReportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cell_to_report_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NGRAN-TNLAssociationToRemoveItem")]
    pub struct NGRANTNLAssociationToRemoveItem {
        #[rasn(identifier = "tNLAssociationTransportLayerAddress")]
        pub t_nlassociation_transport_layer_address: CPTransportLayerInformation,
        #[rasn(identifier = "tNLAssociationTransportLayerAddressAMF")]
        pub t_nlassociation_transport_layer_address_amf: Option<CPTransportLayerInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NGRANTNLAssociationToRemoveItem {
        pub fn new(
            t_nlassociation_transport_layer_address: CPTransportLayerInformation,
            t_nlassociation_transport_layer_address_amf: Option<CPTransportLayerInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_nlassociation_transport_layer_address,
                t_nlassociation_transport_layer_address_amf,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "NGRAN-TNLAssociationToRemoveList"
    )]
    pub struct NGRANTNLAssociationToRemoveList(pub SequenceOf<NGRANTNLAssociationToRemoveItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct NGRANTraceID(pub FixedOctetString<8usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct NID(pub FixedBitString<44usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "NPN-AccessInformation")]
    pub enum NPNAccessInformation {
        #[rasn(identifier = "pNI-NPN-Access-Information")]
        pNI_NPN_Access_Information(CellCAGList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<CellCAGList> for NPNAccessInformation {
        fn from(value: CellCAGList) -> Self {
            Self::pNI_NPN_Access_Information(value)
        }
    }
    impl From<ProtocolIEField> for NPNAccessInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "NPN-MobilityInformation")]
    pub enum NPNMobilityInformation {
        #[rasn(identifier = "sNPN-MobilityInformation")]
        sNPN_MobilityInformation(SNPNMobilityInformation),
        #[rasn(identifier = "pNI-NPN-MobilityInformation")]
        pNI_NPN_MobilityInformation(PNINPNMobilityInformation),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<SNPNMobilityInformation> for NPNMobilityInformation {
        fn from(value: SNPNMobilityInformation) -> Self {
            Self::sNPN_MobilityInformation(value)
        }
    }
    impl From<PNINPNMobilityInformation> for NPNMobilityInformation {
        fn from(value: PNINPNMobilityInformation) -> Self {
            Self::pNI_NPN_MobilityInformation(value)
        }
    }
    impl From<ProtocolIEField> for NPNMobilityInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "NPN-PagingAssistanceInformation")]
    pub enum NPNPagingAssistanceInformation {
        #[rasn(identifier = "pNI-NPN-PagingAssistance")]
        pNI_NPN_PagingAssistance(AllowedPNINPNList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<AllowedPNINPNList> for NPNPagingAssistanceInformation {
        fn from(value: AllowedPNINPNList) -> Self {
            Self::pNI_NPN_PagingAssistance(value)
        }
    }
    impl From<ProtocolIEField> for NPNPagingAssistanceInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "NPN-Support")]
    pub enum NPNSupport {
        sNPN(NID),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<NID> for NPNSupport {
        fn from(value: NID) -> Self {
            Self::sNPN(value)
        }
    }
    impl From<ProtocolIEField> for NPNSupport {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NRA2XServicesAuthorizedAerialUE {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NRA2XServicesAuthorizedAerialControllerUE {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NR-A2X-ServicesAuthorized")]
    #[non_exhaustive]
    pub struct NRA2XServicesAuthorized {
        #[rasn(identifier = "aerialUE")]
        pub aerial_ue: Option<NRA2XServicesAuthorizedAerialUE>,
        #[rasn(identifier = "aerialControllerUE")]
        pub aerial_controller_ue: Option<NRA2XServicesAuthorizedAerialControllerUE>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NRA2XServicesAuthorized {
        pub fn new(
            aerial_ue: Option<NRA2XServicesAuthorizedAerialUE>,
            aerial_controller_ue: Option<NRA2XServicesAuthorizedAerialControllerUE>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                aerial_ue,
                aerial_controller_ue,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NR-CGI")]
    #[non_exhaustive]
    pub struct NRCGI {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "nRCellIdentity")]
        pub n_rcell_identity: NRCellIdentity,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NRCGI {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            n_rcell_identity: NRCellIdentity,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                n_rcell_identity,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16384"), identifier = "NR-CGIList")]
    pub struct NRCGIList(pub SequenceOf<NRCGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"), identifier = "NR-CGIListForWarning")]
    pub struct NRCGIListForWarning(pub SequenceOf<NRCGI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "NR-PCI", value("0..=1007", extensible))]
    pub struct NRPCI(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "NR-Paging-Long-eDRX-Cycle-for-RRC-INACTIVE")]
    #[non_exhaustive]
    pub enum NRPagingLongEDRXCycleForRRCINACTIVE {
        hf2 = 0,
        hf4 = 1,
        hf8 = 2,
        hf16 = 3,
        hf32 = 4,
        hf64 = 5,
        hf128 = 6,
        hf256 = 7,
        hf512 = 8,
        hf1024 = 9,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "NR-Paging-Long-eDRX-Information-for-RRC-INACTIVE"
    )]
    #[non_exhaustive]
    pub struct NRPagingLongEDRXInformationForRRCINACTIVE {
        #[rasn(identifier = "nR-paging-Long-eDRX-Cycle-for-RRC-INACTIVE")]
        pub n_r_paging_long_e_drx_cycle_for_rrc_inactive: NRPagingLongEDRXCycleForRRCINACTIVE,
        #[rasn(identifier = "nR-paging-Time-Window-for-RRC-INACTIVE")]
        pub n_r_paging_time_window_for_rrc_inactive: NRPagingTimeWindowForRRCINACTIVE,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NRPagingLongEDRXInformationForRRCINACTIVE {
        pub fn new(
            n_r_paging_long_e_drx_cycle_for_rrc_inactive: NRPagingLongEDRXCycleForRRCINACTIVE,
            n_r_paging_time_window_for_rrc_inactive: NRPagingTimeWindowForRRCINACTIVE,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_r_paging_long_e_drx_cycle_for_rrc_inactive,
                n_r_paging_time_window_for_rrc_inactive,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "NR-Paging-Time-Window")]
    #[non_exhaustive]
    pub enum NRPagingTimeWindow {
        s1 = 0,
        s2 = 1,
        s3 = 2,
        s4 = 3,
        s5 = 4,
        s6 = 5,
        s7 = 6,
        s8 = 7,
        s9 = 8,
        s10 = 9,
        s11 = 10,
        s12 = 11,
        s13 = 12,
        s14 = 13,
        s15 = 14,
        s16 = 15,
        #[rasn(extension_addition)]
        s17 = 16,
        #[rasn(extension_addition)]
        s18 = 17,
        #[rasn(extension_addition)]
        s19 = 18,
        #[rasn(extension_addition)]
        s20 = 19,
        #[rasn(extension_addition)]
        s21 = 20,
        #[rasn(extension_addition)]
        s22 = 21,
        #[rasn(extension_addition)]
        s23 = 22,
        #[rasn(extension_addition)]
        s24 = 23,
        #[rasn(extension_addition)]
        s25 = 24,
        #[rasn(extension_addition)]
        s26 = 25,
        #[rasn(extension_addition)]
        s27 = 26,
        #[rasn(extension_addition)]
        s28 = 27,
        #[rasn(extension_addition)]
        s29 = 28,
        #[rasn(extension_addition)]
        s30 = 29,
        #[rasn(extension_addition)]
        s31 = 30,
        #[rasn(extension_addition)]
        s32 = 31,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "NR-Paging-Time-Window-for-RRC-INACTIVE")]
    #[non_exhaustive]
    pub enum NRPagingTimeWindowForRRCINACTIVE {
        s1 = 0,
        s2 = 1,
        s3 = 2,
        s4 = 3,
        s5 = 4,
        s6 = 5,
        s7 = 6,
        s8 = 7,
        s9 = 8,
        s10 = 9,
        s11 = 10,
        s12 = 11,
        s13 = 12,
        s14 = 13,
        s15 = 14,
        s16 = 15,
        s17 = 16,
        s18 = 17,
        s19 = 18,
        s20 = 19,
        s21 = 20,
        s22 = 21,
        s23 = 22,
        s24 = 23,
        s25 = 24,
        s26 = 25,
        s27 = 26,
        s28 = 27,
        s29 = 28,
        s30 = 29,
        s31 = 30,
        s32 = 31,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "NR-Paging-eDRX-Cycle")]
    #[non_exhaustive]
    pub enum NRPagingEDRXCycle {
        hfquarter = 0,
        hfhalf = 1,
        hf1 = 2,
        hf2 = 3,
        hf4 = 4,
        hf8 = 5,
        hf16 = 6,
        hf32 = 7,
        hf64 = 8,
        hf128 = 9,
        hf256 = 10,
        hf512 = 11,
        hf1024 = 12,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NR-PagingeDRXInformation")]
    #[non_exhaustive]
    pub struct NRPagingeDRXInformation {
        #[rasn(identifier = "nR-paging-eDRX-Cycle")]
        pub n_r_paging_e_drx_cycle: NRPagingEDRXCycle,
        #[rasn(identifier = "nR-paging-Time-Window")]
        pub n_r_paging_time_window: Option<NRPagingTimeWindow>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NRPagingeDRXInformation {
        pub fn new(
            n_r_paging_e_drx_cycle: NRPagingEDRXCycle,
            n_r_paging_time_window: Option<NRPagingTimeWindow>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_r_paging_e_drx_cycle,
                n_r_paging_time_window,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=3279165"))]
    pub struct NRARFCN(pub u32);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct NRCellIdentity(pub FixedBitString<36usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=1024", extensible))]
    pub struct NRFrequencyBand(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"), identifier = "NRFrequencyBand-List")]
    pub struct NRFrequencyBandList(pub SequenceOf<NRFrequencyBandItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NRFrequencyBandItem {
        #[rasn(identifier = "nr-frequency-band")]
        pub nr_frequency_band: NRFrequencyBand,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl NRFrequencyBandItem {
        pub fn new(
            nr_frequency_band: NRFrequencyBand,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                nr_frequency_band,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NRFrequencyInfo {
        #[rasn(identifier = "nrARFCN")]
        pub nr_arfcn: NRARFCN,
        #[rasn(identifier = "frequencyBand-List")]
        pub frequency_band_list: NRFrequencyBandList,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl NRFrequencyInfo {
        pub fn new(
            nr_arfcn: NRARFCN,
            frequency_band_list: NRFrequencyBandList,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                nr_arfcn,
                frequency_band_list,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct NRMobilityHistoryReport(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NRNTNTAIInformation {
        #[rasn(identifier = "servingPLMN")]
        pub serving_plmn: PLMNIdentity,
        #[rasn(identifier = "tACListInNRNTN")]
        pub t_aclist_in_nrntn: TACListInNRNTN,
        #[rasn(identifier = "uELocationDerivedTACInNRNTN")]
        pub u_elocation_derived_tacin_nrntn: Option<TAC>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NRNTNTAIInformation {
        pub fn new(
            serving_plmn: PLMNIdentity,
            t_aclist_in_nrntn: TACListInNRNTN,
            u_elocation_derived_tacin_nrntn: Option<TAC>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                serving_plmn,
                t_aclist_in_nrntn,
                u_elocation_derived_tacin_nrntn,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "NRPPa-PDU")]
    pub struct NRPPaPDU(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct NRUERLFReportContainer(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NRUESidelinkAggregateMaximumBitrate {
        #[rasn(identifier = "uESidelinkAggregateMaximumBitRate")]
        pub u_esidelink_aggregate_maximum_bit_rate: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NRUESidelinkAggregateMaximumBitrate {
        pub fn new(
            u_esidelink_aggregate_maximum_bit_rate: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_esidelink_aggregate_maximum_bit_rate,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NRV2XServicesAuthorized {
        #[rasn(identifier = "vehicleUE")]
        pub vehicle_ue: Option<VehicleUE>,
        #[rasn(identifier = "pedestrianUE")]
        pub pedestrian_ue: Option<PedestrianUE>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NRV2XServicesAuthorized {
        pub fn new(
            vehicle_ue: Option<VehicleUE>,
            pedestrian_ue: Option<PedestrianUE>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                vehicle_ue,
                pedestrian_ue,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("16", extensible))]
    pub struct NRencryptionAlgorithms(pub BitString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("16", extensible))]
    pub struct NRintegrityProtectionAlgorithms(pub BitString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "NSAG-ID", value("0..=255", extensible))]
    pub struct NSAGID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "NTN-Geographical-Area-Item")]
    pub enum NTNGeographicalAreaItem {
        circle(MDTCircle),
        polygon(MDTPolygon),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<MDTCircle> for NTNGeographicalAreaItem {
        fn from(value: MDTCircle) -> Self {
            Self::circle(value)
        }
    }
    impl From<MDTPolygon> for NTNGeographicalAreaItem {
        fn from(value: MDTPolygon) -> Self {
            Self::polygon(value)
        }
    }
    impl From<ProtocolIEField> for NTNGeographicalAreaItem {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "NTN-Geographical-Area-List")]
    pub struct NTNGeographicalAreaList(pub SequenceOf<NTNGeographicalAreaItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NetworkControlledRepeaterAuthorized {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=256", extensible))]
    pub struct NetworkInstance(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NetworkSliceAreaScopeofMDT {
        #[rasn(identifier = "networkSliceListforMDT")]
        pub network_slice_listfor_mdt: NetworkSliceListforMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NetworkSliceAreaScopeofMDT {
        pub fn new(
            network_slice_listfor_mdt: NetworkSliceListforMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                network_slice_listfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NetworkSliceItemforMDT {
        #[rasn(identifier = "plmnID")]
        pub plmn_id: PLMNIdentity,
        #[rasn(identifier = "sliceMDTList")]
        pub slice_mdtlist: SliceMDTList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NetworkSliceItemforMDT {
        pub fn new(
            plmn_id: PLMNIdentity,
            slice_mdtlist: SliceMDTList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                plmn_id,
                slice_mdtlist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct NetworkSliceListforMDT(pub SequenceOf<NetworkSliceItemforMDT>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NewSecurityContextInd {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=7"))]
    pub struct NextHopChainingCount(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NextPagingAreaScope {
        same = 0,
        changed = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "NgENB-ID")]
    pub enum NgENBID {
        #[rasn(size("20"), identifier = "macroNgENB-ID")]
        macroNgENB_ID(BitString),
        #[rasn(size("18"), identifier = "shortMacroNgENB-ID")]
        shortMacroNgENB_ID(BitString),
        #[rasn(size("21"), identifier = "longMacroNgENB-ID")]
        longMacroNgENB_ID(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<ProtocolIEField> for NgENBID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NoPDUSessionIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NonDynamic5QIDescriptor {
        #[rasn(identifier = "fiveQI")]
        pub five_qi: FiveQI,
        #[rasn(identifier = "priorityLevelQos")]
        pub priority_level_qos: Option<PriorityLevelQos>,
        #[rasn(identifier = "averagingWindow")]
        pub averaging_window: Option<AveragingWindow>,
        #[rasn(identifier = "maximumDataBurstVolume")]
        pub maximum_data_burst_volume: Option<MaximumDataBurstVolume>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NonDynamic5QIDescriptor {
        pub fn new(
            five_qi: FiveQI,
            priority_level_qos: Option<PriorityLevelQos>,
            averaging_window: Option<AveragingWindow>,
            maximum_data_burst_volume: Option<MaximumDataBurstVolume>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                five_qi,
                priority_level_qos,
                averaging_window,
                maximum_data_burst_volume,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct NotAllowedTACs(pub SequenceOf<TAC>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NotificationCause {
        fulfilled = 0,
        #[rasn(identifier = "not-fulfilled")]
        not_fulfilled = 1,
        #[rasn(extension_addition, identifier = "not-fulfilled-DL")]
        not_fulfilled_DL = 2,
        #[rasn(extension_addition, identifier = "not-fulfilled-UL")]
        not_fulfilled_UL = 3,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NotificationCellItemNotifyFlag {
        activated = 0,
        deactivated = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NotificationCell-Item")]
    #[non_exhaustive]
    pub struct NotificationCellItem {
        #[rasn(identifier = "nGRAN-CGI")]
        pub n_gran_cgi: NGRANCGI,
        #[rasn(identifier = "notifyFlag")]
        pub notify_flag: NotificationCellItemNotifyFlag,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl NotificationCellItem {
        pub fn new(
            n_gran_cgi: NGRANCGI,
            notify_flag: NotificationCellItemNotifyFlag,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cgi,
                notify_flag,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16384"))]
    pub struct NotificationCellList(pub SequenceOf<NotificationCellItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NotificationControl {
        #[rasn(identifier = "notification-requested")]
        notification_requested = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NotifySourceNGRANNode {
        notifySource = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=65535"))]
    pub struct NumberOfBroadcasts(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=65535"))]
    pub struct NumberOfBroadcastsRequested(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NumberOfMeasurementReportingLevels {
        n2 = 0,
        n3 = 1,
        n4 = 2,
        n5 = 3,
        n10 = 4,
        #[rasn(extension_addition)]
        n0 = 5,
    }
    #[doc = " O"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum OnboardingSupport {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum OverloadAction {
        #[rasn(identifier = "reject-non-emergency-mo-dt")]
        reject_non_emergency_mo_dt = 0,
        #[rasn(identifier = "reject-rrc-cr-signalling")]
        reject_rrc_cr_signalling = 1,
        #[rasn(identifier = "permit-emergency-sessions-and-mobile-terminated-services-only")]
        permit_emergency_sessions_and_mobile_terminated_services_only = 2,
        #[rasn(identifier = "permit-high-priority-sessions-and-mobile-terminated-services-only")]
        permit_high_priority_sessions_and_mobile_terminated_services_only = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum OverloadResponse {
        overloadAction(OverloadAction),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<OverloadAction> for OverloadResponse {
        fn from(value: OverloadAction) -> Self {
            Self::overloadAction(value)
        }
    }
    impl From<ProtocolIEField> for OverloadResponse {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct OverloadStartNSSAIItem {
        #[rasn(identifier = "sliceOverloadList")]
        pub slice_overload_list: SliceOverloadList,
        #[rasn(identifier = "sliceOverloadResponse")]
        pub slice_overload_response: Option<OverloadResponse>,
        #[rasn(identifier = "sliceTrafficLoadReductionIndication")]
        pub slice_traffic_load_reduction_indication: Option<TrafficLoadReductionIndication>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl OverloadStartNSSAIItem {
        pub fn new(
            slice_overload_list: SliceOverloadList,
            slice_overload_response: Option<OverloadResponse>,
            slice_traffic_load_reduction_indication: Option<TrafficLoadReductionIndication>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                slice_overload_list,
                slice_overload_response,
                slice_traffic_load_reduction_indication,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct OverloadStartNSSAIList(pub SequenceOf<OverloadStartNSSAIItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PC5FlowBitRates {
        #[rasn(identifier = "guaranteedFlowBitRate")]
        pub guaranteed_flow_bit_rate: BitRate,
        #[rasn(identifier = "maximumFlowBitRate")]
        pub maximum_flow_bit_rate: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PC5FlowBitRates {
        pub fn new(
            guaranteed_flow_bit_rate: BitRate,
            maximum_flow_bit_rate: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                guaranteed_flow_bit_rate,
                maximum_flow_bit_rate,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PC5QoSFlowItem {
        #[rasn(identifier = "pQI")]
        pub p_qi: FiveQI,
        #[rasn(identifier = "pc5FlowBitRates")]
        pub pc5_flow_bit_rates: Option<PC5FlowBitRates>,
        pub range: Option<Range>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PC5QoSFlowItem {
        pub fn new(
            p_qi: FiveQI,
            pc5_flow_bit_rates: Option<PC5FlowBitRates>,
            range: Option<Range>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_qi,
                pc5_flow_bit_rates,
                range,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=2048"))]
    pub struct PC5QoSFlowList(pub SequenceOf<PC5QoSFlowItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PC5QoSParameters {
        #[rasn(identifier = "pc5QoSFlowList")]
        pub pc5_qo_sflow_list: PC5QoSFlowList,
        #[rasn(identifier = "pc5LinkAggregateBitRates")]
        pub pc5_link_aggregate_bit_rates: Option<BitRate>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PC5QoSParameters {
        pub fn new(
            pc5_qo_sflow_list: PC5QoSFlowList,
            pc5_link_aggregate_bit_rates: Option<BitRate>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                pc5_qo_sflow_list,
                pc5_link_aggregate_bit_rates,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct PCIListForMDT(pub SequenceOf<NRPCI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionAggregateMaximumBitRate {
        #[rasn(identifier = "pDUSessionAggregateMaximumBitRateDL")]
        pub p_dusession_aggregate_maximum_bit_rate_dl: BitRate,
        #[rasn(identifier = "pDUSessionAggregateMaximumBitRateUL")]
        pub p_dusession_aggregate_maximum_bit_rate_ul: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionAggregateMaximumBitRate {
        pub fn new(
            p_dusession_aggregate_maximum_bit_rate_dl: BitRate,
            p_dusession_aggregate_maximum_bit_rate_ul: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_aggregate_maximum_bit_rate_dl,
                p_dusession_aggregate_maximum_bit_rate_ul,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionForPagingItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "pagingPolicyDifferentiationList")]
        pub paging_policy_differentiation_list: PagingPolicyDifferentiationList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionForPagingItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            paging_policy_differentiation_list: PagingPolicyDifferentiationList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                paging_policy_differentiation_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionForPagingList(pub SequenceOf<PDUSessionForPagingItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct PDUSessionID(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionListMTCommHReq(pub SequenceOf<PDUSessionListMTCommHReqItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "PDUSessionListMTCommHReq-Item")]
    #[non_exhaustive]
    pub struct PDUSessionListMTCommHReqItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionListMTCommHReqItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255", extensible))]
    pub struct PDUSessionPairID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceAdmittedItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "handoverRequestAcknowledgeTransfer")]
        pub handover_request_acknowledge_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceAdmittedItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            handover_request_acknowledge_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                handover_request_acknowledge_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceAdmittedList(pub SequenceOf<PDUSessionResourceAdmittedItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToModifyItemModCfm {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(
            value("0.."),
            identifier = "pDUSessionResourceModifyIndicationUnsuccessfulTransfer"
        )]
        pub p_dusession_resource_modify_indication_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToModifyItemModCfm {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_modify_indication_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_modify_indication_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToModifyItemModRes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(
            value("0.."),
            identifier = "pDUSessionResourceModifyUnsuccessfulTransfer"
        )]
        pub p_dusession_resource_modify_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToModifyItemModRes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_modify_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_modify_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToModifyListModCfm(
        pub SequenceOf<PDUSessionResourceFailedToModifyItemModCfm>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToModifyListModRes(
        pub SequenceOf<PDUSessionResourceFailedToModifyItemModRes>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToResumeItemRESReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToResumeItemRESReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            cause: Cause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToResumeItemRESRes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToResumeItemRESRes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            cause: Cause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToResumeListRESReq(
        pub SequenceOf<PDUSessionResourceFailedToResumeItemRESReq>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToResumeListRESRes(
        pub SequenceOf<PDUSessionResourceFailedToResumeItemRESRes>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToSetupItemCxtFail {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(
            value("0.."),
            identifier = "pDUSessionResourceSetupUnsuccessfulTransfer"
        )]
        pub p_dusession_resource_setup_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToSetupItemCxtFail {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_setup_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_setup_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToSetupItemCxtRes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(
            value("0.."),
            identifier = "pDUSessionResourceSetupUnsuccessfulTransfer"
        )]
        pub p_dusession_resource_setup_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToSetupItemCxtRes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_setup_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_setup_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToSetupItemHOAck {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(
            value("0.."),
            identifier = "handoverResourceAllocationUnsuccessfulTransfer"
        )]
        pub handover_resource_allocation_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToSetupItemHOAck {
        pub fn new(
            p_dusession_id: PDUSessionID,
            handover_resource_allocation_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                handover_resource_allocation_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToSetupItemPSReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pathSwitchRequestSetupFailedTransfer")]
        pub path_switch_request_setup_failed_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToSetupItemPSReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            path_switch_request_setup_failed_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                path_switch_request_setup_failed_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceFailedToSetupItemSURes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(
            value("0.."),
            identifier = "pDUSessionResourceSetupUnsuccessfulTransfer"
        )]
        pub p_dusession_resource_setup_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceFailedToSetupItemSURes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_setup_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_setup_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToSetupListCxtFail(
        pub SequenceOf<PDUSessionResourceFailedToSetupItemCxtFail>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToSetupListCxtRes(
        pub SequenceOf<PDUSessionResourceFailedToSetupItemCxtRes>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToSetupListHOAck(
        pub SequenceOf<PDUSessionResourceFailedToSetupItemHOAck>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToSetupListPSReq(
        pub SequenceOf<PDUSessionResourceFailedToSetupItemPSReq>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceFailedToSetupListSURes(
        pub SequenceOf<PDUSessionResourceFailedToSetupItemSURes>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceHandoverItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "handoverCommandTransfer")]
        pub handover_command_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceHandoverItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            handover_command_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                handover_command_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceHandoverList(pub SequenceOf<PDUSessionResourceHandoverItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceInformationItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "qosFlowInformationList")]
        pub qos_flow_information_list: QosFlowInformationList,
        #[rasn(identifier = "dRBsToQosFlowsMappingList")]
        pub d_rbs_to_qos_flows_mapping_list: Option<DRBsToQosFlowsMappingList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceInformationItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            qos_flow_information_list: QosFlowInformationList,
            d_rbs_to_qos_flows_mapping_list: Option<DRBsToQosFlowsMappingList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                qos_flow_information_list,
                d_rbs_to_qos_flows_mapping_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceInformationList(pub SequenceOf<PDUSessionResourceInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceItemCxtRelCpl {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceItemCxtRelCpl {
        pub fn new(
            p_dusession_id: PDUSessionID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceItemCxtRelReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceItemCxtRelReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceItemHORqd {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "handoverRequiredTransfer")]
        pub handover_required_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceItemHORqd {
        pub fn new(
            p_dusession_id: PDUSessionID,
            handover_required_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                handover_required_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceListCxtRelCpl(pub SequenceOf<PDUSessionResourceItemCxtRelCpl>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceListCxtRelReq(pub SequenceOf<PDUSessionResourceItemCxtRelReq>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceListHORqd(pub SequenceOf<PDUSessionResourceItemHORqd>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyConfirmTransfer {
        #[rasn(identifier = "qosFlowModifyConfirmList")]
        pub qos_flow_modify_confirm_list: QosFlowModifyConfirmList,
        #[rasn(identifier = "uLNGU-UP-TNLInformation")]
        pub u_lngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "additionalNG-UUPTNLInformation")]
        pub additional_ng_uuptnlinformation: Option<UPTransportLayerInformationPairList>,
        #[rasn(identifier = "qosFlowFailedToModifyList")]
        pub qos_flow_failed_to_modify_list: Option<QosFlowListWithCause>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyConfirmTransfer {
        pub fn new(
            qos_flow_modify_confirm_list: QosFlowModifyConfirmList,
            u_lngu_up_tnlinformation: UPTransportLayerInformation,
            additional_ng_uuptnlinformation: Option<UPTransportLayerInformationPairList>,
            qos_flow_failed_to_modify_list: Option<QosFlowListWithCause>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_modify_confirm_list,
                u_lngu_up_tnlinformation,
                additional_ng_uuptnlinformation,
                qos_flow_failed_to_modify_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyIndicationTransfer {
        #[rasn(identifier = "dLQosFlowPerTNLInformation")]
        pub d_lqos_flow_per_tnlinformation: QosFlowPerTNLInformation,
        #[rasn(identifier = "additionalDLQosFlowPerTNLInformation")]
        pub additional_dlqos_flow_per_tnlinformation: Option<QosFlowPerTNLInformationList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyIndicationTransfer {
        pub fn new(
            d_lqos_flow_per_tnlinformation: QosFlowPerTNLInformation,
            additional_dlqos_flow_per_tnlinformation: Option<QosFlowPerTNLInformationList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_lqos_flow_per_tnlinformation,
                additional_dlqos_flow_per_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyIndicationUnsuccessfulTransfer {
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyIndicationUnsuccessfulTransfer {
        pub fn new(cause: Cause, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyItemModCfm {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pDUSessionResourceModifyConfirmTransfer")]
        pub p_dusession_resource_modify_confirm_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyItemModCfm {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_modify_confirm_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_modify_confirm_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyItemModInd {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(
            value("0.."),
            identifier = "pDUSessionResourceModifyIndicationTransfer"
        )]
        pub p_dusession_resource_modify_indication_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyItemModInd {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_modify_indication_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_modify_indication_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyItemModReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "nAS-PDU")]
        pub n_as_pdu: Option<NASPDU>,
        #[rasn(value("0.."), identifier = "pDUSessionResourceModifyRequestTransfer")]
        pub p_dusession_resource_modify_request_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyItemModReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            n_as_pdu: Option<NASPDU>,
            p_dusession_resource_modify_request_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                n_as_pdu,
                p_dusession_resource_modify_request_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyItemModRes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pDUSessionResourceModifyResponseTransfer")]
        pub p_dusession_resource_modify_response_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyItemModRes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_modify_response_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_modify_response_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceModifyListModCfm(
        pub SequenceOf<PDUSessionResourceModifyItemModCfm>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceModifyListModInd(
        pub SequenceOf<PDUSessionResourceModifyItemModInd>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceModifyListModReq(
        pub SequenceOf<PDUSessionResourceModifyItemModReq>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceModifyListModRes(
        pub SequenceOf<PDUSessionResourceModifyItemModRes>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyRequestTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceModifyRequestTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyResponseTransfer {
        #[rasn(identifier = "dL-NGU-UP-TNLInformation")]
        pub d_l_ngu_up_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "uL-NGU-UP-TNLInformation")]
        pub u_l_ngu_up_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "qosFlowAddOrModifyResponseList")]
        pub qos_flow_add_or_modify_response_list: Option<QosFlowAddOrModifyResponseList>,
        #[rasn(identifier = "additionalDLQosFlowPerTNLInformation")]
        pub additional_dlqos_flow_per_tnlinformation: Option<QosFlowPerTNLInformationList>,
        #[rasn(identifier = "qosFlowFailedToAddOrModifyList")]
        pub qos_flow_failed_to_add_or_modify_list: Option<QosFlowListWithCause>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyResponseTransfer {
        pub fn new(
            d_l_ngu_up_tnlinformation: Option<UPTransportLayerInformation>,
            u_l_ngu_up_tnlinformation: Option<UPTransportLayerInformation>,
            qos_flow_add_or_modify_response_list: Option<QosFlowAddOrModifyResponseList>,
            additional_dlqos_flow_per_tnlinformation: Option<QosFlowPerTNLInformationList>,
            qos_flow_failed_to_add_or_modify_list: Option<QosFlowListWithCause>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_l_ngu_up_tnlinformation,
                u_l_ngu_up_tnlinformation,
                qos_flow_add_or_modify_response_list,
                additional_dlqos_flow_per_tnlinformation,
                qos_flow_failed_to_add_or_modify_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyUnsuccessfulTransfer {
        pub cause: Cause,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceModifyUnsuccessfulTransfer {
        pub fn new(
            cause: Cause,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cause,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceNotifyItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pDUSessionResourceNotifyTransfer")]
        pub p_dusession_resource_notify_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceNotifyItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_notify_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_notify_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceNotifyList(pub SequenceOf<PDUSessionResourceNotifyItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceNotifyReleasedTransfer {
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceNotifyReleasedTransfer {
        pub fn new(cause: Cause, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceNotifyTransfer {
        #[rasn(identifier = "qosFlowNotifyList")]
        pub qos_flow_notify_list: Option<QosFlowNotifyList>,
        #[rasn(identifier = "qosFlowReleasedList")]
        pub qos_flow_released_list: Option<QosFlowListWithCause>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceNotifyTransfer {
        pub fn new(
            qos_flow_notify_list: Option<QosFlowNotifyList>,
            qos_flow_released_list: Option<QosFlowListWithCause>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_notify_list,
                qos_flow_released_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceReleaseCommandTransfer {
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceReleaseCommandTransfer {
        pub fn new(cause: Cause, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceReleaseResponseTransfer {
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceReleaseResponseTransfer {
        pub fn new(i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self { i_e_extensions }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceReleasedItemNot {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pDUSessionResourceNotifyReleasedTransfer")]
        pub p_dusession_resource_notify_released_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceReleasedItemNot {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_notify_released_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_notify_released_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceReleasedItemPSAck {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pathSwitchRequestUnsuccessfulTransfer")]
        pub path_switch_request_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceReleasedItemPSAck {
        pub fn new(
            p_dusession_id: PDUSessionID,
            path_switch_request_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                path_switch_request_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceReleasedItemPSFail {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pathSwitchRequestUnsuccessfulTransfer")]
        pub path_switch_request_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceReleasedItemPSFail {
        pub fn new(
            p_dusession_id: PDUSessionID,
            path_switch_request_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                path_switch_request_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceReleasedItemRelRes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pDUSessionResourceReleaseResponseTransfer")]
        pub p_dusession_resource_release_response_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceReleasedItemRelRes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_release_response_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_release_response_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceReleasedListNot(pub SequenceOf<PDUSessionResourceReleasedItemNot>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceReleasedListPSAck(
        pub SequenceOf<PDUSessionResourceReleasedItemPSAck>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceReleasedListPSFail(
        pub SequenceOf<PDUSessionResourceReleasedItemPSFail>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceReleasedListRelRes(
        pub SequenceOf<PDUSessionResourceReleasedItemRelRes>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceResumeItemRESReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "uEContextResumeRequestTransfer")]
        pub u_econtext_resume_request_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceResumeItemRESReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            u_econtext_resume_request_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                u_econtext_resume_request_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceResumeItemRESRes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "uEContextResumeResponseTransfer")]
        pub u_econtext_resume_response_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceResumeItemRESRes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            u_econtext_resume_response_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                u_econtext_resume_response_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceResumeListRESReq(
        pub SequenceOf<PDUSessionResourceResumeItemRESReq>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceResumeListRESRes(
        pub SequenceOf<PDUSessionResourceResumeItemRESRes>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSecondaryRATUsageItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "secondaryRATDataUsageReportTransfer")]
        pub secondary_ratdata_usage_report_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSecondaryRATUsageItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            secondary_ratdata_usage_report_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                secondary_ratdata_usage_report_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceSecondaryRATUsageList(
        pub SequenceOf<PDUSessionResourceSecondaryRATUsageItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupItemCxtReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "nAS-PDU")]
        pub n_as_pdu: Option<NASPDU>,
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(value("0.."), identifier = "pDUSessionResourceSetupRequestTransfer")]
        pub p_dusession_resource_setup_request_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSetupItemCxtReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            n_as_pdu: Option<NASPDU>,
            s_nssai: SNSSAI,
            p_dusession_resource_setup_request_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                n_as_pdu,
                s_nssai,
                p_dusession_resource_setup_request_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupItemCxtRes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pDUSessionResourceSetupResponseTransfer")]
        pub p_dusession_resource_setup_response_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSetupItemCxtRes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_setup_response_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_setup_response_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupItemHOReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(value("0.."), identifier = "handoverRequestTransfer")]
        pub handover_request_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSetupItemHOReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            s_nssai: SNSSAI,
            handover_request_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                s_nssai,
                handover_request_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupItemSUReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(identifier = "pDUSessionNAS-PDU")]
        pub p_dusession_nas_pdu: Option<NASPDU>,
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(value("0.."), identifier = "pDUSessionResourceSetupRequestTransfer")]
        pub p_dusession_resource_setup_request_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSetupItemSUReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_nas_pdu: Option<NASPDU>,
            s_nssai: SNSSAI,
            p_dusession_resource_setup_request_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_nas_pdu,
                s_nssai,
                p_dusession_resource_setup_request_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupItemSURes {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pDUSessionResourceSetupResponseTransfer")]
        pub p_dusession_resource_setup_response_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSetupItemSURes {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_setup_response_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_setup_response_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceSetupListCxtReq(pub SequenceOf<PDUSessionResourceSetupItemCxtReq>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceSetupListCxtRes(pub SequenceOf<PDUSessionResourceSetupItemCxtRes>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceSetupListHOReq(pub SequenceOf<PDUSessionResourceSetupItemHOReq>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceSetupListSUReq(pub SequenceOf<PDUSessionResourceSetupItemSUReq>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceSetupListSURes(pub SequenceOf<PDUSessionResourceSetupItemSURes>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupRequestTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceSetupRequestTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupResponseTransfer {
        #[rasn(identifier = "dLQosFlowPerTNLInformation")]
        pub d_lqos_flow_per_tnlinformation: QosFlowPerTNLInformation,
        #[rasn(identifier = "additionalDLQosFlowPerTNLInformation")]
        pub additional_dlqos_flow_per_tnlinformation: Option<QosFlowPerTNLInformationList>,
        #[rasn(identifier = "securityResult")]
        pub security_result: Option<SecurityResult>,
        #[rasn(identifier = "qosFlowFailedToSetupList")]
        pub qos_flow_failed_to_setup_list: Option<QosFlowListWithCause>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSetupResponseTransfer {
        pub fn new(
            d_lqos_flow_per_tnlinformation: QosFlowPerTNLInformation,
            additional_dlqos_flow_per_tnlinformation: Option<QosFlowPerTNLInformationList>,
            security_result: Option<SecurityResult>,
            qos_flow_failed_to_setup_list: Option<QosFlowListWithCause>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_lqos_flow_per_tnlinformation,
                additional_dlqos_flow_per_tnlinformation,
                security_result,
                qos_flow_failed_to_setup_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupUnsuccessfulTransfer {
        pub cause: Cause,
        #[rasn(identifier = "criticalityDiagnostics")]
        pub criticality_diagnostics: Option<CriticalityDiagnostics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSetupUnsuccessfulTransfer {
        pub fn new(
            cause: Cause,
            criticality_diagnostics: Option<CriticalityDiagnostics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cause,
                criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSuspendItemSUSReq {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "uEContextSuspendRequestTransfer")]
        pub u_econtext_suspend_request_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSuspendItemSUSReq {
        pub fn new(
            p_dusession_id: PDUSessionID,
            u_econtext_suspend_request_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                u_econtext_suspend_request_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceSuspendListSUSReq(
        pub SequenceOf<PDUSessionResourceSuspendItemSUSReq>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSwitchedItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pathSwitchRequestAcknowledgeTransfer")]
        pub path_switch_request_acknowledge_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceSwitchedItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            path_switch_request_acknowledge_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                path_switch_request_acknowledge_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceSwitchedList(pub SequenceOf<PDUSessionResourceSwitchedItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceToBeSwitchedDLItem {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pathSwitchRequestTransfer")]
        pub path_switch_request_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceToBeSwitchedDLItem {
        pub fn new(
            p_dusession_id: PDUSessionID,
            path_switch_request_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                path_switch_request_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceToBeSwitchedDLList(
        pub SequenceOf<PDUSessionResourceToBeSwitchedDLItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceToReleaseItemHOCmd {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "handoverPreparationUnsuccessfulTransfer")]
        pub handover_preparation_unsuccessful_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceToReleaseItemHOCmd {
        pub fn new(
            p_dusession_id: PDUSessionID,
            handover_preparation_unsuccessful_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                handover_preparation_unsuccessful_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceToReleaseItemRelCmd {
        #[rasn(identifier = "pDUSessionID")]
        pub p_dusession_id: PDUSessionID,
        #[rasn(value("0.."), identifier = "pDUSessionResourceReleaseCommandTransfer")]
        pub p_dusession_resource_release_command_transfer: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionResourceToReleaseItemRelCmd {
        pub fn new(
            p_dusession_id: PDUSessionID,
            p_dusession_resource_release_command_transfer: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_id,
                p_dusession_resource_release_command_transfer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceToReleaseListHOCmd(
        pub SequenceOf<PDUSessionResourceToReleaseItemHOCmd>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct PDUSessionResourceToReleaseListRelCmd(
        pub SequenceOf<PDUSessionResourceToReleaseItemRelCmd>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PDUSessionType {
        ipv4 = 0,
        ipv6 = 1,
        ipv4v6 = 2,
        ethernet = 3,
        unstructured = 4,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PDUSessionUsageReportRATType {
        nr = 0,
        eutra = 1,
        #[rasn(extension_addition, identifier = "nr-unlicensed")]
        nr_unlicensed = 2,
        #[rasn(extension_addition, identifier = "e-utra-unlicensed")]
        e_utra_unlicensed = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionUsageReport {
        #[rasn(identifier = "rATType")]
        pub r_attype: PDUSessionUsageReportRATType,
        #[rasn(identifier = "pDUSessionTimedReportList")]
        pub p_dusession_timed_report_list: VolumeTimedReportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUSessionUsageReport {
        pub fn new(
            r_attype: PDUSessionUsageReportRATType,
            p_dusession_timed_report_list: VolumeTimedReportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                r_attype,
                p_dusession_timed_report_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PDUSetbasedHandlingIndicator {
        supported = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PDUsetQoSInformationPduSetIntegratedHandlingInformation {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(identifier = "false")]
        R_false = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUsetQoSInformation {
        #[rasn(identifier = "pduSetDelayBudget")]
        pub pdu_set_delay_budget: Option<ExtendedPacketDelayBudget>,
        #[rasn(identifier = "pduSetErrorRate")]
        pub pdu_set_error_rate: Option<PacketErrorRate>,
        #[rasn(identifier = "pduSetIntegratedHandlingInformation")]
        pub pdu_set_integrated_handling_information:
            Option<PDUsetQoSInformationPduSetIntegratedHandlingInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUsetQoSInformation {
        pub fn new(
            pdu_set_delay_budget: Option<ExtendedPacketDelayBudget>,
            pdu_set_error_rate: Option<PacketErrorRate>,
            pdu_set_integrated_handling_information: Option<
                PDUsetQoSInformationPduSetIntegratedHandlingInformation,
            >,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                pdu_set_delay_budget,
                pdu_set_error_rate,
                pdu_set_integrated_handling_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUsetQoSParameters {
        #[rasn(identifier = "ulPDUSetQoSInformation")]
        pub ul_pduset_qo_sinformation: Option<PDUsetQoSInformation>,
        #[rasn(identifier = "dlPDUSetQoSInformation")]
        pub dl_pduset_qo_sinformation: Option<PDUsetQoSInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PDUsetQoSParameters {
        pub fn new(
            ul_pduset_qo_sinformation: Option<PDUsetQoSInformation>,
            dl_pduset_qo_sinformation: Option<PDUsetQoSInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                ul_pduset_qo_sinformation,
                dl_pduset_qo_sinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PEIPSassistanceInformation {
        #[rasn(identifier = "cNsubgroupID")]
        pub c_nsubgroup_id: CNsubgroupID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PEIPSassistanceInformation {
        pub fn new(
            c_nsubgroup_id: CNsubgroupID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                c_nsubgroup_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PLMNAreaBasedQMC {
        #[rasn(identifier = "plmnListforQMC")]
        pub plmn_listfor_qmc: PLMNListforQMC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PLMNAreaBasedQMC {
        pub fn new(
            plmn_listfor_qmc: PLMNListforQMC,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                plmn_listfor_qmc,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct PLMNIdentity(pub FixedOctetString<3usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct PLMNListforQMC(pub SequenceOf<PLMNIdentity>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PLMNSupportItem {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "sliceSupportList")]
        pub slice_support_list: SliceSupportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PLMNSupportItem {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            slice_support_list: SliceSupportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                slice_support_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=12"))]
    pub struct PLMNSupportList(pub SequenceOf<PLMNSupportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "PNI-NPN-AreaScopeofMDT")]
    #[non_exhaustive]
    pub struct PNINPNAreaScopeofMDT {
        #[rasn(identifier = "cAGListforMDT")]
        pub c_aglistfor_mdt: CAGListforMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PNINPNAreaScopeofMDT {
        pub fn new(
            c_aglistfor_mdt: CAGListforMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                c_aglistfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "PNI-NPN-MobilityInformation")]
    #[non_exhaustive]
    pub struct PNINPNMobilityInformation {
        #[rasn(identifier = "allowed-PNI-NPI-List")]
        pub allowed_pni_npi_list: AllowedPNINPNList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PNINPNMobilityInformation {
        pub fn new(
            allowed_pni_npi_list: AllowedPNINPNList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                allowed_pni_npi_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "PNI-NPNBasedMDT")]
    #[non_exhaustive]
    pub struct PNINPNBasedMDT {
        #[rasn(identifier = "cAGListforMDT")]
        pub c_aglistfor_mdt: CAGListforMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PNINPNBasedMDT {
        pub fn new(
            c_aglistfor_mdt: CAGListforMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                c_aglistfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum PWSFailedCellIDList {
        #[rasn(identifier = "eUTRA-CGI-PWSFailedList")]
        eUTRA_CGI_PWSFailedList(EUTRACGIList),
        #[rasn(identifier = "nR-CGI-PWSFailedList")]
        nR_CGI_PWSFailedList(NRCGIList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<EUTRACGIList> for PWSFailedCellIDList {
        fn from(value: EUTRACGIList) -> Self {
            Self::eUTRA_CGI_PWSFailedList(value)
        }
    }
    impl From<NRCGIList> for PWSFailedCellIDList {
        fn from(value: NRCGIList) -> Self {
            Self::nR_CGI_PWSFailedList(value)
        }
    }
    impl From<ProtocolIEField> for PWSFailedCellIDList {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[doc = " P"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=1023", extensible))]
    pub struct PacketDelayBudget(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PacketErrorRate {
        #[rasn(value("0..=9", extensible), identifier = "pERScalar")]
        pub p_erscalar: Integer,
        #[rasn(value("0..=9", extensible), identifier = "pERExponent")]
        pub p_erexponent: Integer,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PacketErrorRate {
        pub fn new(
            p_erscalar: Integer,
            p_erexponent: Integer,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_erscalar,
                p_erexponent,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=1000", extensible))]
    pub struct PacketLossRate(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PagingAssisDataforCEcapabUE {
        #[rasn(identifier = "eUTRA-CGI")]
        pub e_utra_cgi: EUTRACGI,
        #[rasn(identifier = "coverageEnhancementLevel")]
        pub coverage_enhancement_level: CoverageEnhancementLevel,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PagingAssisDataforCEcapabUE {
        pub fn new(
            e_utra_cgi: EUTRACGI,
            coverage_enhancement_level: CoverageEnhancementLevel,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_cgi,
                coverage_enhancement_level,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=16", extensible))]
    pub struct PagingAttemptCount(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PagingAttemptInformation {
        #[rasn(identifier = "pagingAttemptCount")]
        pub paging_attempt_count: PagingAttemptCount,
        #[rasn(identifier = "intendedNumberOfPagingAttempts")]
        pub intended_number_of_paging_attempts: IntendedNumberOfPagingAttempts,
        #[rasn(identifier = "nextPagingAreaScope")]
        pub next_paging_area_scope: Option<NextPagingAreaScope>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PagingAttemptInformation {
        pub fn new(
            paging_attempt_count: PagingAttemptCount,
            intended_number_of_paging_attempts: IntendedNumberOfPagingAttempts,
            next_paging_area_scope: Option<NextPagingAreaScope>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                paging_attempt_count,
                intended_number_of_paging_attempts,
                next_paging_area_scope,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PagingCause {
        voice = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PagingCauseIndicationForVoiceService {
        supported = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PagingDRX {
        v32 = 0,
        v64 = 1,
        v128 = 2,
        v256 = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PagingOrigin {
        #[rasn(identifier = "non-3gpp")]
        non_3gpp = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PagingPolicyDifferentiation {
        #[rasn(identifier = "pDUSessionForPagingList")]
        pub p_dusession_for_paging_list: PDUSessionForPagingList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PagingPolicyDifferentiation {
        pub fn new(
            p_dusession_for_paging_list: PDUSessionForPagingList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_for_paging_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PagingPolicyDifferentiationItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: Option<QosFlowIdentifier>,
        #[rasn(identifier = "pagingPolicyIndicator")]
        pub paging_policy_indicator: Option<PagingPolicyIndicator>,
        #[rasn(identifier = "allocationAndRetentionPriority")]
        pub allocation_and_retention_priority: Option<AllocationAndRetentionPriority>,
        #[rasn(identifier = "fiveQI")]
        pub five_qi: Option<FiveQI>,
        #[rasn(value("0..=96000", extensible), identifier = "dl-DataSize")]
        pub dl_data_size: Option<Integer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PagingPolicyDifferentiationItem {
        pub fn new(
            qos_flow_identifier: Option<QosFlowIdentifier>,
            paging_policy_indicator: Option<PagingPolicyIndicator>,
            allocation_and_retention_priority: Option<AllocationAndRetentionPriority>,
            five_qi: Option<FiveQI>,
            dl_data_size: Option<Integer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                paging_policy_indicator,
                allocation_and_retention_priority,
                five_qi,
                dl_data_size,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct PagingPolicyDifferentiationList(pub SequenceOf<PagingPolicyDifferentiationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=7", extensible))]
    pub struct PagingPolicyIndicator(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PagingPriority {
        priolevel1 = 0,
        priolevel2 = 1,
        priolevel3 = 2,
        priolevel4 = 3,
        priolevel5 = 4,
        priolevel6 = 5,
        priolevel7 = 6,
        priolevel8 = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PagingProbabilityInformation {
        p00 = 0,
        p05 = 1,
        p10 = 2,
        p15 = 3,
        p20 = 4,
        p25 = 5,
        p30 = 6,
        p35 = 7,
        p40 = 8,
        p45 = 9,
        p50 = 10,
        p55 = 11,
        p60 = 12,
        p65 = 13,
        p70 = 14,
        p75 = 15,
        p80 = 16,
        p85 = 17,
        p90 = 18,
        p95 = 19,
        p100 = 20,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ParentTImeSource {
        synce = 0,
        ptp = 1,
        gnss = 2,
        atomicclock = 3,
        terrestrialradio = 4,
        serialtimecode = 5,
        ntp = 6,
        handset = 7,
        other = 8,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "Partially-Allowed-NSSAI")]
    pub struct PartiallyAllowedNSSAI(pub SequenceOf<PartiallyAllowedNSSAIItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "PartiallyAllowedNSSAI-Item")]
    #[non_exhaustive]
    pub struct PartiallyAllowedNSSAIItem {
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PartiallyAllowedNSSAIItem {
        pub fn new(s_nssai: SNSSAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                s_nssai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PathSwitchRequestAcknowledgeTransfer {
        #[rasn(identifier = "uL-NGU-UP-TNLInformation")]
        pub u_l_ngu_up_tnlinformation: Option<UPTransportLayerInformation>,
        #[rasn(identifier = "securityIndication")]
        pub security_indication: Option<SecurityIndication>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PathSwitchRequestAcknowledgeTransfer {
        pub fn new(
            u_l_ngu_up_tnlinformation: Option<UPTransportLayerInformation>,
            security_indication: Option<SecurityIndication>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_l_ngu_up_tnlinformation,
                security_indication,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PathSwitchRequestSetupFailedTransfer {
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PathSwitchRequestSetupFailedTransfer {
        pub fn new(cause: Cause, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PathSwitchRequestTransfer {
        #[rasn(identifier = "dL-NGU-UP-TNLInformation")]
        pub d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "dL-NGU-TNLInformationReused")]
        pub d_l_ngu_tnlinformation_reused: Option<DLNGUTNLInformationReused>,
        #[rasn(identifier = "userPlaneSecurityInformation")]
        pub user_plane_security_information: Option<UserPlaneSecurityInformation>,
        #[rasn(identifier = "qosFlowAcceptedList")]
        pub qos_flow_accepted_list: QosFlowAcceptedList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PathSwitchRequestTransfer {
        pub fn new(
            d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
            d_l_ngu_tnlinformation_reused: Option<DLNGUTNLInformationReused>,
            user_plane_security_information: Option<UserPlaneSecurityInformation>,
            qos_flow_accepted_list: QosFlowAcceptedList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_l_ngu_up_tnlinformation,
                d_l_ngu_tnlinformation_reused,
                user_plane_security_information,
                qos_flow_accepted_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PathSwitchRequestUnsuccessfulTransfer {
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PathSwitchRequestUnsuccessfulTransfer {
        pub fn new(cause: Cause, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PedestrianUE {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct PeriodicRegistrationUpdateTimer(pub FixedBitString<8usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PeriodicReportingIEs {
        #[rasn(identifier = "reportingPeriodicity")]
        pub reporting_periodicity: ReportingPeriodicity,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PeriodicReportingIEs {
        pub fn new(
            reporting_periodicity: ReportingPeriodicity,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                reporting_periodicity,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=640000", extensible))]
    pub struct Periodicity(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PeriodicityBound {
        #[rasn(identifier = "periodicityLowerBound")]
        pub periodicity_lower_bound: Periodicity,
        #[rasn(identifier = "periodicityUpperBound")]
        pub periodicity_upper_bound: Periodicity,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PeriodicityBound {
        pub fn new(
            periodicity_lower_bound: Periodicity,
            periodicity_upper_bound: Periodicity,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                periodicity_lower_bound,
                periodicity_upper_bound,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PeriodicityList {
        #[rasn(identifier = "allowedPeriodicityList")]
        pub allowed_periodicity_list: AllowedPeriodicityList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl PeriodicityList {
        pub fn new(
            allowed_periodicity_list: AllowedPeriodicityList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                allowed_periodicity_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum PeriodicityRange {
        periodicityBound(PeriodicityBound),
        periodicityList(AllowedPeriodicityList),
        #[rasn(identifier = "choice-extensions")]
        choice_extensions(ProtocolIEField),
    }
    impl From<PeriodicityBound> for PeriodicityRange {
        fn from(value: PeriodicityBound) -> Self {
            Self::periodicityBound(value)
        }
    }
    impl From<AllowedPeriodicityList> for PeriodicityRange {
        fn from(value: AllowedPeriodicityList) -> Self {
            Self::periodicityList(value)
        }
    }
    impl From<ProtocolIEField> for PeriodicityRange {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct PortNumber(pub FixedOctetString<2usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Pre-emptionCapability")]
    #[non_exhaustive]
    pub enum PreEmptionCapability {
        #[rasn(identifier = "shall-not-trigger-pre-emption")]
        shall_not_trigger_pre_emption = 0,
        #[rasn(identifier = "may-trigger-pre-emption")]
        may_trigger_pre_emption = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Pre-emptionVulnerability")]
    #[non_exhaustive]
    pub enum PreEmptionVulnerability {
        #[rasn(identifier = "not-pre-emptable")]
        not_pre_emptable = 0,
        #[rasn(identifier = "pre-emptable")]
        pre_emptable = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=15"))]
    pub struct PriorityLevelARP(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=127", extensible))]
    pub struct PriorityLevelQos(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PrivacyIndicator {
        #[rasn(identifier = "immediate-MDT")]
        immediate_MDT = 0,
        #[rasn(identifier = "logged-MDT")]
        logged_MDT = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum ProcedureStageChoice {
        #[rasn(identifier = "first-dl-count")]
        first_dl_count(FirstDLCount),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<FirstDLCount> for ProcedureStageChoice {
        fn from(value: FirstDLCount) -> Self {
            Self::first_dl_count(value)
        }
    }
    impl From<ProtocolIEField> for ProcedureStageChoice {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[doc = " Q"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QMCConfigInfo {
        #[rasn(identifier = "uEAppLayerMeasInfoList")]
        pub u_eapp_layer_meas_info_list: UEAppLayerMeasInfoList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QMCConfigInfo {
        pub fn new(
            u_eapp_layer_meas_info_list: UEAppLayerMeasInfoList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_eapp_layer_meas_info_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QMCDeactivation {
        #[rasn(identifier = "qoEReferenceList")]
        pub qo_ereference_list: QoEReferenceList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QMCDeactivation {
        pub fn new(
            qo_ereference_list: QoEReferenceList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qo_ereference_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum QoERVQoEReportingPathsQoEReportingPath {
        srb4 = 0,
        srb5 = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum QoERVQoEReportingPathsRVQoEReportingPath {
        srb4 = 0,
        srb5 = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QoERVQoEReportingPaths {
        #[rasn(identifier = "qoEReportingPath")]
        pub qo_ereporting_path: Option<QoERVQoEReportingPathsQoEReportingPath>,
        #[rasn(identifier = "rVQoEReportingPath")]
        pub r_vqo_ereporting_path: Option<QoERVQoEReportingPathsRVQoEReportingPath>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QoERVQoEReportingPaths {
        pub fn new(
            qo_ereporting_path: Option<QoERVQoEReportingPathsQoEReportingPath>,
            r_vqo_ereporting_path: Option<QoERVQoEReportingPathsRVQoEReportingPath>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qo_ereporting_path,
                r_vqo_ereporting_path,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct QoEReference(pub FixedOctetString<6usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct QoEReferenceList(pub SequenceOf<QoEReference>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QoSFlowList(pub SequenceOf<QosFlowIdentifier>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QoSFlowTSCItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "tSCTrafficCharacteristicsFeedback")]
        pub t_sctraffic_characteristics_feedback: Option<TSCTrafficCharacteristicsFeedback>,
        #[rasn(identifier = "aNPacketDelayBudgetUL")]
        pub a_npacket_delay_budget_ul: Option<ExtendedPacketDelayBudget>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QoSFlowTSCItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            t_sctraffic_characteristics_feedback: Option<TSCTrafficCharacteristicsFeedback>,
            a_npacket_delay_budget_ul: Option<ExtendedPacketDelayBudget>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                t_sctraffic_characteristics_feedback,
                a_npacket_delay_budget_ul,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QoSFlowTSCList(pub SequenceOf<QoSFlowTSCItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum QoSFlowsUsageReportItemRATType {
        nr = 0,
        eutra = 1,
        #[rasn(extension_addition, identifier = "nr-unlicensed")]
        nr_unlicensed = 2,
        #[rasn(extension_addition, identifier = "e-utra-unlicensed")]
        e_utra_unlicensed = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "QoSFlowsUsageReport-Item")]
    #[non_exhaustive]
    pub struct QoSFlowsUsageReportItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "rATType")]
        pub r_attype: QoSFlowsUsageReportItemRATType,
        #[rasn(identifier = "qoSFlowsTimedReportList")]
        pub qo_sflows_timed_report_list: VolumeTimedReportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QoSFlowsUsageReportItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            r_attype: QoSFlowsUsageReportItemRATType,
            qo_sflows_timed_report_list: VolumeTimedReportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                r_attype,
                qo_sflows_timed_report_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QoSFlowsUsageReportList(pub SequenceOf<QoSFlowsUsageReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum QosCharacteristics {
        nonDynamic5QI(NonDynamic5QIDescriptor),
        dynamic5QI(Dynamic5QIDescriptor),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<NonDynamic5QIDescriptor> for QosCharacteristics {
        fn from(value: NonDynamic5QIDescriptor) -> Self {
            Self::nonDynamic5QI(value)
        }
    }
    impl From<Dynamic5QIDescriptor> for QosCharacteristics {
        fn from(value: Dynamic5QIDescriptor) -> Self {
            Self::dynamic5QI(value)
        }
    }
    impl From<ProtocolIEField> for QosCharacteristics {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowAcceptedItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowAcceptedItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowAcceptedList(pub SequenceOf<QosFlowAcceptedItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowAddOrModifyRequestItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "qosFlowLevelQosParameters")]
        pub qos_flow_level_qos_parameters: Option<QosFlowLevelQosParameters>,
        #[rasn(identifier = "e-RAB-ID")]
        pub e_rab_id: Option<ERABID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowAddOrModifyRequestItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            qos_flow_level_qos_parameters: Option<QosFlowLevelQosParameters>,
            e_rab_id: Option<ERABID>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                qos_flow_level_qos_parameters,
                e_rab_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowAddOrModifyRequestList(pub SequenceOf<QosFlowAddOrModifyRequestItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowAddOrModifyResponseItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowAddOrModifyResponseItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowAddOrModifyResponseList(pub SequenceOf<QosFlowAddOrModifyResponseItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowAdditionalInfoItemRelCom {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "downlinkTLContainer")]
        pub downlink_tlcontainer: Option<TLContainer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowAdditionalInfoItemRelCom {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            downlink_tlcontainer: Option<TLContainer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                downlink_tlcontainer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowAdditionalInfoItemRelRes {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "uplinkTLContainer")]
        pub uplink_tlcontainer: Option<TLContainer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowAdditionalInfoItemRelRes {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            uplink_tlcontainer: Option<TLContainer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                uplink_tlcontainer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowAdditionalInfoListRelCom(pub SequenceOf<QosFlowAdditionalInfoItemRelCom>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowAdditionalInfoListRelRes(pub SequenceOf<QosFlowAdditionalInfoItemRelRes>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowFeedbackItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "updateFeedback")]
        pub update_feedback: Option<UpdateFeedback>,
        #[rasn(identifier = "cNpacketDelayBudgetDL")]
        pub c_npacket_delay_budget_dl: Option<ExtendedPacketDelayBudget>,
        #[rasn(identifier = "cNpacketDelayBudgetUL")]
        pub c_npacket_delay_budget_ul: Option<ExtendedPacketDelayBudget>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowFeedbackItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            update_feedback: Option<UpdateFeedback>,
            c_npacket_delay_budget_dl: Option<ExtendedPacketDelayBudget>,
            c_npacket_delay_budget_ul: Option<ExtendedPacketDelayBudget>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                update_feedback,
                c_npacket_delay_budget_dl,
                c_npacket_delay_budget_ul,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowFeedbackList(pub SequenceOf<QosFlowFeedbackItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=63", extensible))]
    pub struct QosFlowIdentifier(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowInformationItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "dLForwarding")]
        pub d_lforwarding: Option<DLForwarding>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowInformationItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            d_lforwarding: Option<DLForwarding>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                d_lforwarding,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowInformationList(pub SequenceOf<QosFlowInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowItemWithDataForwarding {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "dataForwardingAccepted")]
        pub data_forwarding_accepted: Option<DataForwardingAccepted>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowItemWithDataForwarding {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            data_forwarding_accepted: Option<DataForwardingAccepted>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                data_forwarding_accepted,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowLevelQosParameters {
        #[rasn(identifier = "qosCharacteristics")]
        pub qos_characteristics: QosCharacteristics,
        #[rasn(identifier = "allocationAndRetentionPriority")]
        pub allocation_and_retention_priority: AllocationAndRetentionPriority,
        #[rasn(identifier = "gBR-QosInformation")]
        pub g_br_qos_information: Option<GBRQosInformation>,
        #[rasn(identifier = "reflectiveQosAttribute")]
        pub reflective_qos_attribute: Option<ReflectiveQosAttribute>,
        #[rasn(identifier = "additionalQosFlowInformation")]
        pub additional_qos_flow_information: Option<AdditionalQosFlowInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowLevelQosParameters {
        pub fn new(
            qos_characteristics: QosCharacteristics,
            allocation_and_retention_priority: AllocationAndRetentionPriority,
            g_br_qos_information: Option<GBRQosInformation>,
            reflective_qos_attribute: Option<ReflectiveQosAttribute>,
            additional_qos_flow_information: Option<AdditionalQosFlowInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_characteristics,
                allocation_and_retention_priority,
                g_br_qos_information,
                reflective_qos_attribute,
                additional_qos_flow_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowListWithCause(pub SequenceOf<QosFlowWithCauseItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowListWithDataForwarding(pub SequenceOf<QosFlowItemWithDataForwarding>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowModifyConfirmItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowModifyConfirmItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowModifyConfirmList(pub SequenceOf<QosFlowModifyConfirmItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowNotifyItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "notificationCause")]
        pub notification_cause: NotificationCause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowNotifyItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            notification_cause: NotificationCause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                notification_cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowNotifyList(pub SequenceOf<QosFlowNotifyItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowParametersItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "alternativeQoSParaSetList")]
        pub alternative_qo_spara_set_list: Option<AlternativeQoSParaSetList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowParametersItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            alternative_qo_spara_set_list: Option<AlternativeQoSParaSetList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                alternative_qo_spara_set_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowParametersList(pub SequenceOf<QosFlowParametersItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowPerTNLInformation {
        #[rasn(identifier = "uPTransportLayerInformation")]
        pub u_ptransport_layer_information: UPTransportLayerInformation,
        #[rasn(identifier = "associatedQosFlowList")]
        pub associated_qos_flow_list: AssociatedQosFlowList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowPerTNLInformation {
        pub fn new(
            u_ptransport_layer_information: UPTransportLayerInformation,
            associated_qos_flow_list: AssociatedQosFlowList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_ptransport_layer_information,
                associated_qos_flow_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowPerTNLInformationItem {
        #[rasn(identifier = "qosFlowPerTNLInformation")]
        pub qos_flow_per_tnlinformation: QosFlowPerTNLInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowPerTNLInformationItem {
        pub fn new(
            qos_flow_per_tnlinformation: QosFlowPerTNLInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_per_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=3"))]
    pub struct QosFlowPerTNLInformationList(pub SequenceOf<QosFlowPerTNLInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowSetupRequestItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "qosFlowLevelQosParameters")]
        pub qos_flow_level_qos_parameters: QosFlowLevelQosParameters,
        #[rasn(identifier = "e-RAB-ID")]
        pub e_rab_id: Option<ERABID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowSetupRequestItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            qos_flow_level_qos_parameters: QosFlowLevelQosParameters,
            e_rab_id: Option<ERABID>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                qos_flow_level_qos_parameters,
                e_rab_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowSetupRequestList(pub SequenceOf<QosFlowSetupRequestItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowToBeForwardedItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowToBeForwardedItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct QosFlowToBeForwardedList(pub SequenceOf<QosFlowToBeForwardedItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct QosFlowWithCauseItem {
        #[rasn(identifier = "qosFlowIdentifier")]
        pub qos_flow_identifier: QosFlowIdentifier,
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl QosFlowWithCauseItem {
        pub fn new(
            qos_flow_identifier: QosFlowIdentifier,
            cause: Cause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_identifier,
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=1800", extensible))]
    pub struct QosMonitoringReportingFrequency(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum QosMonitoringRequest {
        ul = 0,
        dl = 1,
        both = 2,
        #[rasn(extension_addition)]
        stop = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "RAN-AIOT-Device-NGAP-ID",
        value("0..=4294967295")
    )]
    pub struct RANAIOTDeviceNGAPID(pub u32);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "RAN-TSSRequestType")]
    #[non_exhaustive]
    pub enum RANTSSRequestType {
        start = 0,
        stop = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "RAN-TSSScope")]
    pub enum RANTSSScope {
        rANNodeLevel(GlobalGNBID),
        cellListLevel(RANTSSCellList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<GlobalGNBID> for RANTSSScope {
        fn from(value: GlobalGNBID) -> Self {
            Self::rANNodeLevel(value)
        }
    }
    impl From<RANTSSCellList> for RANTSSScope {
        fn from(value: RANTSSCellList) -> Self {
            Self::cellListLevel(value)
        }
    }
    impl From<ProtocolIEField> for RANTSSScope {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "RAN-UE-NGAP-ID", value("0..=4294967295"))]
    pub struct RANUENGAPID(pub u32);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=150", extensible))]
    pub struct RANNodeName(pub PrintableString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=150", extensible))]
    pub struct RANNodeNameUTF8String(pub Utf8String);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=150", extensible))]
    pub struct RANNodeNameVisibleString(pub VisibleString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=256"))]
    pub struct RANPagingPriority(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "RANStatusTransfer-TransparentContainer")]
    #[non_exhaustive]
    pub struct RANStatusTransferTransparentContainer {
        #[rasn(identifier = "dRBsSubjectToStatusTransferList")]
        pub d_rbs_subject_to_status_transfer_list: DRBsSubjectToStatusTransferList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RANStatusTransferTransparentContainer {
        pub fn new(
            d_rbs_subject_to_status_transfer_list: DRBsSubjectToStatusTransferList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                d_rbs_subject_to_status_transfer_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RANTSSCellItem {
        #[rasn(identifier = "nRCGI")]
        pub n_rcgi: NRCGI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RANTSSCellItem {
        pub fn new(n_rcgi: NRCGI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                n_rcgi,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16384"))]
    pub struct RANTSSCellList(pub SequenceOf<RANTSSCellItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RANTimingSynchronisationStatusInfoSynchronisationState {
        locked = 0,
        holdover = 1,
        freerun = 2,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RANTimingSynchronisationStatusInfoTraceabletoUTC {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(identifier = "false")]
        R_false = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RANTimingSynchronisationStatusInfoTraceabletoGNSS {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(identifier = "false")]
        R_false = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RANTimingSynchronisationStatusInfo {
        #[rasn(identifier = "synchronisationState")]
        pub synchronisation_state: Option<RANTimingSynchronisationStatusInfoSynchronisationState>,
        #[rasn(identifier = "traceabletoUTC")]
        pub traceableto_utc: Option<RANTimingSynchronisationStatusInfoTraceabletoUTC>,
        #[rasn(identifier = "traceabletoGNSS")]
        pub traceableto_gnss: Option<RANTimingSynchronisationStatusInfoTraceabletoGNSS>,
        #[rasn(size("16"), identifier = "clockFrequencyStability")]
        pub clock_frequency_stability: Option<BitString>,
        #[rasn(identifier = "clockAccuracy")]
        pub clock_accuracy: Option<ClockAccuracy>,
        #[rasn(identifier = "parentTImeSource")]
        pub parent_time_source: Option<ParentTImeSource>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RANTimingSynchronisationStatusInfo {
        pub fn new(
            synchronisation_state: Option<RANTimingSynchronisationStatusInfoSynchronisationState>,
            traceableto_utc: Option<RANTimingSynchronisationStatusInfoTraceabletoUTC>,
            traceableto_gnss: Option<RANTimingSynchronisationStatusInfoTraceabletoGNSS>,
            clock_frequency_stability: Option<BitString>,
            clock_accuracy: Option<ClockAccuracy>,
            parent_time_source: Option<ParentTImeSource>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                synchronisation_state,
                traceableto_utc,
                traceableto_gnss,
                clock_frequency_stability,
                clock_accuracy,
                parent_time_source,
                i_e_extensions,
            }
        }
    }
    #[doc = " R"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum RANfeedbacktype {
        proactive(RANfeedbacktypeProactive),
        reactive(RANfeedbacktypeReactive),
        #[rasn(identifier = "choice-extensions")]
        choice_extensions(ProtocolIEField),
    }
    impl From<RANfeedbacktypeProactive> for RANfeedbacktype {
        fn from(value: RANfeedbacktypeProactive) -> Self {
            Self::proactive(value)
        }
    }
    impl From<RANfeedbacktypeReactive> for RANfeedbacktype {
        fn from(value: RANfeedbacktypeReactive) -> Self {
            Self::reactive(value)
        }
    }
    impl From<ProtocolIEField> for RANfeedbacktype {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "RANfeedbacktype-proactive")]
    #[non_exhaustive]
    pub struct RANfeedbacktypeProactive {
        #[rasn(identifier = "burstArrivalTimeWindow")]
        pub burst_arrival_time_window: BurstArrivalTimeWindow,
        #[rasn(identifier = "periodicityRange")]
        pub periodicity_range: Option<PeriodicityRange>,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl RANfeedbacktypeProactive {
        pub fn new(
            burst_arrival_time_window: BurstArrivalTimeWindow,
            periodicity_range: Option<PeriodicityRange>,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                burst_arrival_time_window,
                periodicity_range,
                i_e_extension,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RANfeedbacktypeReactiveCapabilityForBATAdaptation {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "RANfeedbacktype-reactive")]
    #[non_exhaustive]
    pub struct RANfeedbacktypeReactive {
        #[rasn(identifier = "capabilityForBATAdaptation")]
        pub capability_for_batadaptation: RANfeedbacktypeReactiveCapabilityForBATAdaptation,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl RANfeedbacktypeReactive {
        pub fn new(
            capability_for_batadaptation: RANfeedbacktypeReactiveCapabilityForBATAdaptation,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                capability_for_batadaptation,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "RAT-Information")]
    #[non_exhaustive]
    pub enum RATInformation {
        unlicensed = 0,
        #[rasn(identifier = "nb-IoT")]
        nb_IoT = 1,
        #[rasn(extension_addition, identifier = "nR-LEO")]
        nR_LEO = 2,
        #[rasn(extension_addition, identifier = "nR-MEO")]
        nR_MEO = 3,
        #[rasn(extension_addition, identifier = "nR-GEO")]
        nR_GEO = 4,
        #[rasn(extension_addition, identifier = "nR-OTHERSAT")]
        nR_OTHERSAT = 5,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("8", extensible))]
    pub struct RATRestrictionInformation(pub BitString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct RATRestrictions(pub SequenceOf<RATRestrictionsItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "RATRestrictions-Item")]
    #[non_exhaustive]
    pub struct RATRestrictionsItem {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "rATRestrictionInformation")]
        pub r_atrestriction_information: RATRestrictionInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RATRestrictionsItem {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            r_atrestriction_information: RATRestrictionInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                r_atrestriction_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct RGLevelWirelineAccessCharacteristics(pub OctetString);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RIMInformationRIMRSDetection {
        #[rasn(identifier = "rs-detected")]
        rs_detected = 0,
        #[rasn(identifier = "rs-disappeared")]
        rs_disappeared = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RIMInformation {
        #[rasn(identifier = "targetgNBSetID")]
        pub targetg_nbset_id: GNBSetID,
        #[rasn(identifier = "rIM-RSDetection")]
        pub r_im_rsdetection: RIMInformationRIMRSDetection,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RIMInformation {
        pub fn new(
            targetg_nbset_id: GNBSetID,
            r_im_rsdetection: RIMInformationRIMRSDetection,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                targetg_nbset_id,
                r_im_rsdetection,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RIMInformationTransfer {
        #[rasn(identifier = "targetRANNodeID-RIM")]
        pub target_rannode_id_rim: TargetRANNodeIDRIM,
        #[rasn(identifier = "sourceRANNodeID")]
        pub source_rannode_id: SourceRANNodeID,
        #[rasn(identifier = "rIMInformation")]
        pub r_iminformation: RIMInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RIMInformationTransfer {
        pub fn new(
            target_rannode_id_rim: TargetRANNodeIDRIM,
            source_rannode_id: SourceRANNodeID,
            r_iminformation: RIMInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                target_rannode_id_rim,
                source_rannode_id,
                r_iminformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "RNC-ID", value("0..=4095"))]
    pub struct RNCID(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct RRCContainer(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RRCEstablishmentCause {
        emergency = 0,
        highPriorityAccess = 1,
        #[rasn(identifier = "mt-Access")]
        mt_Access = 2,
        #[rasn(identifier = "mo-Signalling")]
        mo_Signalling = 3,
        #[rasn(identifier = "mo-Data")]
        mo_Data = 4,
        #[rasn(identifier = "mo-VoiceCall")]
        mo_VoiceCall = 5,
        #[rasn(identifier = "mo-VideoCall")]
        mo_VideoCall = 6,
        #[rasn(identifier = "mo-SMS")]
        mo_SMS = 7,
        #[rasn(identifier = "mps-PriorityAccess")]
        mps_PriorityAccess = 8,
        #[rasn(identifier = "mcs-PriorityAccess")]
        mcs_PriorityAccess = 9,
        #[rasn(extension_addition)]
        notAvailable = 10,
        #[rasn(extension_addition, identifier = "mo-ExceptionData")]
        mo_ExceptionData = 11,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RRCInactiveTransitionReportRequest {
        #[rasn(identifier = "subsequent-state-transition-report")]
        subsequent_state_transition_report = 0,
        #[rasn(identifier = "single-rrc-connected-state-report")]
        single_rrc_connected_state_report = 1,
        #[rasn(identifier = "cancel-report")]
        cancel_report = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RRCState {
        inactive = 0,
        connected = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RSN {
        v1 = 0,
        v2 = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RSPPFlowBitRates {
        #[rasn(identifier = "guaranteedFlowBitRate")]
        pub guaranteed_flow_bit_rate: BitRate,
        #[rasn(identifier = "maximumFlowBitRate")]
        pub maximum_flow_bit_rate: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RSPPFlowBitRates {
        pub fn new(
            guaranteed_flow_bit_rate: BitRate,
            maximum_flow_bit_rate: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                guaranteed_flow_bit_rate,
                maximum_flow_bit_rate,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RSPPQoSFlowItem {
        #[rasn(identifier = "pQI")]
        pub p_qi: FiveQI,
        #[rasn(identifier = "rSPPFlowBitRates")]
        pub r_sppflow_bit_rates: Option<RSPPFlowBitRates>,
        pub range: Option<Range>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RSPPQoSFlowItem {
        pub fn new(
            p_qi: FiveQI,
            r_sppflow_bit_rates: Option<RSPPFlowBitRates>,
            range: Option<Range>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_qi,
                r_sppflow_bit_rates,
                range,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=2048"))]
    pub struct RSPPQoSFlowList(pub SequenceOf<RSPPQoSFlowItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum Range {
        m50 = 0,
        m80 = 1,
        m180 = 2,
        m200 = 3,
        m350 = 4,
        m400 = 5,
        m500 = 6,
        m700 = 7,
        m1000 = 8,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RecommendedCellItem {
        #[rasn(identifier = "nGRAN-CGI")]
        pub n_gran_cgi: NGRANCGI,
        #[rasn(value("0..=4095"), identifier = "timeStayedInCell")]
        pub time_stayed_in_cell: Option<u16>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RecommendedCellItem {
        pub fn new(
            n_gran_cgi: NGRANCGI,
            time_stayed_in_cell: Option<u16>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gran_cgi,
                time_stayed_in_cell,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct RecommendedCellList(pub SequenceOf<RecommendedCellItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RecommendedCellsForPaging {
        #[rasn(identifier = "recommendedCellList")]
        pub recommended_cell_list: RecommendedCellList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RecommendedCellsForPaging {
        pub fn new(
            recommended_cell_list: RecommendedCellList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                recommended_cell_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RecommendedRANNodeItem {
        #[rasn(identifier = "aMFPagingTarget")]
        pub a_mfpaging_target: AMFPagingTarget,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RecommendedRANNodeItem {
        pub fn new(
            a_mfpaging_target: AMFPagingTarget,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mfpaging_target,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct RecommendedRANNodeList(pub SequenceOf<RecommendedRANNodeItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RecommendedRANNodesForPaging {
        #[rasn(identifier = "recommendedRANNodeList")]
        pub recommended_rannode_list: RecommendedRANNodeList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RecommendedRANNodesForPaging {
        pub fn new(
            recommended_rannode_list: RecommendedRANNodeList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                recommended_rannode_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RedCapIndication {
        redcap = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RedirectionVoiceFallback {
        possible = 0,
        #[rasn(identifier = "not-possible")]
        not_possible = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RedundantPDUSessionInformation {
        #[rasn(identifier = "rSN")]
        pub r_sn: RSN,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RedundantPDUSessionInformation {
        pub fn new(r_sn: RSN, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                r_sn,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum RedundantQosFlowIndicator {
        #[rasn(identifier = "true")]
        R_true = 0,
        #[rasn(identifier = "false")]
        R_false = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ReflectiveQosAttribute {
        #[rasn(identifier = "subject-to")]
        subject_to = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct RejectedNSSAIinPLMN(pub FixedOctetString<32usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct RejectedNSSAIinTA(pub FixedOctetString<32usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct RelativeAMFCapacity(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=131071"))]
    pub struct RepetitionPeriod(pub u32);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum ReportAmountMDT {
        r1 = 0,
        r2 = 1,
        r4 = 2,
        r8 = 3,
        r16 = 4,
        r32 = 5,
        r64 = 6,
        rinfinity = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ReportArea {
        cell = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct ReportCharacteristics(pub FixedBitString<32usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum ReportIntervalMDT {
        ms120 = 0,
        ms240 = 1,
        ms480 = 2,
        ms640 = 3,
        ms1024 = 4,
        ms2048 = 5,
        ms5120 = 6,
        ms10240 = 7,
        min1 = 8,
        min6 = 9,
        min12 = 10,
        min30 = 11,
        min60 = 12,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum ReportType {
        eventBasedReporting(EventBasedReportingIEs),
        periodicReporting(PeriodicReportingIEs),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<EventBasedReportingIEs> for ReportType {
        fn from(value: EventBasedReportingIEs) -> Self {
            Self::eventBasedReporting(value)
        }
    }
    impl From<PeriodicReportingIEs> for ReportType {
        fn from(value: PeriodicReportingIEs) -> Self {
            Self::periodicReporting(value)
        }
    }
    impl From<ProtocolIEField> for ReportType {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ReportingPeriodicity {
        stop = 0,
        single = 1,
        ms1000 = 2,
        ms2000 = 3,
        ms5000 = 4,
        ms10000 = 5,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum ReportingSystem {
        eUTRAN(EUTRANReportingSystemIEs),
        nGRAN(NGRANReportingSystemIEs),
        noReporting(()),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<EUTRANReportingSystemIEs> for ReportingSystem {
        fn from(value: EUTRANReportingSystemIEs) -> Self {
            Self::eUTRAN(value)
        }
    }
    impl From<NGRANReportingSystemIEs> for ReportingSystem {
        fn from(value: NGRANReportingSystemIEs) -> Self {
            Self::nGRAN(value)
        }
    }
    impl From<()> for ReportingSystem {
        fn from(value: ()) -> Self {
            Self::noReporting(value)
        }
    }
    impl From<ProtocolIEField> for ReportingSystem {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=4000000000", extensible))]
    pub struct ReportingThreshold(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct RequestedNSSAI(pub SequenceOf<RequestedNSSAIItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RequestedNSSAIItem {
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RequestedNSSAIItem {
        pub fn new(s_nssai: SNSSAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                s_nssai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RequestedTNLInfo {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl RequestedTNLInfo {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ResetAll {
        #[rasn(identifier = "reset-all")]
        reset_all = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum ResetType {
        #[rasn(identifier = "nG-Interface")]
        nG_Interface(ResetAll),
        #[rasn(identifier = "partOfNG-Interface")]
        partOfNG_Interface(UEAssociatedLogicalNGConnectionList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<ResetAll> for ResetType {
        fn from(value: ResetAll) -> Self {
            Self::nG_Interface(value)
        }
    }
    impl From<UEAssociatedLogicalNGConnectionList> for ResetType {
        fn from(value: UEAssociatedLogicalNGConnectionList) -> Self {
            Self::partOfNG_Interface(value)
        }
    }
    impl From<ProtocolIEField> for ResetType {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum ResourceStatusReportingSystem {
        #[rasn(identifier = "eUTRAN-ReportingStatus")]
        eUTRAN_ReportingStatus(EUTRANReportingStatusIEs),
        #[rasn(identifier = "nGRAN-ReportingStatus")]
        nGRAN_ReportingStatus(NGRANReportingStatusIEs),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<EUTRANReportingStatusIEs> for ResourceStatusReportingSystem {
        fn from(value: EUTRANReportingStatusIEs) -> Self {
            Self::eUTRAN_ReportingStatus(value)
        }
    }
    impl From<NGRANReportingStatusIEs> for ResourceStatusReportingSystem {
        fn from(value: NGRANReportingStatusIEs) -> Self {
            Self::nGRAN_ReportingStatus(value)
        }
    }
    impl From<ProtocolIEField> for ResourceStatusReportingSystem {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct RoutingID(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "S-NSSAI")]
    #[non_exhaustive]
    pub struct SNSSAI {
        #[rasn(identifier = "sST")]
        pub s_st: SST,
        #[rasn(identifier = "sD")]
        pub s_d: Option<SD>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SNSSAI {
        pub fn new(
            s_st: SST,
            s_d: Option<SD>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                s_st,
                s_d,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=40950"))]
    pub struct SCGActivationTime(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=2"), identifier = "SCTP-TLAs")]
    pub struct SCTPTLAs(pub SequenceOf<TransportLayerAddress>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct SD(pub FixedOctetString<3usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SLPositioningRangingAuthorized {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SLPositioningRangingQoSParameters {
        #[rasn(identifier = "rSPPQoSFlowList")]
        pub r_sppqo_sflow_list: RSPPQoSFlowList,
        #[rasn(identifier = "rSPPLinkAggregateBitRates")]
        pub r_spplink_aggregate_bit_rates: Option<BitRate>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SLPositioningRangingQoSParameters {
        pub fn new(
            r_sppqo_sflow_list: RSPPQoSFlowList,
            r_spplink_aggregate_bit_rates: Option<BitRate>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                r_sppqo_sflow_list,
                r_spplink_aggregate_bit_rates,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SLPositioningRangingServiceInfo {
        #[rasn(identifier = "sLPositioningRangingAuthorized")]
        pub s_lpositioning_ranging_authorized: SLPositioningRangingAuthorized,
        #[rasn(identifier = "sLPositioningRangingQoSParameters")]
        pub s_lpositioning_ranging_qo_sparameters: Option<SLPositioningRangingQoSParameters>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SLPositioningRangingServiceInfo {
        pub fn new(
            s_lpositioning_ranging_authorized: SLPositioningRangingAuthorized,
            s_lpositioning_ranging_qo_sparameters: Option<SLPositioningRangingQoSParameters>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                s_lpositioning_ranging_authorized,
                s_lpositioning_ranging_qo_sparameters,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SNPN-BasedMDT")]
    #[non_exhaustive]
    pub struct SNPNBasedMDT {
        #[rasn(identifier = "sNPNListforMDT")]
        pub s_npnlistfor_mdt: SNPNListforMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SNPNBasedMDT {
        pub fn new(
            s_npnlistfor_mdt: SNPNListforMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                s_npnlistfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SNPN-CellBasedMDT")]
    #[non_exhaustive]
    pub struct SNPNCellBasedMDT {
        #[rasn(identifier = "sNPNcellIdListforMDT")]
        pub s_npncell_id_listfor_mdt: SNPNCellIdListforMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SNPNCellBasedMDT {
        pub fn new(
            s_npncell_id_listfor_mdt: SNPNCellIdListforMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                s_npncell_id_listfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SNPN-MobilityInformation")]
    #[non_exhaustive]
    pub struct SNPNMobilityInformation {
        #[rasn(identifier = "serving-NID")]
        pub serving_nid: NID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SNPNMobilityInformation {
        pub fn new(serving_nid: NID, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                serving_nid,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SNPN-TAIBasedMDT")]
    #[non_exhaustive]
    pub struct SNPNTAIBasedMDT {
        #[rasn(identifier = "sNPNTAIListforMDT")]
        pub s_npntailistfor_mdt: SNPNTAIListforMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SNPNTAIBasedMDT {
        pub fn new(
            s_npntailistfor_mdt: SNPNTAIListforMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                s_npntailistfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct SNPNCellIdListforMDT(pub SequenceOf<SNPNCellIdListforMDTItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SNPNCellIdListforMDTItem {
        #[rasn(identifier = "nR-CGI")]
        pub n_r_cgi: NRCGI,
        #[rasn(identifier = "nID")]
        pub n_id: NID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SNPNCellIdListforMDTItem {
        pub fn new(
            n_r_cgi: NRCGI,
            n_id: NID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_r_cgi,
                n_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct SNPNListforMDT(pub SequenceOf<SNPNListforMDTItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SNPNListforMDTItem {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "nID")]
        pub n_id: NID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SNPNListforMDTItem {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            n_id: NID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                n_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct SNPNTAIListforMDT(pub SequenceOf<SNPNTAIListforMDTItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SNPNTAIListforMDTItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "nID")]
        pub n_id: NID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SNPNTAIListforMDTItem {
        pub fn new(
            t_ai: TAI,
            n_id: NID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_ai,
                n_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SONConfigurationTransfer {
        #[rasn(identifier = "targetRANNodeID-SON")]
        pub target_rannode_id_son: TargetRANNodeIDSON,
        #[rasn(identifier = "sourceRANNodeID")]
        pub source_rannode_id: SourceRANNodeID,
        #[rasn(identifier = "sONInformation")]
        pub s_oninformation: SONInformation,
        #[rasn(identifier = "xnTNLConfigurationInfo")]
        pub xn_tnlconfiguration_info: Option<XnTNLConfigurationInfo>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SONConfigurationTransfer {
        pub fn new(
            target_rannode_id_son: TargetRANNodeIDSON,
            source_rannode_id: SourceRANNodeID,
            s_oninformation: SONInformation,
            xn_tnlconfiguration_info: Option<XnTNLConfigurationInfo>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                target_rannode_id_son,
                source_rannode_id,
                s_oninformation,
                xn_tnlconfiguration_info,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum SONInformation {
        sONInformationRequest(SONInformationRequest),
        sONInformationReply(SONInformationReply),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<SONInformationRequest> for SONInformation {
        fn from(value: SONInformationRequest) -> Self {
            Self::sONInformationRequest(value)
        }
    }
    impl From<SONInformationReply> for SONInformation {
        fn from(value: SONInformationReply) -> Self {
            Self::sONInformationReply(value)
        }
    }
    impl From<ProtocolIEField> for SONInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SONInformationReply {
        #[rasn(identifier = "xnTNLConfigurationInfo")]
        pub xn_tnlconfiguration_info: Option<XnTNLConfigurationInfo>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SONInformationReply {
        pub fn new(
            xn_tnlconfiguration_info: Option<XnTNLConfigurationInfo>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                xn_tnlconfiguration_info,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum SONInformationReport {
        failureIndicationInformation(FailureIndication),
        hOReportInformation(HOReport),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<FailureIndication> for SONInformationReport {
        fn from(value: FailureIndication) -> Self {
            Self::failureIndicationInformation(value)
        }
    }
    impl From<HOReport> for SONInformationReport {
        fn from(value: HOReport) -> Self {
            Self::hOReportInformation(value)
        }
    }
    impl From<ProtocolIEField> for SONInformationReport {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SONInformationRequest {
        #[rasn(identifier = "xn-TNL-configuration-info")]
        xn_TNL_configuration_info = 0,
    }
    #[doc = " This IE includes information from the source Core node to the target Core node for reroute information provide by NSSF."]
    #[doc = " The octets of the OCTET STRING are encoded according to the specifications of the Core network."]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SRVCCOperationPossible {
        possible = 0,
        notPossible = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct SST(pub FixedOctetString<1usize>);
    #[doc = " S"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ScheduledCommunicationTime {
        #[rasn(size("7"), identifier = "dayofWeek")]
        pub dayof_week: Option<BitString>,
        #[rasn(value("0..=86399", extensible), identifier = "timeofDayStart")]
        pub timeof_day_start: Option<Integer>,
        #[rasn(value("0..=86399", extensible), identifier = "timeofDayEnd")]
        pub timeof_day_end: Option<Integer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ScheduledCommunicationTime {
        pub fn new(
            dayof_week: Option<BitString>,
            timeof_day_start: Option<Integer>,
            timeof_day_end: Option<Integer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                dayof_week,
                timeof_day_start,
                timeof_day_end,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SecondaryRATDataUsageReportTransfer {
        #[rasn(identifier = "secondaryRATUsageInformation")]
        pub secondary_ratusage_information: Option<SecondaryRATUsageInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SecondaryRATDataUsageReportTransfer {
        pub fn new(
            secondary_ratusage_information: Option<SecondaryRATUsageInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                secondary_ratusage_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SecondaryRATUsageInformation {
        #[rasn(identifier = "pDUSessionUsageReport")]
        pub p_dusession_usage_report: Option<PDUSessionUsageReport>,
        #[rasn(identifier = "qosFlowsUsageReportList")]
        pub qos_flows_usage_report_list: Option<QoSFlowsUsageReportList>,
        #[rasn(identifier = "iE-Extension")]
        pub i_e_extension: Option<ProtocolExtensionContainer>,
    }
    impl SecondaryRATUsageInformation {
        pub fn new(
            p_dusession_usage_report: Option<PDUSessionUsageReport>,
            qos_flows_usage_report_list: Option<QoSFlowsUsageReportList>,
            i_e_extension: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_dusession_usage_report,
                qos_flows_usage_report_list,
                i_e_extension,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SecurityContext {
        #[rasn(identifier = "nextHopChainingCount")]
        pub next_hop_chaining_count: NextHopChainingCount,
        #[rasn(identifier = "nextHopNH")]
        pub next_hop_nh: SecurityKey,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SecurityContext {
        pub fn new(
            next_hop_chaining_count: NextHopChainingCount,
            next_hop_nh: SecurityKey,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                next_hop_chaining_count,
                next_hop_nh,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SecurityIndication {
        #[rasn(identifier = "integrityProtectionIndication")]
        pub integrity_protection_indication: IntegrityProtectionIndication,
        #[rasn(identifier = "confidentialityProtectionIndication")]
        pub confidentiality_protection_indication: ConfidentialityProtectionIndication,
        #[rasn(identifier = "maximumIntegrityProtectedDataRate-UL")]
        pub maximum_integrity_protected_data_rate_ul: Option<MaximumIntegrityProtectedDataRate>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SecurityIndication {
        pub fn new(
            integrity_protection_indication: IntegrityProtectionIndication,
            confidentiality_protection_indication: ConfidentialityProtectionIndication,
            maximum_integrity_protected_data_rate_ul: Option<MaximumIntegrityProtectedDataRate>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                integrity_protection_indication,
                confidentiality_protection_indication,
                maximum_integrity_protected_data_rate_ul,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct SecurityKey(pub FixedBitString<256usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SecurityResult {
        #[rasn(identifier = "integrityProtectionResult")]
        pub integrity_protection_result: IntegrityProtectionResult,
        #[rasn(identifier = "confidentialityProtectionResult")]
        pub confidentiality_protection_result: ConfidentialityProtectionResult,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SecurityResult {
        pub fn new(
            integrity_protection_result: IntegrityProtectionResult,
            confidentiality_protection_result: ConfidentialityProtectionResult,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                integrity_protection_result,
                confidentiality_protection_result,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SensorMeasConfig {
        setup = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SensorMeasConfigNameItem {
        #[rasn(identifier = "sensorNameConfig")]
        pub sensor_name_config: SensorNameConfig,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SensorMeasConfigNameItem {
        pub fn new(
            sensor_name_config: SensorNameConfig,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                sensor_name_config,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=3"))]
    pub struct SensorMeasConfigNameList(pub SequenceOf<SensorMeasConfigNameItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SensorMeasurementConfiguration {
        #[rasn(identifier = "sensorMeasConfig")]
        pub sensor_meas_config: SensorMeasConfig,
        #[rasn(identifier = "sensorMeasConfigNameList")]
        pub sensor_meas_config_name_list: Option<SensorMeasConfigNameList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SensorMeasurementConfiguration {
        pub fn new(
            sensor_meas_config: SensorMeasConfig,
            sensor_meas_config_name_list: Option<SensorMeasConfigNameList>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                sensor_meas_config,
                sensor_meas_config_name_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SensorNameConfigUncompensatedBarometricConfig {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SensorNameConfigUeSpeedConfig {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SensorNameConfigUeOrientationConfig {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum SensorNameConfig {
        uncompensatedBarometricConfig(SensorNameConfigUncompensatedBarometricConfig),
        ueSpeedConfig(SensorNameConfigUeSpeedConfig),
        ueOrientationConfig(SensorNameConfigUeOrientationConfig),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<SensorNameConfigUncompensatedBarometricConfig> for SensorNameConfig {
        fn from(value: SensorNameConfigUncompensatedBarometricConfig) -> Self {
            Self::uncompensatedBarometricConfig(value)
        }
    }
    impl From<SensorNameConfigUeSpeedConfig> for SensorNameConfig {
        fn from(value: SensorNameConfigUeSpeedConfig) -> Self {
            Self::ueSpeedConfig(value)
        }
    }
    impl From<SensorNameConfigUeOrientationConfig> for SensorNameConfig {
        fn from(value: SensorNameConfigUeOrientationConfig) -> Self {
            Self::ueOrientationConfig(value)
        }
    }
    impl From<ProtocolIEField> for SensorNameConfig {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct SerialNumber(pub FixedBitString<16usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ServedGUAMIItem {
        #[rasn(identifier = "gUAMI")]
        pub g_uami: GUAMI,
        #[rasn(identifier = "backupAMFName")]
        pub backup_amfname: Option<AMFName>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ServedGUAMIItem {
        pub fn new(
            g_uami: GUAMI,
            backup_amfname: Option<AMFName>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                g_uami,
                backup_amfname,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct ServedGUAMIList(pub SequenceOf<ServedGUAMIItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct ServiceAreaInformation(pub SequenceOf<ServiceAreaInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "ServiceAreaInformation-Item")]
    #[non_exhaustive]
    pub struct ServiceAreaInformationItem {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "allowedTACs")]
        pub allowed_tacs: Option<AllowedTACs>,
        #[rasn(identifier = "notAllowedTACs")]
        pub not_allowed_tacs: Option<NotAllowedTACs>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ServiceAreaInformationItem {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            allowed_tacs: Option<AllowedTACs>,
            not_allowed_tacs: Option<NotAllowedTACs>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                allowed_tacs,
                not_allowed_tacs,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ServiceType {
        streaming = 0,
        mTSI = 1,
        vR = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "SgNB-UE-X2AP-ID", value("0..=4294967295"))]
    pub struct SgNBUEX2APID(pub u32);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SharedNGU-MulticastTNLInformation")]
    #[non_exhaustive]
    pub struct SharedNGUMulticastTNLInformation {
        #[rasn(identifier = "iP-MulticastAddress")]
        pub i_p_multicast_address: TransportLayerAddress,
        #[rasn(identifier = "iP-SourceAddress")]
        pub i_p_source_address: TransportLayerAddress,
        #[rasn(identifier = "gTP-TEID")]
        pub g_tp_teid: GTPTEID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SharedNGUMulticastTNLInformation {
        pub fn new(
            i_p_multicast_address: TransportLayerAddress,
            i_p_source_address: TransportLayerAddress,
            g_tp_teid: GTPTEID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                i_p_multicast_address,
                i_p_source_address,
                g_tp_teid,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SliceMDTItem {
        #[rasn(identifier = "sNSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SliceMDTItem {
        pub fn new(s_nssai: SNSSAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                s_nssai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct SliceMDTList(pub SequenceOf<SliceMDTItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SliceOverloadItem {
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SliceOverloadItem {
        pub fn new(s_nssai: SNSSAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                s_nssai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct SliceOverloadList(pub SequenceOf<SliceOverloadItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SliceSupportItem {
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SliceSupportItem {
        pub fn new(s_nssai: SNSSAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                s_nssai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct SliceSupportList(pub SequenceOf<SliceSupportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct SliceSupportListQMC(pub SequenceOf<SliceSupportQMCItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SliceSupportQMC-Item")]
    #[non_exhaustive]
    pub struct SliceSupportQMCItem {
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SliceSupportQMCItem {
        pub fn new(s_nssai: SNSSAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                s_nssai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "SourceNGRANNode-ToTargetNGRANNode-TransparentContainer"
    )]
    #[non_exhaustive]
    pub struct SourceNGRANNodeToTargetNGRANNodeTransparentContainer {
        #[rasn(identifier = "rRCContainer")]
        pub r_rccontainer: RRCContainer,
        #[rasn(identifier = "pDUSessionResourceInformationList")]
        pub p_dusession_resource_information_list: Option<PDUSessionResourceInformationList>,
        #[rasn(identifier = "e-RABInformationList")]
        pub e_rabinformation_list: Option<ERABInformationList>,
        #[rasn(identifier = "targetCell-ID")]
        pub target_cell_id: NGRANCGI,
        #[rasn(identifier = "indexToRFSP")]
        pub index_to_rfsp: Option<IndexToRFSP>,
        #[rasn(identifier = "uEHistoryInformation")]
        pub u_ehistory_information: UEHistoryInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SourceNGRANNodeToTargetNGRANNodeTransparentContainer {
        pub fn new(
            r_rccontainer: RRCContainer,
            p_dusession_resource_information_list: Option<PDUSessionResourceInformationList>,
            e_rabinformation_list: Option<ERABInformationList>,
            target_cell_id: NGRANCGI,
            index_to_rfsp: Option<IndexToRFSP>,
            u_ehistory_information: UEHistoryInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                r_rccontainer,
                p_dusession_resource_information_list,
                e_rabinformation_list,
                target_cell_id,
                index_to_rfsp,
                u_ehistory_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum SourceNodeID {
        #[rasn(identifier = "sourceengNB-ID")]
        sourceengNB_ID(GlobalGNBID),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<GlobalGNBID> for SourceNodeID {
        fn from(value: GlobalGNBID) -> Self {
            Self::sourceengNB_ID(value)
        }
    }
    impl From<ProtocolIEField> for SourceNodeID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SourceOfUEActivityBehaviourInformation {
        #[rasn(identifier = "subscription-information")]
        subscription_information = 0,
        statistics = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SourceRANNodeID {
        #[rasn(identifier = "globalRANNodeID")]
        pub global_rannode_id: GlobalRANNodeID,
        #[rasn(identifier = "selectedTAI")]
        pub selected_tai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SourceRANNodeID {
        pub fn new(
            global_rannode_id: GlobalRANNodeID,
            selected_tai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_rannode_id,
                selected_tai,
                i_e_extensions,
            }
        }
    }
    #[doc = " This IE includes a transparent container from the source RAN node to the target RAN node."]
    #[doc = " The octets of the OCTET STRING are encoded according to the specifications of the target system."]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SourceToTarget-AMFInformationReroute")]
    #[non_exhaustive]
    pub struct SourceToTargetAMFInformationReroute {
        #[rasn(identifier = "configuredNSSAI")]
        pub configured_nssai: Option<ConfiguredNSSAI>,
        #[rasn(identifier = "rejectedNSSAIinPLMN")]
        pub rejected_nssaiin_plmn: Option<RejectedNSSAIinPLMN>,
        #[rasn(identifier = "rejectedNSSAIinTA")]
        pub rejected_nssaiin_ta: Option<RejectedNSSAIinTA>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SourceToTargetAMFInformationReroute {
        pub fn new(
            configured_nssai: Option<ConfiguredNSSAI>,
            rejected_nssaiin_plmn: Option<RejectedNSSAIinPLMN>,
            rejected_nssaiin_ta: Option<RejectedNSSAIinTA>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                configured_nssai,
                rejected_nssaiin_plmn,
                rejected_nssaiin_ta,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "SourceToTarget-TransparentContainer")]
    pub struct SourceToTargetTransparentContainer(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SuccessfulHandoverReport-Item")]
    #[non_exhaustive]
    pub struct SuccessfulHandoverReportItem {
        #[rasn(identifier = "successfulHOReportContainer")]
        pub successful_horeport_container: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SuccessfulHandoverReportItem {
        pub fn new(
            successful_horeport_container: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                successful_horeport_container,
                i_e_extensions,
            }
        }
    }
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = " SON Information Report"]
    #[doc = " "]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[doc = ""]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct SuccessfulHandoverReportList(pub SequenceOf<SuccessfulHandoverReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SuccessfulPSCellChangeReport-Item")]
    #[non_exhaustive]
    pub struct SuccessfulPSCellChangeReportItem {
        #[rasn(identifier = "successfulPSCellChangeReportContainer")]
        pub successful_pscell_change_report_container: OctetString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SuccessfulPSCellChangeReportItem {
        pub fn new(
            successful_pscell_change_report_container: OctetString,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                successful_pscell_change_report_container,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct SuccessfulPSCellChangeReportList(pub SequenceOf<SuccessfulPSCellChangeReportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SupportedTAItem {
        #[rasn(identifier = "tAC")]
        pub t_ac: TAC,
        #[rasn(identifier = "broadcastPLMNList")]
        pub broadcast_plmnlist: BroadcastPLMNList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl SupportedTAItem {
        pub fn new(
            t_ac: TAC,
            broadcast_plmnlist: BroadcastPLMNList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_ac,
                broadcast_plmnlist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct SupportedTAList(pub SequenceOf<SupportedTAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SupportedUEType {
        #[rasn(identifier = "non-RedCap-eRedCap-UE")]
        non_RedCap_eRedCap_UE = 0,
        #[rasn(identifier = "redCap-eRedCap-UE")]
        redCap_eRedCap_UE = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct SupportedUETypeList(pub SequenceOf<SupportedUEType>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=1920000", extensible))]
    pub struct SurvivalTime(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Suspend-Request-Indication")]
    #[non_exhaustive]
    pub enum SuspendRequestIndication {
        #[rasn(identifier = "suspend-requested")]
        suspend_requested = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Suspend-Response-Indication")]
    #[non_exhaustive]
    pub enum SuspendResponseIndication {
        #[rasn(identifier = "suspend-indicated")]
        suspend_indicated = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SuspendIndicator {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TABasedMDT {
        #[rasn(identifier = "tAListforMDT")]
        pub t_alistfor_mdt: TAListforMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TABasedMDT {
        pub fn new(
            t_alistfor_mdt: TAListforMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_alistfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TABasedQMC {
        #[rasn(identifier = "tAListforQMC")]
        pub t_alistfor_qmc: TAListforQMC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TABasedQMC {
        pub fn new(
            t_alistfor_qmc: TAListforQMC,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_alistfor_qmc,
                i_e_extensions,
            }
        }
    }
    #[doc = " T"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct TAC(pub FixedOctetString<3usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=12"))]
    pub struct TACListInNRNTN(pub SequenceOf<TAC>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TAI {
        #[rasn(identifier = "pLMNIdentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(identifier = "tAC")]
        pub t_ac: TAC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAI {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            t_ac: TAC,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                t_ac,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TAIBasedMDT {
        #[rasn(identifier = "tAIListforMDT")]
        pub t_ailistfor_mdt: TAIListforMDT,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAIBasedMDT {
        pub fn new(
            t_ailistfor_mdt: TAIListforMDT,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_ailistfor_mdt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TAIBasedQMC {
        #[rasn(identifier = "tAIListforQMC")]
        pub t_ailistfor_qmc: TAIListforQMC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAIBasedQMC {
        pub fn new(
            t_ailistfor_qmc: TAIListforQMC,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_ailistfor_qmc,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TAIBroadcastEUTRA(pub SequenceOf<TAIBroadcastEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TAIBroadcastEUTRA-Item")]
    #[non_exhaustive]
    pub struct TAIBroadcastEUTRAItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "completedCellsInTAI-EUTRA")]
        pub completed_cells_in_tai_eutra: CompletedCellsInTAIEUTRA,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAIBroadcastEUTRAItem {
        pub fn new(
            t_ai: TAI,
            completed_cells_in_tai_eutra: CompletedCellsInTAIEUTRA,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_ai,
                completed_cells_in_tai_eutra,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TAIBroadcastNR(pub SequenceOf<TAIBroadcastNRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TAIBroadcastNR-Item")]
    #[non_exhaustive]
    pub struct TAIBroadcastNRItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "completedCellsInTAI-NR")]
        pub completed_cells_in_tai_nr: CompletedCellsInTAINR,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAIBroadcastNRItem {
        pub fn new(
            t_ai: TAI,
            completed_cells_in_tai_nr: CompletedCellsInTAINR,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_ai,
                completed_cells_in_tai_nr,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TAICancelledEUTRA(pub SequenceOf<TAICancelledEUTRAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TAICancelledEUTRA-Item")]
    #[non_exhaustive]
    pub struct TAICancelledEUTRAItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "cancelledCellsInTAI-EUTRA")]
        pub cancelled_cells_in_tai_eutra: CancelledCellsInTAIEUTRA,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAICancelledEUTRAItem {
        pub fn new(
            t_ai: TAI,
            cancelled_cells_in_tai_eutra: CancelledCellsInTAIEUTRA,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_ai,
                cancelled_cells_in_tai_eutra,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TAICancelledNR(pub SequenceOf<TAICancelledNRItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TAICancelledNR-Item")]
    #[non_exhaustive]
    pub struct TAICancelledNRItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "cancelledCellsInTAI-NR")]
        pub cancelled_cells_in_tai_nr: CancelledCellsInTAINR,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAICancelledNRItem {
        pub fn new(
            t_ai: TAI,
            cancelled_cells_in_tai_nr: CancelledCellsInTAINR,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_ai,
                cancelled_cells_in_tai_nr,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct TAIListForInactive(pub SequenceOf<TAIListForInactiveItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TAIListForInactiveItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAIListForInactiveItem {
        pub fn new(t_ai: TAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct TAIListForPaging(pub SequenceOf<TAIListForPagingItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TAIListForPagingItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAIListForPagingItem {
        pub fn new(t_ai: TAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=2048"))]
    pub struct TAIListForRestart(pub SequenceOf<TAI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TAIListForWarning(pub SequenceOf<TAI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct TAIListforMDT(pub SequenceOf<TAI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct TAIListforQMC(pub SequenceOf<TAI>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TAIMBSSupportItem {
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAIMBSSupportItem {
        pub fn new(t_ai: TAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct TAIMBSSupportList(pub SequenceOf<TAIMBSSupportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TAINSAGSupportItem {
        #[rasn(identifier = "nSAG-ID")]
        pub n_sag_id: NSAGID,
        #[rasn(identifier = "nSAGSliceSupportList")]
        pub n_sagslice_support_list: ExtendedSliceSupportList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TAINSAGSupportItem {
        pub fn new(
            n_sag_id: NSAGID,
            n_sagslice_support_list: ExtendedSliceSupportList,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_sag_id,
                n_sagslice_support_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct TAINSAGSupportList(pub SequenceOf<TAINSAGSupportItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct TAListforMDT(pub SequenceOf<TAC>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct TAListforQMC(pub SequenceOf<TAC>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct TLContainer(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct TMGI(pub FixedOctetString<6usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "TNAP-ID")]
    pub struct TNAPID(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "TNGF-ID")]
    pub enum TNGFID {
        #[rasn(size("32", extensible), identifier = "tNGF-ID")]
        tNGF_ID(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<BitString> for TNGFID {
        fn from(value: BitString) -> Self {
            Self::tNGF_ID(value)
        }
    }
    impl From<ProtocolIEField> for TNGFID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct TNLAddressWeightFactor(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TNLAssociationItem {
        #[rasn(identifier = "tNLAssociationAddress")]
        pub t_nlassociation_address: CPTransportLayerInformation,
        pub cause: Cause,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TNLAssociationItem {
        pub fn new(
            t_nlassociation_address: CPTransportLayerInformation,
            cause: Cause,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_nlassociation_address,
                cause,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct TNLAssociationList(pub SequenceOf<TNLAssociationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum TNLAssociationUsage {
        ue = 0,
        #[rasn(identifier = "non-ue")]
        non_ue = 1,
        both = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TSCAssistanceInformation {
        pub periodicity: Periodicity,
        #[rasn(identifier = "burstArrivalTime")]
        pub burst_arrival_time: Option<BurstArrivalTime>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TSCAssistanceInformation {
        pub fn new(
            periodicity: Periodicity,
            burst_arrival_time: Option<BurstArrivalTime>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                periodicity,
                burst_arrival_time,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TSCFeedbackInformation {
        #[rasn(
            value("-640000..=640000", extensible),
            identifier = "burstArrivalTimeOffset"
        )]
        pub burst_arrival_time_offset: Integer,
        #[rasn(identifier = "adjustedPeriodicity")]
        pub adjusted_periodicity: Option<Periodicity>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TSCFeedbackInformation {
        pub fn new(
            burst_arrival_time_offset: Integer,
            adjusted_periodicity: Option<Periodicity>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                burst_arrival_time_offset,
                adjusted_periodicity,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TSCTrafficCharacteristics {
        #[rasn(identifier = "tSCAssistanceInformationDL")]
        pub t_scassistance_information_dl: Option<TSCAssistanceInformation>,
        #[rasn(identifier = "tSCAssistanceInformationUL")]
        pub t_scassistance_information_ul: Option<TSCAssistanceInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TSCTrafficCharacteristics {
        pub fn new(
            t_scassistance_information_dl: Option<TSCAssistanceInformation>,
            t_scassistance_information_ul: Option<TSCAssistanceInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_scassistance_information_dl,
                t_scassistance_information_ul,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TSCTrafficCharacteristicsFeedback {
        #[rasn(identifier = "tSCFeedbackInformationDL")]
        pub t_scfeedback_information_dl: Option<TSCFeedbackInformation>,
        #[rasn(identifier = "tSCFeedbackInformationUL")]
        pub t_scfeedback_information_ul: Option<TSCFeedbackInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TSCTrafficCharacteristicsFeedback {
        pub fn new(
            t_scfeedback_information_dl: Option<TSCFeedbackInformation>,
            t_scfeedback_information_ul: Option<TSCFeedbackInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_scfeedback_information_dl,
                t_scfeedback_information_ul,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "TWAP-ID")]
    pub struct TWAPID(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "TWIF-ID")]
    pub enum TWIFID {
        #[rasn(size("32", extensible), identifier = "tWIF-ID")]
        tWIF_ID(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<BitString> for TWIFID {
        fn from(value: BitString) -> Self {
            Self::tWIF_ID(value)
        }
    }
    impl From<ProtocolIEField> for TWIFID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TargetHomeENB-ID")]
    #[non_exhaustive]
    pub struct TargetHomeENBID {
        #[rasn(identifier = "pLMNidentity")]
        pub p_lmnidentity: PLMNIdentity,
        #[rasn(size("28"), identifier = "homeENB-ID")]
        pub home_enb_id: BitString,
        #[rasn(identifier = "selected-EPS-TAI")]
        pub selected_eps_tai: EPSTAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetHomeENBID {
        pub fn new(
            p_lmnidentity: PLMNIdentity,
            home_enb_id: BitString,
            selected_eps_tai: EPSTAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                p_lmnidentity,
                home_enb_id,
                selected_eps_tai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum TargetID {
        targetRANNodeID(TargetRANNodeID),
        #[rasn(identifier = "targeteNB-ID")]
        targeteNB_ID(TargeteNBID),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<TargetRANNodeID> for TargetID {
        fn from(value: TargetRANNodeID) -> Self {
            Self::targetRANNodeID(value)
        }
    }
    impl From<TargeteNBID> for TargetID {
        fn from(value: TargeteNBID) -> Self {
            Self::targeteNB_ID(value)
        }
    }
    impl From<ProtocolIEField> for TargetID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "TargetNGRANNode-ToSourceNGRANNode-FailureTransparentContainer"
    )]
    #[non_exhaustive]
    pub struct TargetNGRANNodeToSourceNGRANNodeFailureTransparentContainer {
        #[rasn(identifier = "cell-CAGInformation")]
        pub cell_caginformation: Option<CellCAGInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetNGRANNodeToSourceNGRANNodeFailureTransparentContainer {
        pub fn new(
            cell_caginformation: Option<CellCAGInformation>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                cell_caginformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "TargetNGRANNode-ToSourceNGRANNode-TransparentContainer"
    )]
    #[non_exhaustive]
    pub struct TargetNGRANNodeToSourceNGRANNodeTransparentContainer {
        #[rasn(identifier = "rRCContainer")]
        pub r_rccontainer: RRCContainer,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetNGRANNodeToSourceNGRANNodeTransparentContainer {
        pub fn new(
            r_rccontainer: RRCContainer,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                r_rccontainer,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct TargetNSSAI(pub SequenceOf<TargetNSSAIItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TargetNSSAI-Item")]
    #[non_exhaustive]
    pub struct TargetNSSAIItem {
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetNSSAIItem {
        pub fn new(s_nssai: SNSSAI, i_e_extensions: Option<ProtocolExtensionContainer>) -> Self {
            Self {
                s_nssai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TargetNSSAIInformation {
        #[rasn(identifier = "targetNSSAI")]
        pub target_nssai: TargetNSSAI,
        #[rasn(identifier = "indexToRFSP")]
        pub index_to_rfsp: IndexToRFSP,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetNSSAIInformation {
        pub fn new(
            target_nssai: TargetNSSAI,
            index_to_rfsp: IndexToRFSP,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                target_nssai,
                index_to_rfsp,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TargetRANNodeID {
        #[rasn(identifier = "globalRANNodeID")]
        pub global_rannode_id: GlobalRANNodeID,
        #[rasn(identifier = "selectedTAI")]
        pub selected_tai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetRANNodeID {
        pub fn new(
            global_rannode_id: GlobalRANNodeID,
            selected_tai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_rannode_id,
                selected_tai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TargetRANNodeID-RIM")]
    #[non_exhaustive]
    pub struct TargetRANNodeIDRIM {
        #[rasn(identifier = "globalRANNodeID")]
        pub global_rannode_id: GlobalRANNodeID,
        #[rasn(identifier = "selectedTAI")]
        pub selected_tai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetRANNodeIDRIM {
        pub fn new(
            global_rannode_id: GlobalRANNodeID,
            selected_tai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_rannode_id,
                selected_tai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TargetRANNodeID-SON")]
    #[non_exhaustive]
    pub struct TargetRANNodeIDSON {
        #[rasn(identifier = "globalRANNodeID")]
        pub global_rannode_id: GlobalRANNodeID,
        #[rasn(identifier = "selectedTAI")]
        pub selected_tai: TAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetRANNodeIDSON {
        pub fn new(
            global_rannode_id: GlobalRANNodeID,
            selected_tai: TAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_rannode_id,
                selected_tai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TargetRNC-ID")]
    #[non_exhaustive]
    pub struct TargetRNCID {
        #[rasn(identifier = "lAI")]
        pub l_ai: LAI,
        #[rasn(identifier = "rNC-ID")]
        pub r_nc_id: RNCID,
        #[rasn(identifier = "extendedRNC-ID")]
        pub extended_rnc_id: Option<ExtendedRNCID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargetRNCID {
        pub fn new(
            l_ai: LAI,
            r_nc_id: RNCID,
            extended_rnc_id: Option<ExtendedRNCID>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                l_ai,
                r_nc_id,
                extended_rnc_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "TargetToSource-TransparentContainer")]
    pub struct TargetToSourceTransparentContainer(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TargeteNB-ID")]
    #[non_exhaustive]
    pub struct TargeteNBID {
        #[rasn(identifier = "globalENB-ID")]
        pub global_enb_id: GlobalNgENBID,
        #[rasn(identifier = "selected-EPS-TAI")]
        pub selected_eps_tai: EPSTAI,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TargeteNBID {
        pub fn new(
            global_enb_id: GlobalNgENBID,
            selected_eps_tai: EPSTAI,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                global_enb_id,
                selected_eps_tai,
                i_e_extensions,
            }
        }
    }
    #[doc = " This IE includes a transparent container from the target RAN node to the source RAN node."]
    #[doc = " The octets of the OCTET STRING are encoded according to the specifications of the target system."]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "TargettoSource-Failure-TransparentContainer")]
    pub struct TargettoSourceFailureTransparentContainer(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "Threshold-RSRP", value("0..=127"))]
    pub struct ThresholdRSRP(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "Threshold-RSRQ", value("0..=127"))]
    pub struct ThresholdRSRQ(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "Threshold-SINR", value("0..=127"))]
    pub struct ThresholdSINR(pub u8);
    #[doc = " This IE includes a transparent container from the target RAN node to the source RAN node."]
    #[doc = " The octets of the OCTET STRING are encoded according to the specifications of the target system (if applicable)."]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TimeBasedHandoverInformation {
        #[rasn(identifier = "hOWindowStart")]
        pub h_owindow_start: HandoverWindowStart,
        #[rasn(identifier = "hOWindowDuration")]
        pub h_owindow_duration: HandoverWindowDuration,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TimeBasedHandoverInformation {
        pub fn new(
            h_owindow_start: HandoverWindowStart,
            h_owindow_duration: HandoverWindowDuration,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                h_owindow_start,
                h_owindow_duration,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=172800", extensible))]
    pub struct TimeSinceFailure(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct TimeStamp(pub FixedOctetString<4usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum TimeSyncAssistanceInfoTimeDistributionIndication {
        enabled = 0,
        disabled = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TimeSyncAssistanceInfo {
        #[rasn(identifier = "timeDistributionIndication")]
        pub time_distribution_indication: TimeSyncAssistanceInfoTimeDistributionIndication,
        #[rasn(value("1..=1000000", extensible), identifier = "uUTimeSyncErrorBudget")]
        pub u_utime_sync_error_budget: Option<Integer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TimeSyncAssistanceInfo {
        pub fn new(
            time_distribution_indication: TimeSyncAssistanceInfoTimeDistributionIndication,
            u_utime_sync_error_budget: Option<Integer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                time_distribution_indication,
                u_utime_sync_error_budget,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum TimeToTrigger {
        ms0 = 0,
        ms40 = 1,
        ms64 = 2,
        ms80 = 3,
        ms100 = 4,
        ms128 = 5,
        ms160 = 6,
        ms256 = 7,
        ms320 = 8,
        ms480 = 9,
        ms512 = 10,
        ms640 = 11,
        ms1024 = 12,
        ms1280 = 13,
        ms2560 = 14,
        ms5120 = 15,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum TimeToWait {
        v1s = 0,
        v2s = 1,
        v5s = 2,
        v10s = 3,
        v20s = 4,
        v60s = 5,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=4095"))]
    pub struct TimeUEStayedInCell(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=40950"))]
    pub struct TimeUEStayedInCellEnhancedGranularity(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum TimerApproachForGUAMIRemoval {
        #[rasn(identifier = "apply-timer")]
        apply_timer = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TooearlyIntersystemHO {
        #[rasn(identifier = "sourcecellID")]
        pub sourcecell_id: EUTRACGI,
        #[rasn(identifier = "failurecellID")]
        pub failurecell_id: NGRANCGI,
        #[rasn(identifier = "uERLFReportContainer")]
        pub u_erlfreport_container: Option<UERLFReportContainer>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TooearlyIntersystemHO {
        pub fn new(
            sourcecell_id: EUTRACGI,
            failurecell_id: NGRANCGI,
            u_erlfreport_container: Option<UERLFReportContainer>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                sourcecell_id,
                failurecell_id,
                u_erlfreport_container,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TraceActivation {
        #[rasn(identifier = "nGRANTraceID")]
        pub n_grantrace_id: NGRANTraceID,
        #[rasn(identifier = "interfacesToTrace")]
        pub interfaces_to_trace: InterfacesToTrace,
        #[rasn(identifier = "traceDepth")]
        pub trace_depth: TraceDepth,
        #[rasn(identifier = "traceCollectionEntityIPAddress")]
        pub trace_collection_entity_ipaddress: TransportLayerAddress,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl TraceActivation {
        pub fn new(
            n_grantrace_id: NGRANTraceID,
            interfaces_to_trace: InterfacesToTrace,
            trace_depth: TraceDepth,
            trace_collection_entity_ipaddress: TransportLayerAddress,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_grantrace_id,
                interfaces_to_trace,
                trace_depth,
                trace_collection_entity_ipaddress,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum TraceDepth {
        minimum = 0,
        medium = 1,
        maximum = 2,
        minimumWithoutVendorSpecificExtension = 3,
        mediumWithoutVendorSpecificExtension = 4,
        maximumWithoutVendorSpecificExtension = 5,
        #[rasn(extension_addition)]
        minimumOnlyVendorSpecificTraceRecord = 6,
        #[rasn(extension_addition)]
        mediumOnlyVendorSpecificTraceRecord = 7,
        #[rasn(extension_addition)]
        maximumOnlyVendorSpecificTraceRecord = 8,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=99"))]
    pub struct TrafficLoadReductionIndication(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=160", extensible))]
    pub struct TransportLayerAddress(pub BitString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum TypeOfError {
        #[rasn(identifier = "not-understood")]
        not_understood = 0,
        missing = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UEDifferentiationInfoPeriodicCommunicationIndicator {
        periodically = 0,
        ondemand = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UEDifferentiationInfoStationaryIndication {
        stationary = 0,
        mobile = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UEDifferentiationInfoTrafficProfile {
        #[rasn(identifier = "single-packet")]
        single_packet = 0,
        #[rasn(identifier = "dual-packets")]
        dual_packets = 1,
        #[rasn(identifier = "multiple-packets")]
        multiple_packets = 2,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UEDifferentiationInfoBatteryIndication {
        #[rasn(identifier = "battery-powered")]
        battery_powered = 0,
        #[rasn(identifier = "battery-powered-not-rechargeable-or-replaceable")]
        battery_powered_not_rechargeable_or_replaceable = 1,
        #[rasn(identifier = "not-battery-powered")]
        not_battery_powered = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-DifferentiationInfo")]
    #[non_exhaustive]
    pub struct UEDifferentiationInfo {
        #[rasn(identifier = "periodicCommunicationIndicator")]
        pub periodic_communication_indicator:
            Option<UEDifferentiationInfoPeriodicCommunicationIndicator>,
        #[rasn(value("1..=3600", extensible), identifier = "periodicTime")]
        pub periodic_time: Option<Integer>,
        #[rasn(identifier = "scheduledCommunicationTime")]
        pub scheduled_communication_time: Option<ScheduledCommunicationTime>,
        #[rasn(identifier = "stationaryIndication")]
        pub stationary_indication: Option<UEDifferentiationInfoStationaryIndication>,
        #[rasn(identifier = "trafficProfile")]
        pub traffic_profile: Option<UEDifferentiationInfoTrafficProfile>,
        #[rasn(identifier = "batteryIndication")]
        pub battery_indication: Option<UEDifferentiationInfoBatteryIndication>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEDifferentiationInfo {
        pub fn new(
            periodic_communication_indicator: Option<
                UEDifferentiationInfoPeriodicCommunicationIndicator,
            >,
            periodic_time: Option<Integer>,
            scheduled_communication_time: Option<ScheduledCommunicationTime>,
            stationary_indication: Option<UEDifferentiationInfoStationaryIndication>,
            traffic_profile: Option<UEDifferentiationInfoTrafficProfile>,
            battery_indication: Option<UEDifferentiationInfoBatteryIndication>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                periodic_communication_indicator,
                periodic_time,
                scheduled_communication_time,
                stationary_indication,
                traffic_profile,
                battery_indication,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-NGAP-ID-pair")]
    #[non_exhaustive]
    pub struct UENGAPIDPair {
        #[rasn(identifier = "aMF-UE-NGAP-ID")]
        pub a_mf_ue_ngap_id: AMFUENGAPID,
        #[rasn(identifier = "rAN-UE-NGAP-ID")]
        pub r_an_ue_ngap_id: RANUENGAPID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UENGAPIDPair {
        pub fn new(
            a_mf_ue_ngap_id: AMFUENGAPID,
            r_an_ue_ngap_id: RANUENGAPID,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mf_ue_ngap_id,
                r_an_ue_ngap_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "UE-NGAP-IDs")]
    pub enum UENGAPIDs {
        #[rasn(identifier = "uE-NGAP-ID-pair")]
        uE_NGAP_ID_pair(UENGAPIDPair),
        #[rasn(identifier = "aMF-UE-NGAP-ID")]
        aMF_UE_NGAP_ID(AMFUENGAPID),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<UENGAPIDPair> for UENGAPIDs {
        fn from(value: UENGAPIDPair) -> Self {
            Self::uE_NGAP_ID_pair(value)
        }
    }
    impl From<AMFUENGAPID> for UENGAPIDs {
        fn from(value: AMFUENGAPID) -> Self {
            Self::aMF_UE_NGAP_ID(value)
        }
    }
    impl From<ProtocolIEField> for UENGAPIDs {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-PagingItem")]
    #[non_exhaustive]
    pub struct UEPagingItem {
        #[rasn(identifier = "uEIdentityIndexValue")]
        pub u_eidentity_index_value: UEIdentityIndexValue,
        #[rasn(identifier = "pagingDRX")]
        pub paging_drx: Option<PagingDRX>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEPagingItem {
        pub fn new(
            u_eidentity_index_value: UEIdentityIndexValue,
            paging_drx: Option<PagingDRX>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_eidentity_index_value,
                paging_drx,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=4096"), identifier = "UE-PagingList")]
    pub struct UEPagingList(pub SequenceOf<UEPagingItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "UE-UP-CIoT-Support")]
    #[non_exhaustive]
    pub enum UEUPCIoTSupport {
        supported = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-associatedLogicalNG-connectionItem")]
    #[non_exhaustive]
    pub struct UEAssociatedLogicalNGConnectionItem {
        #[rasn(identifier = "aMF-UE-NGAP-ID")]
        pub a_mf_ue_ngap_id: Option<AMFUENGAPID>,
        #[rasn(identifier = "rAN-UE-NGAP-ID")]
        pub r_an_ue_ngap_id: Option<RANUENGAPID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEAssociatedLogicalNGConnectionItem {
        pub fn new(
            a_mf_ue_ngap_id: Option<AMFUENGAPID>,
            r_an_ue_ngap_id: Option<RANUENGAPID>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                a_mf_ue_ngap_id,
                r_an_ue_ngap_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=65536"),
        identifier = "UE-associatedLogicalNG-connectionList"
    )]
    pub struct UEAssociatedLogicalNGConnectionList(
        pub SequenceOf<UEAssociatedLogicalNGConnectionItem>,
    );
    #[doc = " U"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEAggregateMaximumBitRate {
        #[rasn(identifier = "uEAggregateMaximumBitRateDL")]
        pub u_eaggregate_maximum_bit_rate_dl: BitRate,
        #[rasn(identifier = "uEAggregateMaximumBitRateUL")]
        pub u_eaggregate_maximum_bit_rate_ul: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEAggregateMaximumBitRate {
        pub fn new(
            u_eaggregate_maximum_bit_rate_dl: BitRate,
            u_eaggregate_maximum_bit_rate_ul: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_eaggregate_maximum_bit_rate_dl,
                u_eaggregate_maximum_bit_rate_ul,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UEAppLayerMeasConfigInfoQoEMeasurementStatus {
        ongoing = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEAppLayerMeasConfigInfo {
        #[rasn(identifier = "qoEReference")]
        pub qo_ereference: QoEReference,
        #[rasn(identifier = "serviceType")]
        pub service_type: ServiceType,
        #[rasn(identifier = "areaScopeOfQMC")]
        pub area_scope_of_qmc: Option<AreaScopeOfQMC>,
        #[rasn(identifier = "measCollEntityIPAddress")]
        pub meas_coll_entity_ipaddress: TransportLayerAddress,
        #[rasn(identifier = "qoEMeasurementStatus")]
        pub qo_emeasurement_status: Option<UEAppLayerMeasConfigInfoQoEMeasurementStatus>,
        #[rasn(size("1..=8000"), identifier = "containerForAppLayerMeasConfig")]
        pub container_for_app_layer_meas_config: Option<OctetString>,
        #[rasn(value("0..=15", extensible), identifier = "measConfigAppLayerID")]
        pub meas_config_app_layer_id: Option<Integer>,
        #[rasn(identifier = "sliceSupportListQMC")]
        pub slice_support_list_qmc: Option<SliceSupportListQMC>,
        #[rasn(identifier = "mDT-AlignmentInfo")]
        pub m_dt_alignment_info: Option<MDTAlignmentInfo>,
        #[rasn(identifier = "availableRANVisibleQoEMetrics")]
        pub available_ranvisible_qo_emetrics: Option<AvailableRANVisibleQoEMetrics>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEAppLayerMeasConfigInfo {
        pub fn new(
            qo_ereference: QoEReference,
            service_type: ServiceType,
            area_scope_of_qmc: Option<AreaScopeOfQMC>,
            meas_coll_entity_ipaddress: TransportLayerAddress,
            qo_emeasurement_status: Option<UEAppLayerMeasConfigInfoQoEMeasurementStatus>,
            container_for_app_layer_meas_config: Option<OctetString>,
            meas_config_app_layer_id: Option<Integer>,
            slice_support_list_qmc: Option<SliceSupportListQMC>,
            m_dt_alignment_info: Option<MDTAlignmentInfo>,
            available_ranvisible_qo_emetrics: Option<AvailableRANVisibleQoEMetrics>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qo_ereference,
                service_type,
                area_scope_of_qmc,
                meas_coll_entity_ipaddress,
                qo_emeasurement_status,
                container_for_app_layer_meas_config,
                meas_config_app_layer_id,
                slice_support_list_qmc,
                m_dt_alignment_info,
                available_ranvisible_qo_emetrics,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEAppLayerMeasInfoItem {
        #[rasn(identifier = "uEAppLayerMeasConfigInfo")]
        pub u_eapp_layer_meas_config_info: UEAppLayerMeasConfigInfo,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEAppLayerMeasInfoItem {
        pub fn new(
            u_eapp_layer_meas_config_info: UEAppLayerMeasConfigInfo,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_eapp_layer_meas_config_info,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct UEAppLayerMeasInfoList(pub SequenceOf<UEAppLayerMeasInfoItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UECapabilityInfoRequest {
        requested = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UEContextRequest {
        requested = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextResumeRequestTransfer {
        #[rasn(identifier = "qosFlowFailedToResumeList")]
        pub qos_flow_failed_to_resume_list: Option<QosFlowListWithCause>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEContextResumeRequestTransfer {
        pub fn new(
            qos_flow_failed_to_resume_list: Option<QosFlowListWithCause>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_failed_to_resume_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextResumeResponseTransfer {
        #[rasn(identifier = "qosFlowFailedToResumeList")]
        pub qos_flow_failed_to_resume_list: Option<QosFlowListWithCause>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEContextResumeResponseTransfer {
        pub fn new(
            qos_flow_failed_to_resume_list: Option<QosFlowListWithCause>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                qos_flow_failed_to_resume_list,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextSuspendRequestTransfer {
        #[rasn(identifier = "suspendIndicator")]
        pub suspend_indicator: Option<SuspendIndicator>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEContextSuspendRequestTransfer {
        pub fn new(
            suspend_indicator: Option<SuspendIndicator>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                suspend_indicator,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct UEHistoryInformation(pub SequenceOf<LastVisitedCellItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum UEHistoryInformationFromTheUE {
        nR(NRMobilityHistoryReport),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<NRMobilityHistoryReport> for UEHistoryInformationFromTheUE {
        fn from(value: NRMobilityHistoryReport) -> Self {
            Self::nR(value)
        }
    }
    impl From<ProtocolIEField> for UEHistoryInformationFromTheUE {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum UEIdentityIndexValue {
        #[rasn(size("10"))]
        indexLength10(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<BitString> for UEIdentityIndexValue {
        fn from(value: BitString) -> Self {
            Self::indexLength10(value)
        }
    }
    impl From<ProtocolIEField> for UEIdentityIndexValue {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum UEPagingIdentity {
        #[rasn(identifier = "fiveG-S-TMSI")]
        fiveG_S_TMSI(FiveGSTMSI),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<FiveGSTMSI> for UEPagingIdentity {
        fn from(value: FiveGSTMSI) -> Self {
            Self::fiveG_S_TMSI(value)
        }
    }
    impl From<ProtocolIEField> for UEPagingIdentity {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UEPresence {
        #[rasn(identifier = "in")]
        R_in = 0,
        out = 1,
        unknown = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPresenceInAreaOfInterestItem {
        #[rasn(identifier = "locationReportingReferenceID")]
        pub location_reporting_reference_id: LocationReportingReferenceID,
        #[rasn(identifier = "uEPresence")]
        pub u_epresence: UEPresence,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UEPresenceInAreaOfInterestItem {
        pub fn new(
            location_reporting_reference_id: LocationReportingReferenceID,
            u_epresence: UEPresence,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                location_reporting_reference_id,
                u_epresence,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct UEPresenceInAreaOfInterestList(pub SequenceOf<UEPresenceInAreaOfInterestItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum UERLFReportContainer {
        nR(NRUERLFReportContainer),
        lTE(LTEUERLFReportContainer),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<NRUERLFReportContainer> for UERLFReportContainer {
        fn from(value: NRUERLFReportContainer) -> Self {
            Self::nR(value)
        }
    }
    impl From<LTEUERLFReportContainer> for UERLFReportContainer {
        fn from(value: LTEUERLFReportContainer) -> Self {
            Self::lTE(value)
        }
    }
    impl From<ProtocolIEField> for UERLFReportContainer {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct UERadioCapability(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UERadioCapabilityForPaging {
        #[rasn(identifier = "uERadioCapabilityForPagingOfNR")]
        pub u_eradio_capability_for_paging_of_nr: Option<UERadioCapabilityForPagingOfNR>,
        #[rasn(identifier = "uERadioCapabilityForPagingOfEUTRA")]
        pub u_eradio_capability_for_paging_of_eutra: Option<UERadioCapabilityForPagingOfEUTRA>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UERadioCapabilityForPaging {
        pub fn new(
            u_eradio_capability_for_paging_of_nr: Option<UERadioCapabilityForPagingOfNR>,
            u_eradio_capability_for_paging_of_eutra: Option<UERadioCapabilityForPagingOfEUTRA>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_eradio_capability_for_paging_of_nr,
                u_eradio_capability_for_paging_of_eutra,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct UERadioCapabilityForPagingOfEUTRA(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "UERadioCapabilityForPagingOfNB-IoT")]
    pub struct UERadioCapabilityForPagingOfNBIoT(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct UERadioCapabilityForPagingOfNR(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct UERadioCapabilityID(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UERetentionInformation {
        #[rasn(identifier = "ues-retained")]
        ues_retained = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UESecurityCapabilities {
        #[rasn(identifier = "nRencryptionAlgorithms")]
        pub n_rencryption_algorithms: NRencryptionAlgorithms,
        #[rasn(identifier = "nRintegrityProtectionAlgorithms")]
        pub n_rintegrity_protection_algorithms: NRintegrityProtectionAlgorithms,
        #[rasn(identifier = "eUTRAencryptionAlgorithms")]
        pub e_utraencryption_algorithms: EUTRAencryptionAlgorithms,
        #[rasn(identifier = "eUTRAintegrityProtectionAlgorithms")]
        pub e_utraintegrity_protection_algorithms: EUTRAintegrityProtectionAlgorithms,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UESecurityCapabilities {
        pub fn new(
            n_rencryption_algorithms: NRencryptionAlgorithms,
            n_rintegrity_protection_algorithms: NRintegrityProtectionAlgorithms,
            e_utraencryption_algorithms: EUTRAencryptionAlgorithms,
            e_utraintegrity_protection_algorithms: EUTRAintegrityProtectionAlgorithms,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_rencryption_algorithms,
                n_rintegrity_protection_algorithms,
                e_utraencryption_algorithms,
                e_utraintegrity_protection_algorithms,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UESliceMaximumBitRateItem {
        #[rasn(identifier = "s-NSSAI")]
        pub s_nssai: SNSSAI,
        #[rasn(identifier = "uESliceMaximumBitRateDL")]
        pub u_eslice_maximum_bit_rate_dl: BitRate,
        #[rasn(identifier = "uESliceMaximumBitRateUL")]
        pub u_eslice_maximum_bit_rate_ul: BitRate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UESliceMaximumBitRateItem {
        pub fn new(
            s_nssai: SNSSAI,
            u_eslice_maximum_bit_rate_dl: BitRate,
            u_eslice_maximum_bit_rate_ul: BitRate,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                s_nssai,
                u_eslice_maximum_bit_rate_dl,
                u_eslice_maximum_bit_rate_ul,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct UESliceMaximumBitRateList(pub SequenceOf<UESliceMaximumBitRateItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UL-CP-SecurityInformation")]
    #[non_exhaustive]
    pub struct ULCPSecurityInformation {
        #[rasn(identifier = "ul-NAS-MAC")]
        pub ul_nas_mac: ULNASMAC,
        #[rasn(identifier = "ul-NAS-Count")]
        pub ul_nas_count: ULNASCount,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ULCPSecurityInformation {
        pub fn new(
            ul_nas_mac: ULNASMAC,
            ul_nas_count: ULNASCount,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                ul_nas_mac,
                ul_nas_count,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "UL-NAS-Count")]
    pub struct ULNASCount(pub FixedBitString<5usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "UL-NAS-MAC")]
    pub struct ULNASMAC(pub FixedBitString<16usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UL-NGU-UP-TNLModifyItem")]
    #[non_exhaustive]
    pub struct ULNGUUPTNLModifyItem {
        #[rasn(identifier = "uL-NGU-UP-TNLInformation")]
        pub u_l_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "dL-NGU-UP-TNLInformation")]
        pub d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl ULNGUUPTNLModifyItem {
        pub fn new(
            u_l_ngu_up_tnlinformation: UPTransportLayerInformation,
            d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_l_ngu_up_tnlinformation,
                d_l_ngu_up_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=4"), identifier = "UL-NGU-UP-TNLModifyList")]
    pub struct ULNGUUPTNLModifyList(pub SequenceOf<ULNGUUPTNLModifyItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ULForwarding {
        #[rasn(identifier = "ul-forwarding-proposed")]
        ul_forwarding_proposed = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum UPTransportLayerInformation {
        gTPTunnel(GTPTunnel),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<GTPTunnel> for UPTransportLayerInformation {
        fn from(value: GTPTunnel) -> Self {
            Self::gTPTunnel(value)
        }
    }
    impl From<ProtocolIEField> for UPTransportLayerInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UPTransportLayerInformationItem {
        #[rasn(identifier = "nGU-UP-TNLInformation")]
        pub n_gu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UPTransportLayerInformationItem {
        pub fn new(
            n_gu_up_tnlinformation: UPTransportLayerInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_gu_up_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=3"))]
    pub struct UPTransportLayerInformationList(pub SequenceOf<UPTransportLayerInformationItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UPTransportLayerInformationPairItem {
        #[rasn(identifier = "uL-NGU-UP-TNLInformation")]
        pub u_l_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "dL-NGU-UP-TNLInformation")]
        pub d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UPTransportLayerInformationPairItem {
        pub fn new(
            u_l_ngu_up_tnlinformation: UPTransportLayerInformation,
            d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                u_l_ngu_up_tnlinformation,
                d_l_ngu_up_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=3"))]
    pub struct UPTransportLayerInformationPairList(
        pub SequenceOf<UPTransportLayerInformationPairItem>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "URI-address")]
    pub struct URIAddress(pub VisibleString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UnavailableGUAMIItem {
        #[rasn(identifier = "gUAMI")]
        pub g_uami: GUAMI,
        #[rasn(identifier = "timerApproachForGUAMIRemoval")]
        pub timer_approach_for_guamiremoval: Option<TimerApproachForGUAMIRemoval>,
        #[rasn(identifier = "backupAMFName")]
        pub backup_amfname: Option<AMFName>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UnavailableGUAMIItem {
        pub fn new(
            g_uami: GUAMI,
            timer_approach_for_guamiremoval: Option<TimerApproachForGUAMIRemoval>,
            backup_amfname: Option<AMFName>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                g_uami,
                timer_approach_for_guamiremoval,
                backup_amfname,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct UnavailableGUAMIList(pub SequenceOf<UnavailableGUAMIItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("8", extensible))]
    pub struct UpdateFeedback(pub BitString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum UserLocationInformation {
        userLocationInformationEUTRA(UserLocationInformationEUTRA),
        userLocationInformationNR(UserLocationInformationNR),
        #[rasn(identifier = "userLocationInformationN3IWF-with-PortNumber")]
        userLocationInformationN3IWF_with_PortNumber(UserLocationInformationN3IWFWithPortNumber),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<UserLocationInformationEUTRA> for UserLocationInformation {
        fn from(value: UserLocationInformationEUTRA) -> Self {
            Self::userLocationInformationEUTRA(value)
        }
    }
    impl From<UserLocationInformationNR> for UserLocationInformation {
        fn from(value: UserLocationInformationNR) -> Self {
            Self::userLocationInformationNR(value)
        }
    }
    impl From<UserLocationInformationN3IWFWithPortNumber> for UserLocationInformation {
        fn from(value: UserLocationInformationN3IWFWithPortNumber) -> Self {
            Self::userLocationInformationN3IWF_with_PortNumber(value)
        }
    }
    impl From<ProtocolIEField> for UserLocationInformation {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UserLocationInformationEUTRA {
        #[rasn(identifier = "eUTRA-CGI")]
        pub e_utra_cgi: EUTRACGI,
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "timeStamp")]
        pub time_stamp: Option<TimeStamp>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UserLocationInformationEUTRA {
        pub fn new(
            e_utra_cgi: EUTRACGI,
            t_ai: TAI,
            time_stamp: Option<TimeStamp>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                e_utra_cgi,
                t_ai,
                time_stamp,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "UserLocationInformationN3IWF-with-PortNumber"
    )]
    #[non_exhaustive]
    pub struct UserLocationInformationN3IWFWithPortNumber {
        #[rasn(identifier = "iPAddress")]
        pub i_paddress: TransportLayerAddress,
        #[rasn(identifier = "portNumber")]
        pub port_number: PortNumber,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UserLocationInformationN3IWFWithPortNumber {
        pub fn new(
            i_paddress: TransportLayerAddress,
            port_number: PortNumber,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                i_paddress,
                port_number,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "UserLocationInformationN3IWF-without-PortNumber"
    )]
    #[non_exhaustive]
    pub struct UserLocationInformationN3IWFWithoutPortNumber {
        #[rasn(identifier = "iPAddress")]
        pub i_paddress: TransportLayerAddress,
        #[rasn(identifier = "tAI")]
        pub t_ai: Option<TAI>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UserLocationInformationN3IWFWithoutPortNumber {
        pub fn new(
            i_paddress: TransportLayerAddress,
            t_ai: Option<TAI>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                i_paddress,
                t_ai,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UserLocationInformationNR {
        #[rasn(identifier = "nR-CGI")]
        pub n_r_cgi: NRCGI,
        #[rasn(identifier = "tAI")]
        pub t_ai: TAI,
        #[rasn(identifier = "timeStamp")]
        pub time_stamp: Option<TimeStamp>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UserLocationInformationNR {
        pub fn new(
            n_r_cgi: NRCGI,
            t_ai: TAI,
            time_stamp: Option<TimeStamp>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                n_r_cgi,
                t_ai,
                time_stamp,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UserLocationInformationTNGF {
        #[rasn(identifier = "tNAP-ID")]
        pub t_nap_id: TNAPID,
        #[rasn(identifier = "iPAddress")]
        pub i_paddress: TransportLayerAddress,
        #[rasn(identifier = "portNumber")]
        pub port_number: Option<PortNumber>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UserLocationInformationTNGF {
        pub fn new(
            t_nap_id: TNAPID,
            i_paddress: TransportLayerAddress,
            port_number: Option<PortNumber>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_nap_id,
                i_paddress,
                port_number,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UserLocationInformationTWIF {
        #[rasn(identifier = "tWAP-ID")]
        pub t_wap_id: TWAPID,
        #[rasn(identifier = "iPAddress")]
        pub i_paddress: TransportLayerAddress,
        #[rasn(identifier = "portNumber")]
        pub port_number: Option<PortNumber>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UserLocationInformationTWIF {
        pub fn new(
            t_wap_id: TWAPID,
            i_paddress: TransportLayerAddress,
            port_number: Option<PortNumber>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                t_wap_id,
                i_paddress,
                port_number,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "UserLocationInformationW-AGF")]
    pub enum UserLocationInformationWAGF {
        #[rasn(identifier = "globalLine-ID")]
        globalLine_ID(GlobalLineID),
        #[rasn(identifier = "hFCNode-ID")]
        hFCNode_ID(HFCNodeID),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<GlobalLineID> for UserLocationInformationWAGF {
        fn from(value: GlobalLineID) -> Self {
            Self::globalLine_ID(value)
        }
    }
    impl From<HFCNodeID> for UserLocationInformationWAGF {
        fn from(value: HFCNodeID) -> Self {
            Self::hFCNode_ID(value)
        }
    }
    impl From<ProtocolIEField> for UserLocationInformationWAGF {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UserPlaneErrorIndicator {
        #[rasn(identifier = "gTP-U-error-indication-received")]
        gTP_U_error_indication_received = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UserPlaneFailureIndication {
        #[rasn(identifier = "userPlaneFailureType")]
        pub user_plane_failure_type: UserPlaneFailureType,
        #[rasn(identifier = "uL-NGU-UP-TNLInformation")]
        pub u_l_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "dL-NGU-UP-TNLInformation")]
        pub d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UserPlaneFailureIndication {
        pub fn new(
            user_plane_failure_type: UserPlaneFailureType,
            u_l_ngu_up_tnlinformation: UPTransportLayerInformation,
            d_l_ngu_up_tnlinformation: UPTransportLayerInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                user_plane_failure_type,
                u_l_ngu_up_tnlinformation,
                d_l_ngu_up_tnlinformation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UserPlaneFailureIndicationReport {
        #[rasn(identifier = "qos-flows-and-tunnel-to-be-released")]
        qos_flows_and_tunnel_to_be_released = 0,
        #[rasn(identifier = "qoS-flows-to-be-moved")]
        qoS_flows_to_be_moved = 1,
        #[rasn(identifier = "new-transport-address-allocated")]
        new_transport_address_allocated = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum UserPlaneFailureType {
        #[rasn(identifier = "gtp-u-error-indication-received")]
        gtp_u_error_indication_received = 0,
        #[rasn(identifier = "up-path-failure")]
        up_path_failure = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UserPlaneSecurityInformation {
        #[rasn(identifier = "securityResult")]
        pub security_result: SecurityResult,
        #[rasn(identifier = "securityIndication")]
        pub security_indication: SecurityIndication,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl UserPlaneSecurityInformation {
        pub fn new(
            security_result: SecurityResult,
            security_indication: SecurityIndication,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                security_result,
                security_indication,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum VehicleUE {
        authorized = 0,
        #[rasn(identifier = "not-authorized")]
        not_authorized = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "VolumeTimedReport-Item")]
    #[non_exhaustive]
    pub struct VolumeTimedReportItem {
        #[rasn(size("4"), identifier = "startTimeStamp")]
        pub start_time_stamp: OctetString,
        #[rasn(size("4"), identifier = "endTimeStamp")]
        pub end_time_stamp: OctetString,
        #[rasn(value("0..=18446744073709551615"), identifier = "usageCountUL")]
        pub usage_count_ul: u64,
        #[rasn(value("0..=18446744073709551615"), identifier = "usageCountDL")]
        pub usage_count_dl: u64,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl VolumeTimedReportItem {
        pub fn new(
            start_time_stamp: OctetString,
            end_time_stamp: OctetString,
            usage_count_ul: u64,
            usage_count_dl: u64,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                start_time_stamp,
                end_time_stamp,
                usage_count_ul,
                usage_count_dl,
                i_e_extensions,
            }
        }
    }
    #[doc = " V"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=2"))]
    pub struct VolumeTimedReportList(pub SequenceOf<VolumeTimedReportItem>);
    #[doc = " W"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "W-AGF-ID")]
    pub enum WAGFID {
        #[rasn(size("16", extensible), identifier = "w-AGF-ID")]
        w_AGF_ID(BitString),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<BitString> for WAGFID {
        fn from(value: BitString) -> Self {
            Self::w_AGF_ID(value)
        }
    }
    impl From<ProtocolIEField> for WAGFID {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum WLANMeasConfig {
        setup = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct WLANMeasConfigNameItem {
        #[rasn(identifier = "wLANName")]
        pub w_lanname: WLANName,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl WLANMeasConfigNameItem {
        pub fn new(
            w_lanname: WLANName,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                w_lanname,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=4"))]
    pub struct WLANMeasConfigNameList(pub SequenceOf<WLANMeasConfigNameItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum WLANMeasurementConfigurationWlanRssi {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum WLANMeasurementConfigurationWlanRtt {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct WLANMeasurementConfiguration {
        #[rasn(identifier = "wlanMeasConfig")]
        pub wlan_meas_config: WLANMeasConfig,
        #[rasn(identifier = "wlanMeasConfigNameList")]
        pub wlan_meas_config_name_list: Option<WLANMeasConfigNameList>,
        #[rasn(identifier = "wlan-rssi")]
        pub wlan_rssi: Option<WLANMeasurementConfigurationWlanRssi>,
        #[rasn(identifier = "wlan-rtt")]
        pub wlan_rtt: Option<WLANMeasurementConfigurationWlanRtt>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl WLANMeasurementConfiguration {
        pub fn new(
            wlan_meas_config: WLANMeasConfig,
            wlan_meas_config_name_list: Option<WLANMeasConfigNameList>,
            wlan_rssi: Option<WLANMeasurementConfigurationWlanRssi>,
            wlan_rtt: Option<WLANMeasurementConfigurationWlanRtt>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                wlan_meas_config,
                wlan_meas_config_name_list,
                wlan_rssi,
                wlan_rtt,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct WLANName(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "WUS-Assistance-Information")]
    #[non_exhaustive]
    pub struct WUSAssistanceInformation {
        #[rasn(identifier = "pagingProbabilityInformation")]
        pub paging_probability_information: PagingProbabilityInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl WUSAssistanceInformation {
        pub fn new(
            paging_probability_information: PagingProbabilityInformation,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                paging_probability_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct WarningAreaCoordinates(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum WarningAreaList {
        #[rasn(identifier = "eUTRA-CGIListForWarning")]
        eUTRA_CGIListForWarning(EUTRACGIListForWarning),
        #[rasn(identifier = "nR-CGIListForWarning")]
        nR_CGIListForWarning(NRCGIListForWarning),
        tAIListForWarning(TAIListForWarning),
        emergencyAreaIDList(EmergencyAreaIDList),
        #[rasn(identifier = "choice-Extensions")]
        choice_Extensions(ProtocolIEField),
    }
    impl From<EUTRACGIListForWarning> for WarningAreaList {
        fn from(value: EUTRACGIListForWarning) -> Self {
            Self::eUTRA_CGIListForWarning(value)
        }
    }
    impl From<NRCGIListForWarning> for WarningAreaList {
        fn from(value: NRCGIListForWarning) -> Self {
            Self::nR_CGIListForWarning(value)
        }
    }
    impl From<TAIListForWarning> for WarningAreaList {
        fn from(value: TAIListForWarning) -> Self {
            Self::tAIListForWarning(value)
        }
    }
    impl From<EmergencyAreaIDList> for WarningAreaList {
        fn from(value: EmergencyAreaIDList) -> Self {
            Self::emergencyAreaIDList(value)
        }
    }
    impl From<ProtocolIEField> for WarningAreaList {
        fn from(value: ProtocolIEField) -> Self {
            Self::choice_Extensions(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=9600"))]
    pub struct WarningMessageContents(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct WarningSecurityInfo(pub FixedOctetString<50usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct WarningType(pub FixedOctetString<2usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "XnExtTLA-Item")]
    #[non_exhaustive]
    pub struct XnExtTLAItem {
        #[rasn(identifier = "iPsecTLA")]
        pub i_psec_tla: Option<TransportLayerAddress>,
        #[rasn(identifier = "gTP-TLAs")]
        pub g_tp_tlas: Option<XnGTPTLAs>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl XnExtTLAItem {
        pub fn new(
            i_psec_tla: Option<TransportLayerAddress>,
            g_tp_tlas: Option<XnGTPTLAs>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                i_psec_tla,
                g_tp_tlas,
                i_e_extensions,
            }
        }
    }
    #[doc = " X"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct XnExtTLAs(pub SequenceOf<XnExtTLAItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "XnGTP-TLAs")]
    pub struct XnGTPTLAs(pub SequenceOf<TransportLayerAddress>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=2"))]
    pub struct XnTLAs(pub SequenceOf<TransportLayerAddress>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct XnTNLConfigurationInfo {
        #[rasn(identifier = "xnTransportLayerAddresses")]
        pub xn_transport_layer_addresses: XnTLAs,
        #[rasn(identifier = "xnExtendedTransportLayerAddresses")]
        pub xn_extended_transport_layer_addresses: Option<XnExtTLAs>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ProtocolExtensionContainer>,
    }
    impl XnTNLConfigurationInfo {
        pub fn new(
            xn_transport_layer_addresses: XnTLAs,
            xn_extended_transport_layer_addresses: Option<XnExtTLAs>,
            i_e_extensions: Option<ProtocolExtensionContainer>,
        ) -> Self {
            Self {
                xn_transport_layer_addresses,
                xn_extended_transport_layer_addresses,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum XrDeviceWith2Rx {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod ngap_pdu_contents {
    extern crate alloc;
    use super::ngap_common_data_types::{Criticality, Presence, PrivateIEID, ProtocolIEID};
    use super::ngap_constants::{
        ID_A2_X_PC5_QO_S_PARAMETERS, ID_ADDITIONAL_ULI,
        ID_AERIAL_UE_FLIGHT_INFORMATION_ONGOING_REPORTING_FAILED,
        ID_AERIAL_UESUBSCRIPTION_INFORMATION, ID_AIO_T_CORRELATION_IDENTIFIER, ID_AIO_T_SUPPORT,
        ID_AIOTFIDENTIFIER, ID_AIOTFNAME, ID_AIOTSESSION_RELEASE_COMMAND_TRANSFER,
        ID_AIOTSESSION_RELEASE_COMPLETE_TRANSFER, ID_AIOTSESSION_RELEASE_REQUEST_TRANSFER,
        ID_ALLOWED_NSSAI, ID_AMF_TNLASSOCIATION_FAILED_TO_SETUP_LIST,
        ID_AMF_TNLASSOCIATION_SETUP_LIST, ID_AMF_TNLASSOCIATION_TO_ADD_LIST,
        ID_AMF_TNLASSOCIATION_TO_REMOVE_LIST, ID_AMF_TNLASSOCIATION_TO_UPDATE_LIST,
        ID_AMF_UE_NGAP_ID, ID_AMF_UE_NGAP_ID2, ID_AMFNAME, ID_AMFOVERLOAD_RESPONSE, ID_AMFSET_ID,
        ID_AMFTRAFFIC_LOAD_REDUCTION_INDICATION, ID_ASSISTANCE_DATA_FOR_PAGING,
        ID_ASSOCIATED_SESSION_ID, ID_AUN3_DEVICE_ACCESS_INFO, ID_AUTHENTICATED_INDICATION,
        ID_BROADCAST_CANCELLED_AREA_LIST, ID_BROADCAST_COMPLETED_AREA_LIST,
        ID_BROADCAST_TRANSPORT_FAILURE_TRANSFER, ID_BROADCAST_TRANSPORT_REQUEST_TRANSFER,
        ID_BROADCAST_TRANSPORT_RESPONSE_TRANSFER, ID_CANCEL_ALL_WARNING_MESSAGES, ID_CAUSE,
        ID_CELL_IDLIST_FOR_RESTART, ID_CEMODE_BRESTRICTED, ID_CEMODE_BSUPPORT_INDICATOR,
        ID_CNASSISTED_RANTUNING, ID_COMMAND_FAILURE_TRANSFER, ID_COMMAND_REQUEST_TRANSFER,
        ID_COMMAND_RESPONSE_TRANSFER, ID_CONCURRENT_WARNING_MESSAGE_IND,
        ID_CORE_NETWORK_ASSISTANCE_INFORMATION_FOR_INACTIVE, ID_CRITICALITY_DIAGNOSTICS,
        ID_DATA_CODING_SCHEME, ID_DEFAULT_PAGING_DRX, ID_DIRECT_FORWARDING_PATH_AVAILABILITY,
        ID_DL_CP_SECURITY_INFORMATION, ID_DL_SIGNALLING,
        ID_EARLY_STATUS_TRANSFER_TRANSPARENT_CONTAINER, ID_EDT_SESSION,
        ID_EMERGENCY_AREA_IDLIST_FOR_RESTART, ID_EMERGENCY_FALLBACK_INDICATOR, ID_END_INDICATION,
        ID_ENDC_SONCONFIGURATION_TRANSFER_DL, ID_ENDC_SONCONFIGURATION_TRANSFER_UL,
        ID_ENHANCED_COVERAGE_RESTRICTION, ID_ERED_CAP_INDICATION, ID_EUTRA_CGI,
        ID_EUTRA_PAGINGE_DRXINFORMATION, ID_EXTENDED_AMFNAME, ID_EXTENDED_CONNECTED_TIME,
        ID_EXTENDED_OLD_AMF, ID_EXTENDED_RANNODE_NAME, ID_FIVE_G_PRO_SE_AUTHORIZED,
        ID_FIVE_G_PRO_SE_PC5_QO_SPARAMETERS, ID_FIVE_G_PRO_SE_UEPC5_AGGREGATE_MAXIMUM_BIT_RATE,
        ID_FIVE_G_S_TMSI, ID_FIVE_GCACTION, ID_GLOBAL_RANNODE_ID, ID_GUAMI, ID_GUAMILIST,
        ID_GUAMITYPE, ID_GW_CONTEXT_RELEASE_INDICATION, ID_HANDOVER_FLAG, ID_HANDOVER_TYPE,
        ID_IAB_AUTHORIZED, ID_IAB_SUPPORTED, ID_IABNODE_INDICATION, ID_IMSVOICE_SUPPORT_INDICATOR,
        ID_INDEX_TO_RFSP, ID_INFO_ON_RECOMMENDED_CELLS_AND_RANNODES_FOR_PAGING,
        ID_INTERSYSTEM_SONCONFIGURATION_TRANSFER_DL, ID_INTERSYSTEM_SONCONFIGURATION_TRANSFER_UL,
        ID_INVENTORY_FAILURE_TRANSFER, ID_INVENTORY_REPORT_TRANSFER, ID_INVENTORY_REQUEST_TRANSFER,
        ID_INVENTORY_RESPONSE_TRANSFER, ID_LOCATION_REPORTING_REQUEST_TYPE,
        ID_LPWUSDISABLE_INDICATION, ID_LPWUSPSASSISTANCE_INFORMATION,
        ID_LTE_A2_X_SERVICES_AUTHORIZED, ID_LTE_A2_X_UE_PC5_AGGREGATE_MAXIMUM_BIT_RATE,
        ID_LTEM_INDICATION, ID_LTEUESIDELINK_AGGREGATE_MAXIMUM_BITRATE,
        ID_LTEV2_XSERVICES_AUTHORIZED, ID_MANAGEMENT_BASED_MDTPLMNLIST,
        ID_MANAGEMENT_BASED_MDTPLMNMODIFICATION_LIST, ID_MASKED_IMEISV, ID_MBS_AREA_SESSION_ID,
        ID_MBS_DISTRIBUTION_RELEASE_REQUEST_TRANSFER, ID_MBS_DISTRIBUTION_SETUP_REQUEST_TRANSFER,
        ID_MBS_DISTRIBUTION_SETUP_RESPONSE_TRANSFER,
        ID_MBS_DISTRIBUTION_SETUP_UNSUCCESSFUL_TRANSFER, ID_MBS_SERVICE_AREA, ID_MBS_SESSION_ID,
        ID_MBSSESSION_MODIFICATION_FAILURE_TRANSFER, ID_MBSSESSION_MODIFICATION_REQUEST_TRANSFER,
        ID_MBSSESSION_MODIFICATION_RESPONSE_TRANSFER, ID_MBSSESSION_RELEASE_RESPONSE_TRANSFER,
        ID_MBSSESSION_SETUP_FAILURE_TRANSFER, ID_MBSSESSION_SETUP_REQUEST_TRANSFER,
        ID_MBSSESSION_SETUP_RESPONSE_TRANSFER, ID_MESSAGE_IDENTIFIER, ID_MOBILE_IAB_AUTHORIZED,
        ID_MOBILE_IAB_SUPPORTED, ID_MOBILE_IABNODE_INDICATION, ID_MOBILITY_RESTRICTION_LIST,
        ID_MULTICAST_GROUP_PAGING_AREA_LIST, ID_MULTICAST_SESSION_ACTIVATION_REQUEST_TRANSFER,
        ID_MULTICAST_SESSION_DEACTIVATION_REQUEST_TRANSFER,
        ID_MULTICAST_SESSION_UPDATE_REQUEST_TRANSFER, ID_NAS_PDU, ID_NASC,
        ID_NASSECURITY_PARAMETERS_FROM_NGRAN, ID_NB_IO_T_DEFAULT_PAGING_DRX, ID_NB_IO_T_PAGING_DRX,
        ID_NB_IO_T_PAGING_E_DRXINFO, ID_NB_IO_T_UEPRIORITY,
        ID_NETWORK_CONTROLLED_REPEATER_AUTHORIZED, ID_NEW_AMF_UE_NGAP_ID, ID_NEW_GUAMI,
        ID_NEW_SECURITY_CONTEXT_IND, ID_NGAP_MESSAGE, ID_NGRAN_CGI,
        ID_NGRAN_TNLASSOCIATION_TO_REMOVE_LIST, ID_NGRANTRACE_ID, ID_NO_PDUSESSION_INDICATION,
        ID_NOTIFY_SOURCE_NGRANNODE, ID_NPN_ACCESS_INFORMATION, ID_NR_A2_X_SERVICES_AUTHORIZED,
        ID_NR_A2_X_UE_PC5_AGGREGATE_MAXIMUM_BIT_RATE, ID_NR_PAGINGE_DRXINFORMATION, ID_NRPPA_PDU,
        ID_NRUESIDELINK_AGGREGATE_MAXIMUM_BITRATE, ID_NRV2_XSERVICES_AUTHORIZED,
        ID_NUMBER_OF_BROADCASTS_REQUESTED, ID_OLD_AMF, ID_OVERLOAD_START_NSSAILIST,
        ID_PAGING_ASSIS_DATAFOR_CECAPAB_UE, ID_PAGING_CAUSE, ID_PAGING_DRX, ID_PAGING_ORIGIN,
        ID_PAGING_POLICY_DIFFERENTIATION, ID_PAGING_PRIORITY, ID_PARTIALLY_ALLOWED_NSSAI,
        ID_PC5_QO_SPARAMETERS, ID_PDUSESSION_LIST_MTCOMM_HREQ,
        ID_PDUSESSION_RESOURCE_ADMITTED_LIST, ID_PDUSESSION_RESOURCE_FAILED_TO_MODIFY_LIST_MOD_CFM,
        ID_PDUSESSION_RESOURCE_FAILED_TO_MODIFY_LIST_MOD_RES,
        ID_PDUSESSION_RESOURCE_FAILED_TO_RESUME_LIST_RESREQ,
        ID_PDUSESSION_RESOURCE_FAILED_TO_RESUME_LIST_RESRES,
        ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_CXT_FAIL,
        ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_CXT_RES,
        ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_HOACK,
        ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_PSREQ,
        ID_PDUSESSION_RESOURCE_FAILED_TO_SETUP_LIST_SURES, ID_PDUSESSION_RESOURCE_HANDOVER_LIST,
        ID_PDUSESSION_RESOURCE_LIST_CXT_REL_CPL, ID_PDUSESSION_RESOURCE_LIST_CXT_REL_REQ,
        ID_PDUSESSION_RESOURCE_LIST_HORQD, ID_PDUSESSION_RESOURCE_MODIFY_LIST_MOD_CFM,
        ID_PDUSESSION_RESOURCE_MODIFY_LIST_MOD_IND, ID_PDUSESSION_RESOURCE_MODIFY_LIST_MOD_REQ,
        ID_PDUSESSION_RESOURCE_MODIFY_LIST_MOD_RES, ID_PDUSESSION_RESOURCE_NOTIFY_LIST,
        ID_PDUSESSION_RESOURCE_RELEASED_LIST_NOT, ID_PDUSESSION_RESOURCE_RELEASED_LIST_PSACK,
        ID_PDUSESSION_RESOURCE_RELEASED_LIST_PSFAIL, ID_PDUSESSION_RESOURCE_RELEASED_LIST_REL_RES,
        ID_PDUSESSION_RESOURCE_RESUME_LIST_RESREQ, ID_PDUSESSION_RESOURCE_RESUME_LIST_RESRES,
        ID_PDUSESSION_RESOURCE_SECONDARY_RATUSAGE_LIST, ID_PDUSESSION_RESOURCE_SETUP_LIST_CXT_REQ,
        ID_PDUSESSION_RESOURCE_SETUP_LIST_CXT_RES, ID_PDUSESSION_RESOURCE_SETUP_LIST_HOREQ,
        ID_PDUSESSION_RESOURCE_SETUP_LIST_SUREQ, ID_PDUSESSION_RESOURCE_SETUP_LIST_SURES,
        ID_PDUSESSION_RESOURCE_SUSPEND_LIST_SUSREQ, ID_PDUSESSION_RESOURCE_SWITCHED_LIST,
        ID_PDUSESSION_RESOURCE_TO_BE_SWITCHED_DLLIST, ID_PDUSESSION_RESOURCE_TO_RELEASE_LIST_HOCMD,
        ID_PDUSESSION_RESOURCE_TO_RELEASE_LIST_REL_CMD, ID_PEIPSASSISTANCE_INFORMATION,
        ID_PLMNSUPPORT_LIST, ID_PRIVACY_INDICATOR, ID_PWSFAILED_CELL_IDLIST, ID_QMCCONFIG_INFO,
        ID_QMCDEACTIVATION, ID_RAN_AIOT_DEVICE_NGAP_ID, ID_RAN_TSSREQUEST_TYPE, ID_RAN_TSSSCOPE,
        ID_RAN_UE_NGAP_ID, ID_RANNODE_NAME, ID_RANPAGING_PRIORITY,
        ID_RANSTATUS_TRANSFER_TRANSPARENT_CONTAINER, ID_RANTIMING_SYNCHRONISATION_STATUS_INFO,
        ID_RED_CAP_INDICATION, ID_REDIRECTION_VOICE_FALLBACK, ID_RELATIVE_AMFCAPACITY,
        ID_REPETITION_PERIOD, ID_REQUESTED_NSSAI, ID_RESET_TYPE,
        ID_RGLEVEL_WIRELINE_ACCESS_CHARACTERISTICS, ID_RIMINFORMATION_TRANSFER, ID_ROUTING_ID,
        ID_RRC_RESUME_CAUSE, ID_RRCESTABLISHMENT_CAUSE, ID_RRCINACTIVE_TRANSITION_REPORT_REQUEST,
        ID_RRCSTATE, ID_S_NSSAI, ID_SECURITY_CONTEXT, ID_SECURITY_KEY, ID_SELECTED_NID,
        ID_SELECTED_PLMNIDENTITY, ID_SERIAL_NUMBER, ID_SERVED_GUAMILIST, ID_SLICE_SUPPORT_LIST,
        ID_SLPOSITIONING_RANGING_SERVICE_INFO, ID_SONCONFIGURATION_TRANSFER_DL,
        ID_SONCONFIGURATION_TRANSFER_UL, ID_SOURCE_AMF_GUAMI, ID_SOURCE_AMF_UE_NGAP_ID,
        ID_SOURCE_TO_TARGET_AMFINFORMATION_REROUTE, ID_SOURCE_TO_TARGET_TRANSPARENT_CONTAINER,
        ID_SRVCCOPERATION_POSSIBLE, ID_SUPPORTED_TALIST, ID_SUSPEND_REQUEST_INDICATION,
        ID_SUSPEND_RESPONSE_INDICATION, ID_TAI, ID_TAILIST_FOR_PAGING, ID_TAILIST_FOR_RESTART,
        ID_TARGET_ID, ID_TARGET_NSSAIINFORMATION, ID_TARGET_RAN_NODE_ID,
        ID_TARGET_TO_SOURCE_TRANSPARENT_CONTAINER,
        ID_TARGETTO_SOURCE_FAILURE_TRANSPARENT_CONTAINER, ID_TIME_SYNC_ASSISTANCE_INFO,
        ID_TIME_TO_WAIT, ID_TNGFIDENTITY_INFORMATION, ID_TRACE_ACTIVATION,
        ID_TRACE_COLLECTION_ENTITY_IPADDRESS, ID_TRACE_COLLECTION_ENTITY_URI,
        ID_TWIFIDENTITY_INFORMATION, ID_UE_ASSOCIATED_LOGICAL_NG_CONNECTION_LIST,
        ID_UE_DIFFERENTIATION_INFO, ID_UE_NGAP_IDS, ID_UE_UP_CIO_T_SUPPORT,
        ID_UEAGGREGATE_MAXIMUM_BIT_RATE, ID_UECAPABILITY_INFO_REQUEST, ID_UECONTEXT_REQUEST,
        ID_UEPAGING_IDENTITY, ID_UEPRESENCE_IN_AREA_OF_INTEREST_LIST, ID_UERADIO_CAPABILITY,
        ID_UERADIO_CAPABILITY_EUTRA_FORMAT, ID_UERADIO_CAPABILITY_FOR_PAGING,
        ID_UERADIO_CAPABILITY_ID, ID_UERETENTION_INFORMATION, ID_UESECURITY_CAPABILITIES,
        ID_UESLICE_MAXIMUM_BIT_RATE_LIST, ID_UL_CP_SECURITY_INFORMATION, ID_UNAVAILABLE_GUAMILIST,
        ID_USER_LOCATION_INFORMATION, ID_W_AGFIDENTITY_INFORMATION, ID_WARNING_AREA_COORDINATES,
        ID_WARNING_AREA_LIST, ID_WARNING_MESSAGE_CONTENTS, ID_WARNING_SECURITY_INFO,
        ID_WARNING_TYPE, ID_WUS_ASSISTANCE_INFORMATION, ID_XR_DEVICE_WITH2_RX,
    };
    use super::ngap_containers::*;
    use super::ngap_ies::*;
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " A-IoT Session Release Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AIOT SESSION RELEASE COMMAND"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AIOTSessionReleaseCommand {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AIOTSessionReleaseCommand {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AIOT SESSION RELEASE COMPLETE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AIOTSessionReleaseComplete {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AIOTSessionReleaseComplete {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " A-IoT Session Release Request Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AIOT SESSION RELEASE REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AIOTSessionReleaseRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AIOTSessionReleaseRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AMF CP Relocation Indication"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AMFCPRelocationIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AMFCPRelocationIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AMF Configuration Update Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AMF CONFIGURATION UPDATE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AMFConfigurationUpdate {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AMFConfigurationUpdate {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AMF CONFIGURATION UPDATE ACKNOWLEDGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AMFConfigurationUpdateAcknowledge {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AMFConfigurationUpdateAcknowledge {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AMF CONFIGURATION UPDATE FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AMFConfigurationUpdateFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AMFConfigurationUpdateFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AMF Status Indication Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " AMF STATUS INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AMFStatusIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl AMFStatusIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(
        enumerated,
        identifier = "Aerial-UE-FlightInformationOngoingReporting-failed"
    )]
    #[non_exhaustive]
    pub enum AerialUEFlightInformationOngoingReportingFailed {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION MODIFICATION  FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionModificationFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionModificationFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Broadcast Session Modification Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION MODIFICATION REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionModificationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionModificationRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION MODIFICATION RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionModificationResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionModificationResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Broadcast Session Release Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION RELEASE REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionReleaseRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionReleaseRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Broadcast Session Release Required Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION RELEASE REQUIRED"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionReleaseRequired {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionReleaseRequired {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION RELEASE RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionReleaseResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionReleaseResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION SETUP FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionSetupFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionSetupFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MBS SESSION MANAGEMENT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Broadcast Session Setup Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION SETUP REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionSetupRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionSetupRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION SETUP RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionSetupResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionSetupResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION TRANSPORT FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionTransportFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionTransportFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Broadcast Session Transport Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION TRANSPORT REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionTransportRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionTransportRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " BROADCAST SESSION TRANSPORT RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BroadcastSessionTransportResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl BroadcastSessionTransportResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " CELL TRAFFIC TRACE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CellTrafficTrace {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl CellTrafficTrace {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " COMMAND FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CommandFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl CommandFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Command Request Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " COMMAND REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CommandRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl CommandRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " COMMAND RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CommandResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl CommandResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Connection Establishment Indication"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ConnectionEstablishmentIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl ConnectionEstablishmentIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DEACTIVATE TRACE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DeactivateTrace {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DeactivateTrace {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Distribution Release Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DISTRIBUTION RELEASE REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DistributionReleaseRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DistributionReleaseRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DISTRIBUTION RELEASE RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DistributionReleaseResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DistributionReleaseResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DISTRIBUTION SETUP FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DistributionSetupFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DistributionSetupFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Distribution Setup Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DISTRIBUTION SETUP REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DistributionSetupRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DistributionSetupRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DISTRIBUTION SETUP RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DistributionSetupResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DistributionSetupResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DOWNLINK NAS TRANSPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DownlinkNASTransport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DownlinkNASTransport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DOWNLINK NON UE ASSOCIATED NRPPA TRANSPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DownlinkNonUEAssociatedNRPPaTransport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DownlinkNonUEAssociatedNRPPaTransport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DOWNLINK RAN CONFIGURATION TRANSFER"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DownlinkRANConfigurationTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DownlinkRANConfigurationTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DOWNLINK RAN EARLY STATUS TRANSFER ELEMENTARY PROCEDURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Downlink RAN Early Status Transfer"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DownlinkRANEarlyStatusTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DownlinkRANEarlyStatusTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Downlink RAN Status Transfer Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DOWNLINK RAN STATUS TRANSFER"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DownlinkRANStatusTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DownlinkRANStatusTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DOWNLINK RIM INFORMATION TRANSFER"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DownlinkRIMInformationTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DownlinkRIMInformationTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NRPPA TRANSPORT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DOWNLINK UE ASSOCIATED NRPPA TRANSPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DownlinkUEAssociatedNRPPaTransport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl DownlinkUEAssociatedNRPPaTransport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Error Indication Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " ERROR INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ErrorIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl ErrorIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Handover Cancellation Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER CANCEL"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverCancel {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverCancel {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER CANCEL ACKNOWLEDGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverCancelAcknowledge {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverCancelAcknowledge {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER COMMAND"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverCommand {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverCommand {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Handover Notification Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER NOTIFY"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverNotify {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverNotify {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER PREPARATION FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverPreparationFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverPreparationFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Handover Resource Allocation Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER REQUEST ACKNOWLEDGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverRequestAcknowledge {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverRequestAcknowledge {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE MOBILITY MANAGEMENT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Handover Preparation Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER REQUIRED"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverRequired {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverRequired {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER SUCCESS ELEMENTARY PROCEDURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " HANDOVER SUCCESS"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HandoverSuccess {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl HandoverSuccess {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INITIAL CONTEXT SETUP FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InitialContextSetupFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InitialContextSetupFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT MANAGEMENT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Initial Context Setup Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INITIAL CONTEXT SETUP REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InitialContextSetupRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InitialContextSetupRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INITIAL CONTEXT SETUP RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InitialContextSetupResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InitialContextSetupResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NAS TRANSPORT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INITIAL UE MESSAGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InitialUEMessage {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InitialUEMessage {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INVENTORY FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InventoryFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InventoryFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = " Inventory Report procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INVENTORY REPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InventoryReport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InventoryReport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " A-IoT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Inventory Request Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INVENTORY REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InventoryRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InventoryRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INVENTORY RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InventoryResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl InventoryResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " LOCATION REPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LocationReport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl LocationReport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " LOCATION REPORTING ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " LOCATION REPORTING CONTROL"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LocationReportingControl {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl LocationReportingControl {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " LOCATION REPORTING FAILURE INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct LocationReportingFailureIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl LocationReportingFailureIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MT COMMUNICATION HANDLING FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MTCommunicationHandlingFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MTCommunicationHandlingFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MT Communication Handling Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MT COMMUNICATION HANDLING REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MTCommunicationHandlingRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MTCommunicationHandlingRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MT COMMUNICATION HANDLING RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MTCommunicationHandlingResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MTCommunicationHandlingResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST GROUP PAGING ELEMENTARY PROCEDURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST GROUP PAGING"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastGroupPaging {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastGroupPaging {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST SESSION ACTIVATION FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionActivationFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionActivationFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Multicast Session Activation Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST SESSION ACTIVATION REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionActivationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionActivationRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST SESSION ACTIVATION RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionActivationResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionActivationResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Multicast Session Deactivation Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST SESSION DEACTIVATION REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionDeactivationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionDeactivationRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST SESSION DEACTIVATION RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionDeactivationResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionDeactivationResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST SESSION UPDATE FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionUpdateFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionUpdateFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Multicast Session Update Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST SESSION UPDATE REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionUpdateRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionUpdateRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " MULTICAST SESSION UPDATE RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MulticastSessionUpdateResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl MulticastSessionUpdateResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NAS NON DELIVERY INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NASNonDeliveryIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NASNonDeliveryIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG REMOVAL FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGRemovalFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NGRemovalFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INTERFACE MANAGEMENT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG Removal Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG REMOVAL REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGRemovalRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NGRemovalRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG REMOVAL RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGRemovalResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NGRemovalResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG Reset Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG RESET"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGReset {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NGReset {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG RESET ACKNOWLEDGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGResetAcknowledge {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NGResetAcknowledge {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG SETUP FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGSetupFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NGSetupFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG Setup Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG SETUP REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGSetupRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NGSetupRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " NG SETUP RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NGSetupResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl NGSetupResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " OVERLOAD START"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct OverloadStart {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl OverloadStart {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " OVERLOAD STOP"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct OverloadStop {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl OverloadStop {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE MODIFY CONFIRM"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyConfirm {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceModifyConfirm {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU Session Resource Modify Indication Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE MODIFY INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceModifyIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU Session Resource Modify Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE MODIFY REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceModifyRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE MODIFY RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceModifyResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceModifyResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU Session Resource Notify Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE NOTIFY"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceNotify {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceNotify {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU Session Resource Release Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE RELEASE COMMAND"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceReleaseCommand {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceReleaseCommand {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE RELEASE RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceReleaseResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceReleaseResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION MANAGEMENT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU Session Resource Setup Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE SETUP REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceSetupRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PDU SESSION RESOURCE SETUP RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PDUSessionResourceSetupResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PDUSessionResourceSetupResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PWS Cancel Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PWS CANCEL REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PWSCancelRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PWSCancelRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PWS CANCEL RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PWSCancelResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PWSCancelResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PWS Failure Indication Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PWS FAILURE INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PWSFailureIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PWSFailureIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PWS Restart Indication Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PWS RESTART INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PWSRestartIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PWSRestartIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PAGING ELEMENTARY PROCEDURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PAGING"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct Paging {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl Paging {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Path Switch Request Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PATH SWITCH REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PathSwitchRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PathSwitchRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PATH SWITCH REQUEST ACKNOWLEDGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PathSwitchRequestAcknowledge {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PathSwitchRequestAcknowledge {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PATH SWITCH REQUEST FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PathSwitchRequestFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl PathSwitchRequestFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPrivateMessagePrivateIEs {
        pub id: PrivateIEID,
        pub criticality: Criticality,
        pub value: Any,
    }
    impl AnonymousPrivateMessagePrivateIEs {
        pub fn new(id: PrivateIEID, criticality: Criticality, value: Any) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PrivateMessagePrivateIEs(pub SequenceOf<AnonymousPrivateMessagePrivateIEs>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PRIVATE MESSAGE ELEMENTARY PROCEDURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PRIVATE MESSAGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PrivateMessage {
        #[rasn(identifier = "privateIEs")]
        pub private_ies: PrivateMessagePrivateIEs,
    }
    impl PrivateMessage {
        pub fn new(private_ies: PrivateMessagePrivateIEs) -> Self {
            Self { private_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RAN CP Relocation Indication"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RANCPRelocationIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl RANCPRelocationIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RAN Configuration Update Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RAN CONFIGURATION UPDATE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RANConfigurationUpdate {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl RANConfigurationUpdate {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RAN CONFIGURATION UPDATE ACKNOWLEDGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RANConfigurationUpdateAcknowledge {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl RANConfigurationUpdateAcknowledge {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RAN CONFIGURATION UPDATE FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RANConfigurationUpdateFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl RANConfigurationUpdateFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = " RAN Paging Request procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RAN PAGING REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RANPagingRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl RANPagingRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RRC INACTIVE TRANSITION REPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RRCInactiveTransitionReport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl RRCInactiveTransitionReport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " REROUTE NAS REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RerouteNASRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl RerouteNASRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Retrieve UE Information"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RetrieveUEInformation {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl RetrieveUEInformation {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DATA USAGE REPORTING ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " SECONDARY RAT DATA USAGE REPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SecondaryRATDataUsageReport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl SecondaryRATDataUsageReport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " TIMING SYNCHRONISATION STATUS FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TimingSynchronisationStatusFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl TimingSynchronisationStatusFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Timing Synchronisation Status Reporting Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " TIMING SYNCHRONISATION STATUS REPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TimingSynchronisationStatusReport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl TimingSynchronisationStatusReport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " TIMING SYNCHRONISATION STATUS REPORTING ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Timing Synchronisation Status Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " TIMING SYNCHRONISATION STATUS REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TimingSynchronisationStatusRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl TimingSynchronisationStatusRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " TIMING SYNCHRONISATION STATUS RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TimingSynchronisationStatusResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl TimingSynchronisationStatusResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " TRACE FAILURE INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TraceFailureIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl TraceFailureIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " TRACE ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " TRACE START"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TraceStart {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl TraceStart {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT MODIFICATION FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextModificationFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextModificationFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE Context Modification Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT MODIFICATION REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextModificationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextModificationRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT MODIFICATION RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextModificationResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextModificationResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE Context Release Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT RELEASE COMMAND"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextReleaseCommand {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextReleaseCommand {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT RELEASE COMPLETE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextReleaseComplete {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextReleaseComplete {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE Context Release Request Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT RELEASE REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextReleaseRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextReleaseRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT RESUME FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextResumeFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextResumeFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE Context Resume Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT RESUME REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextResumeRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextResumeRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT RESUME RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextResumeResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextResumeResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT SUSPEND FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextSuspendFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextSuspendFailure {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE Context Suspend Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT SUSPEND REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextSuspendRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextSuspendRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE CONTEXT SUSPEND RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEContextSuspendResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEContextSuspendResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = " UE Information Transfer"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEInformationTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UEInformationTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE Radio Capability Check Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE RADIO CAPABILITY CHECK REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UERadioCapabilityCheckRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UERadioCapabilityCheckRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE RADIO CAPABILITY CHECK RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UERadioCapabilityCheckResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UERadioCapabilityCheckResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE RADIO CAPABILITY ID MAPPING ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE RADIO CAPABILITY ID MAPPING REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UERadioCapabilityIDMappingRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UERadioCapabilityIDMappingRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE RADIO CAPABILITY ID MAPPING RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UERadioCapabilityIDMappingResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UERadioCapabilityIDMappingResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE RADIO CAPABILITY MANAGEMENT ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE RADIO CAPABILITY INFO INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UERadioCapabilityInfoIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UERadioCapabilityInfoIndication {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE TNLA BINDING ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE TNLA BINDING RELEASE REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UETNLABindingReleaseRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UETNLABindingReleaseRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UPLINK NAS TRANSPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UplinkNASTransport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UplinkNASTransport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UPLINK NON UE ASSOCIATED NRPPA TRANSPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UplinkNonUEAssociatedNRPPaTransport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UplinkNonUEAssociatedNRPPaTransport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " CONFIGURATION TRANSFER ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UPLINK RAN CONFIGURATION TRANSFER"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UplinkRANConfigurationTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UplinkRANConfigurationTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UPLINK RAN EARLY STATUS TRANSFER ELEMENTARY PROCEDURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Uplink RAN Early Status Transfer"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UplinkRANEarlyStatusTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UplinkRANEarlyStatusTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Uplink RAN Status Transfer Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UPLINK RAN STATUS TRANSFER"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UplinkRANStatusTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UplinkRANStatusTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RIM INFORMATION TRANSFER ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UPLINK RIM INFORMATION TRANSFER"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UplinkRIMInformationTransfer {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UplinkRIMInformationTransfer {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UPLINK UE ASSOCIATED NRPPA TRANSPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UplinkUEAssociatedNRPPaTransport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl UplinkUEAssociatedNRPPaTransport {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " WARNING MESSAGE TRANSMISSION ELEMENTARY PROCEDURES"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Write-Replace Warning Elementary Procedure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " WRITE-REPLACE WARNING REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct WriteReplaceWarningRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl WriteReplaceWarningRequest {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " WRITE-REPLACE WARNING RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct WriteReplaceWarningResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ProtocolIEContainer,
    }
    impl WriteReplaceWarningResponse {
        pub fn new(protocol_ies: ProtocolIEContainer) -> Self {
            Self { protocol_ies }
        }
    }
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod ngap_pdu_descriptions {
    extern crate alloc;
    use super::ngap_common_data_types::{Criticality, ProcedureCode};
    use super::ngap_constants::{
        ID_AIOTSESSION_RELEASE, ID_AIOTSESSION_RELEASE_REQUEST, ID_AMFCONFIGURATION_UPDATE,
        ID_AMFCPRELOCATION_INDICATION, ID_AMFSTATUS_INDICATION, ID_BROADCAST_SESSION_MODIFICATION,
        ID_BROADCAST_SESSION_RELEASE, ID_BROADCAST_SESSION_RELEASE_REQUIRED,
        ID_BROADCAST_SESSION_SETUP, ID_BROADCAST_SESSION_TRANSPORT, ID_CELL_TRAFFIC_TRACE,
        ID_COMMAND_REQUEST, ID_CONNECTION_ESTABLISHMENT_INDICATION, ID_DEACTIVATE_TRACE,
        ID_DISTRIBUTION_RELEASE, ID_DISTRIBUTION_SETUP, ID_DOWNLINK_NASTRANSPORT,
        ID_DOWNLINK_NON_UEASSOCIATED_NRPPA_TRANSPORT, ID_DOWNLINK_RANCONFIGURATION_TRANSFER,
        ID_DOWNLINK_RANEARLY_STATUS_TRANSFER, ID_DOWNLINK_RANSTATUS_TRANSFER,
        ID_DOWNLINK_RIMINFORMATION_TRANSFER, ID_DOWNLINK_UEASSOCIATED_NRPPA_TRANSPORT,
        ID_ERROR_INDICATION, ID_HANDOVER_CANCEL, ID_HANDOVER_NOTIFICATION, ID_HANDOVER_PREPARATION,
        ID_HANDOVER_RESOURCE_ALLOCATION, ID_HANDOVER_SUCCESS, ID_INITIAL_CONTEXT_SETUP,
        ID_INITIAL_UEMESSAGE, ID_INVENTORY_REPORT, ID_INVENTORY_REQUEST, ID_LOCATION_REPORT,
        ID_LOCATION_REPORTING_CONTROL, ID_LOCATION_REPORTING_FAILURE_INDICATION,
        ID_MTCOMMUNICATION_HANDLING, ID_MULTICAST_GROUP_PAGING, ID_MULTICAST_SESSION_ACTIVATION,
        ID_MULTICAST_SESSION_DEACTIVATION, ID_MULTICAST_SESSION_UPDATE,
        ID_NASNON_DELIVERY_INDICATION, ID_NGREMOVAL, ID_NGRESET, ID_NGSETUP, ID_OVERLOAD_START,
        ID_OVERLOAD_STOP, ID_PAGING, ID_PATH_SWITCH_REQUEST, ID_PDUSESSION_RESOURCE_MODIFY,
        ID_PDUSESSION_RESOURCE_MODIFY_INDICATION, ID_PDUSESSION_RESOURCE_NOTIFY,
        ID_PDUSESSION_RESOURCE_RELEASE, ID_PDUSESSION_RESOURCE_SETUP, ID_PRIVATE_MESSAGE,
        ID_PWSCANCEL, ID_PWSFAILURE_INDICATION, ID_PWSRESTART_INDICATION,
        ID_RANCONFIGURATION_UPDATE, ID_RANCPRELOCATION_INDICATION, ID_RANPAGING_REQUEST,
        ID_REROUTE_NASREQUEST, ID_RETRIEVE_UEINFORMATION, ID_RRCINACTIVE_TRANSITION_REPORT,
        ID_SECONDARY_RATDATA_USAGE_REPORT, ID_TIMING_SYNCHRONISATION_STATUS,
        ID_TIMING_SYNCHRONISATION_STATUS_REPORT, ID_TRACE_FAILURE_INDICATION, ID_TRACE_START,
        ID_UECONTEXT_MODIFICATION, ID_UECONTEXT_RELEASE, ID_UECONTEXT_RELEASE_REQUEST,
        ID_UECONTEXT_RESUME, ID_UECONTEXT_SUSPEND, ID_UEINFORMATION_TRANSFER,
        ID_UERADIO_CAPABILITY_CHECK, ID_UERADIO_CAPABILITY_IDMAPPING,
        ID_UERADIO_CAPABILITY_INFO_INDICATION, ID_UETNLABINDING_RELEASE, ID_UPLINK_NASTRANSPORT,
        ID_UPLINK_NON_UEASSOCIATED_NRPPA_TRANSPORT, ID_UPLINK_RANCONFIGURATION_TRANSFER,
        ID_UPLINK_RANEARLY_STATUS_TRANSFER, ID_UPLINK_RANSTATUS_TRANSFER,
        ID_UPLINK_RIMINFORMATION_TRANSFER, ID_UPLINK_UEASSOCIATED_NRPPA_TRANSPORT,
        ID_WRITE_REPLACE_WARNING,
    };
    use super::ngap_pdu_contents::{
        AIOTSessionReleaseCommand, AIOTSessionReleaseComplete, AIOTSessionReleaseRequest,
        AMFCPRelocationIndication, AMFConfigurationUpdate, AMFConfigurationUpdateAcknowledge,
        AMFConfigurationUpdateFailure, AMFStatusIndication, BroadcastSessionModificationFailure,
        BroadcastSessionModificationRequest, BroadcastSessionModificationResponse,
        BroadcastSessionReleaseRequest, BroadcastSessionReleaseRequired,
        BroadcastSessionReleaseResponse, BroadcastSessionSetupFailure,
        BroadcastSessionSetupRequest, BroadcastSessionSetupResponse,
        BroadcastSessionTransportFailure, BroadcastSessionTransportRequest,
        BroadcastSessionTransportResponse, CellTrafficTrace, CommandFailure, CommandRequest,
        CommandResponse, ConnectionEstablishmentIndication, DeactivateTrace,
        DistributionReleaseRequest, DistributionReleaseResponse, DistributionSetupFailure,
        DistributionSetupRequest, DistributionSetupResponse, DownlinkNASTransport,
        DownlinkNonUEAssociatedNRPPaTransport, DownlinkRANConfigurationTransfer,
        DownlinkRANEarlyStatusTransfer, DownlinkRANStatusTransfer, DownlinkRIMInformationTransfer,
        DownlinkUEAssociatedNRPPaTransport, ErrorIndication, HandoverCancel,
        HandoverCancelAcknowledge, HandoverCommand, HandoverFailure, HandoverNotify,
        HandoverPreparationFailure, HandoverRequest, HandoverRequestAcknowledge, HandoverRequired,
        HandoverSuccess, InitialContextSetupFailure, InitialContextSetupRequest,
        InitialContextSetupResponse, InitialUEMessage, InventoryFailure, InventoryReport,
        InventoryRequest, InventoryResponse, LocationReport, LocationReportingControl,
        LocationReportingFailureIndication, MTCommunicationHandlingFailure,
        MTCommunicationHandlingRequest, MTCommunicationHandlingResponse, MulticastGroupPaging,
        MulticastSessionActivationFailure, MulticastSessionActivationRequest,
        MulticastSessionActivationResponse, MulticastSessionDeactivationRequest,
        MulticastSessionDeactivationResponse, MulticastSessionUpdateFailure,
        MulticastSessionUpdateRequest, MulticastSessionUpdateResponse, NASNonDeliveryIndication,
        NGRemovalFailure, NGRemovalRequest, NGRemovalResponse, NGReset, NGResetAcknowledge,
        NGSetupFailure, NGSetupRequest, NGSetupResponse, OverloadStart, OverloadStop,
        PDUSessionResourceModifyConfirm, PDUSessionResourceModifyIndication,
        PDUSessionResourceModifyRequest, PDUSessionResourceModifyResponse,
        PDUSessionResourceNotify, PDUSessionResourceReleaseCommand,
        PDUSessionResourceReleaseResponse, PDUSessionResourceSetupRequest,
        PDUSessionResourceSetupResponse, PWSCancelRequest, PWSCancelResponse, PWSFailureIndication,
        PWSRestartIndication, Paging, PathSwitchRequest, PathSwitchRequestAcknowledge,
        PathSwitchRequestFailure, PrivateMessage, RANCPRelocationIndication,
        RANConfigurationUpdate, RANConfigurationUpdateAcknowledge, RANConfigurationUpdateFailure,
        RANPagingRequest, RRCInactiveTransitionReport, RerouteNASRequest, RetrieveUEInformation,
        SecondaryRATDataUsageReport, TimingSynchronisationStatusFailure,
        TimingSynchronisationStatusReport, TimingSynchronisationStatusRequest,
        TimingSynchronisationStatusResponse, TraceFailureIndication, TraceStart,
        UEContextModificationFailure, UEContextModificationRequest, UEContextModificationResponse,
        UEContextReleaseCommand, UEContextReleaseComplete, UEContextReleaseRequest,
        UEContextResumeFailure, UEContextResumeRequest, UEContextResumeResponse,
        UEContextSuspendFailure, UEContextSuspendRequest, UEContextSuspendResponse,
        UEInformationTransfer, UERadioCapabilityCheckRequest, UERadioCapabilityCheckResponse,
        UERadioCapabilityIDMappingRequest, UERadioCapabilityIDMappingResponse,
        UERadioCapabilityInfoIndication, UETNLABindingReleaseRequest, UplinkNASTransport,
        UplinkNonUEAssociatedNRPPaTransport, UplinkRANConfigurationTransfer,
        UplinkRANEarlyStatusTransfer, UplinkRANStatusTransfer, UplinkRIMInformationTransfer,
        UplinkUEAssociatedNRPPaTransport, WriteReplaceWarningRequest, WriteReplaceWarningResponse,
    };
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct InitiatingMessage {
        #[rasn(identifier = "procedureCode")]
        pub procedure_code: ProcedureCode,
        pub criticality: Criticality,
        pub value: Any,
    }
    impl InitiatingMessage {
        pub fn new(procedure_code: ProcedureCode, criticality: Criticality, value: Any) -> Self {
            Self {
                procedure_code,
                criticality,
                value,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Interface PDU Definition"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "NGAP-PDU")]
    #[non_exhaustive]
    pub enum NGAPPDU {
        initiatingMessage(InitiatingMessage),
        successfulOutcome(SuccessfulOutcome),
        unsuccessfulOutcome(UnsuccessfulOutcome),
    }
    impl From<InitiatingMessage> for NGAPPDU {
        fn from(value: InitiatingMessage) -> Self {
            Self::initiatingMessage(value)
        }
    }
    impl From<SuccessfulOutcome> for NGAPPDU {
        fn from(value: SuccessfulOutcome) -> Self {
            Self::successfulOutcome(value)
        }
    }
    impl From<UnsuccessfulOutcome> for NGAPPDU {
        fn from(value: UnsuccessfulOutcome) -> Self {
            Self::unsuccessfulOutcome(value)
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct SuccessfulOutcome {
        #[rasn(identifier = "procedureCode")]
        pub procedure_code: ProcedureCode,
        pub criticality: Criticality,
        pub value: Any,
    }
    impl SuccessfulOutcome {
        pub fn new(procedure_code: ProcedureCode, criticality: Criticality, value: Any) -> Self {
            Self {
                procedure_code,
                criticality,
                value,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct UnsuccessfulOutcome {
        #[rasn(identifier = "procedureCode")]
        pub procedure_code: ProcedureCode,
        pub criticality: Criticality,
        pub value: Any,
    }
    impl UnsuccessfulOutcome {
        pub fn new(procedure_code: ProcedureCode, criticality: Criticality, value: Any) -> Self {
            Self {
                procedure_code,
                criticality,
                value,
            }
        }
    }
}

// The names of the modules at the root.
pub use ngap_common_data_types::*;
pub use ngap_constants::*;
pub use ngap_containers::*;
pub use ngap_ies::*;
pub use ngap_pdu_contents::*;
pub use ngap_pdu_descriptions::*;
#[allow(unused_imports)]
use rasn::prelude::{
    BitString, FixedBitString, FixedOctetString, Integer, OctetString, PrintableString, SequenceOf,
    Utf8String, VisibleString,
};

// The conversions of the types that have a name.
impl From<SequenceOf<A2XPC5QoSFlowItem>> for A2XPC5QoSFlowList {
    fn from(value: SequenceOf<A2XPC5QoSFlowItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for AIOTFIdentifier {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for AIOTFIdentifier {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<Utf8String> for AIOTFNameUTF8String {
    fn from(value: Utf8String) -> Self {
        Self(value)
    }
}
impl From<VisibleString> for AIOTFNameVisibleString {
    fn from(value: VisibleString) -> Self {
        Self(value)
    }
}
impl From<Integer> for AIoTCorrelationIdentifier {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AIoTDeviceReportItem>> for AIoTDeviceReportList {
    fn from(value: SequenceOf<AIoTDeviceReportItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for AIoTNASPDU {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for AIoTNASPDU {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for AIoTReaderIndex {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AIoTReaderReportItem>> for AIoTReaderReportList {
    fn from(value: SequenceOf<AIoTReaderReportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AIoTAreaID>> for AIoTRequestedAIoTAreaList {
    fn from(value: SequenceOf<AIoTAreaID>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AIoTRequestedReaderItem>> for AIoTRequestedReaderList {
    fn from(value: SequenceOf<AIoTRequestedReaderItem>) -> Self {
        Self(value)
    }
}
impl From<PrintableString> for AMFName {
    fn from(value: PrintableString) -> Self {
        Self(value)
    }
}
impl From<Utf8String> for AMFNameUTF8String {
    fn from(value: Utf8String) -> Self {
        Self(value)
    }
}
impl From<VisibleString> for AMFNameVisibleString {
    fn from(value: VisibleString) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<6usize>> for AMFPointer {
    fn from(value: FixedBitString<6usize>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<8usize>> for AMFRegionID {
    fn from(value: FixedBitString<8usize>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<10usize>> for AMFSetID {
    fn from(value: FixedBitString<10usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AMFTNLAssociationSetupItem>> for AMFTNLAssociationSetupList {
    fn from(value: SequenceOf<AMFTNLAssociationSetupItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AMFTNLAssociationToAddItem>> for AMFTNLAssociationToAddList {
    fn from(value: SequenceOf<AMFTNLAssociationToAddItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AMFTNLAssociationToRemoveItem>> for AMFTNLAssociationToRemoveList {
    fn from(value: SequenceOf<AMFTNLAssociationToRemoveItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AMFTNLAssociationToUpdateItem>> for AMFTNLAssociationToUpdateList {
    fn from(value: SequenceOf<AMFTNLAssociationToUpdateItem>) -> Self {
        Self(value)
    }
}
impl From<u64> for AMFUENGAPID {
    fn from(value: u64) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NGRANCGI>> for ActivatedCellList {
    fn from(value: SequenceOf<NGRANCGI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CAGID>> for AllowedCAGListPerPLMN {
    fn from(value: SequenceOf<CAGID>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AllowedNSSAIItem>> for AllowedNSSAI {
    fn from(value: SequenceOf<AllowedNSSAIItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AllowedPNINPNItem>> for AllowedPNINPNList {
    fn from(value: SequenceOf<AllowedPNINPNItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<Periodicity>> for AllowedPeriodicityList {
    fn from(value: SequenceOf<Periodicity>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAC>> for AllowedTACs {
    fn from(value: SequenceOf<TAC>) -> Self {
        Self(value)
    }
}
impl From<Integer> for AlternativeQoSParaSetIndex {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AlternativeQoSParaSetItem>> for AlternativeQoSParaSetList {
    fn from(value: SequenceOf<AlternativeQoSParaSetItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for AlternativeQoSParaSetNotifyIndex {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for Altitude {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AreaOfInterestCellItem>> for AreaOfInterestCellList {
    fn from(value: SequenceOf<AreaOfInterestCellItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AreaOfInterestItem>> for AreaOfInterestList {
    fn from(value: SequenceOf<AreaOfInterestItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AreaOfInterestRANNodeItem>> for AreaOfInterestRANNodeList {
    fn from(value: SequenceOf<AreaOfInterestRANNodeItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AreaOfInterestTAIItem>> for AreaOfInterestTAIList {
    fn from(value: SequenceOf<AreaOfInterestTAIItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AreaScopeOfNeighCellsItem>> for AreaScopeOfNeighCellsList {
    fn from(value: SequenceOf<AreaScopeOfNeighCellsItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for AssistanceInformationQoEMeas {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AssociatedQosFlowItem>> for AssociatedQosFlowList {
    fn from(value: SequenceOf<AssociatedQosFlowItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for AssociatedSessionID {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for AssociatedSessionID {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for AveragingWindow {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for BitRate {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<BluetoothMeasConfigNameItem>> for BluetoothMeasConfigNameList {
    fn from(value: SequenceOf<BluetoothMeasConfigNameItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for BluetoothName {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for BluetoothName {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<BroadcastPLMNItem>> for BroadcastPLMNList {
    fn from(value: SequenceOf<BroadcastPLMNItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for BurstArrivalTime {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for BurstArrivalTime {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<FixedBitString<32usize>> for CAGID {
    fn from(value: FixedBitString<32usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CAGListforMDTItem>> for CAGListforMDT {
    fn from(value: SequenceOf<CAGListforMDTItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CNTypeRestrictionsForEquivalentItem>> for CNTypeRestrictionsForEquivalent {
    fn from(value: SequenceOf<CNTypeRestrictionsForEquivalentItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for CNsubgroupID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<16usize>> for CRNTI {
    fn from(value: FixedBitString<16usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CancelledCellsInEAIEUTRAItem>> for CancelledCellsInEAIEUTRA {
    fn from(value: SequenceOf<CancelledCellsInEAIEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CancelledCellsInEAINRItem>> for CancelledCellsInEAINR {
    fn from(value: SequenceOf<CancelledCellsInEAINRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CancelledCellsInTAIEUTRAItem>> for CancelledCellsInTAIEUTRA {
    fn from(value: SequenceOf<CancelledCellsInTAIEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CancelledCellsInTAINRItem>> for CancelledCellsInTAINR {
    fn from(value: SequenceOf<CancelledCellsInTAINRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CandidateCellItem>> for CandidateCellList {
    fn from(value: SequenceOf<CandidateCellItem>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<24usize>> for CandidateRelayUEID {
    fn from(value: FixedBitString<24usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CandidateRelayUEInformationItem>> for CandidateRelayUEInformationList {
    fn from(value: SequenceOf<CandidateRelayUEInformationItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CAGID>> for CellCAGList {
    fn from(value: SequenceOf<CAGID>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CellIDBroadcastEUTRAItem>> for CellIDBroadcastEUTRA {
    fn from(value: SequenceOf<CellIDBroadcastEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CellIDBroadcastNRItem>> for CellIDBroadcastNR {
    fn from(value: SequenceOf<CellIDBroadcastNRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CellIDCancelledEUTRAItem>> for CellIDCancelledEUTRA {
    fn from(value: SequenceOf<CellIDCancelledEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CellIDCancelledNRItem>> for CellIDCancelledNR {
    fn from(value: SequenceOf<CellIDCancelledNRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EUTRACGI>> for CellIdListforMDTEUTRA {
    fn from(value: SequenceOf<EUTRACGI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NRCGI>> for CellIdListforMDTNR {
    fn from(value: SequenceOf<NRCGI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NGRANCGI>> for CellIdListforQMC {
    fn from(value: SequenceOf<NGRANCGI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NGRANCGI>> for CellsToActivateList {
    fn from(value: SequenceOf<NGRANCGI>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for CommonNetworkInstance {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for CommonNetworkInstance {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<CompletedCellsInEAIEUTRAItem>> for CompletedCellsInEAIEUTRA {
    fn from(value: SequenceOf<CompletedCellsInEAIEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CompletedCellsInEAINRItem>> for CompletedCellsInEAINR {
    fn from(value: SequenceOf<CompletedCellsInEAINRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CompletedCellsInTAIEUTRAItem>> for CompletedCellsInTAIEUTRA {
    fn from(value: SequenceOf<CompletedCellsInTAIEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<CompletedCellsInTAINRItem>> for CompletedCellsInTAINR {
    fn from(value: SequenceOf<CompletedCellsInTAINRItem>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<128usize>> for ConfiguredNSSAI {
    fn from(value: FixedOctetString<128usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 128usize]> for ConfiguredNSSAI {
    fn from(value: [u8; 128usize]) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for CoverageEnhancementLevel {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for CoverageEnhancementLevel {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<CriticalityDiagnosticsIEItem>> for CriticalityDiagnosticsIEList {
    fn from(value: SequenceOf<CriticalityDiagnosticsIEItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<DAPSResponseInfoItem>> for DAPSResponseInfoList {
    fn from(value: SequenceOf<DAPSResponseInfoItem>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<16usize>> for DLNASMAC {
    fn from(value: FixedBitString<16usize>) -> Self {
        Self(value)
    }
}
impl From<Integer> for DRBID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<DRBsSubjectToDLDiscardingItem>> for DRBsSubjectToDLDiscardingList {
    fn from(value: SequenceOf<DRBsSubjectToDLDiscardingItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<DRBsSubjectToStatusTransferItem>> for DRBsSubjectToStatusTransferList {
    fn from(value: SequenceOf<DRBsSubjectToStatusTransferItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<DRBsToQosFlowsMappingItem>> for DRBsToQosFlowsMappingList {
    fn from(value: SequenceOf<DRBsToQosFlowsMappingItem>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<8usize>> for DataCodingScheme {
    fn from(value: FixedBitString<8usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<DataForwardingResponseDRBItem>> for DataForwardingResponseDRBList {
    fn from(value: SequenceOf<DataForwardingResponseDRBItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<DataForwardingResponseERABListItem>> for DataForwardingResponseERABList {
    fn from(value: SequenceOf<DataForwardingResponseERABListItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for ENDCSONConfigurationTransfer {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for ENDCSONConfigurationTransfer {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<FixedOctetString<2usize>> for EPSTAC {
    fn from(value: FixedOctetString<2usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 2usize]> for EPSTAC {
    fn from(value: [u8; 2usize]) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for ERABID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<ERABInformationItem>> for ERABInformationList {
    fn from(value: SequenceOf<ERABInformationItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EUTRACGI>> for EUTRACGIList {
    fn from(value: SequenceOf<EUTRACGI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EUTRACGI>> for EUTRACGIListForWarning {
    fn from(value: SequenceOf<EUTRACGI>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<28usize>> for EUTRACellIdentity {
    fn from(value: FixedBitString<28usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EUTRANCellReportItem>> for EUTRANCellReportList {
    fn from(value: SequenceOf<EUTRANCellReportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EUTRANCellToReportItem>> for EUTRANCellToReportList {
    fn from(value: SequenceOf<EUTRANCellToReportItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for EUTRANNumberOfActiveUEs {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<BitString> for EUTRAencryptionAlgorithms {
    fn from(value: BitString) -> Self {
        Self(value)
    }
}
impl From<BitString> for EUTRAintegrityProtectionAlgorithms {
    fn from(value: BitString) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<3usize>> for EmergencyAreaID {
    fn from(value: FixedOctetString<3usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 3usize]> for EmergencyAreaID {
    fn from(value: [u8; 3usize]) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<EmergencyAreaIDBroadcastEUTRAItem>> for EmergencyAreaIDBroadcastEUTRA {
    fn from(value: SequenceOf<EmergencyAreaIDBroadcastEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EmergencyAreaIDBroadcastNRItem>> for EmergencyAreaIDBroadcastNR {
    fn from(value: SequenceOf<EmergencyAreaIDBroadcastNRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EmergencyAreaIDCancelledEUTRAItem>> for EmergencyAreaIDCancelledEUTRA {
    fn from(value: SequenceOf<EmergencyAreaIDCancelledEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EmergencyAreaIDCancelledNRItem>> for EmergencyAreaIDCancelledNR {
    fn from(value: SequenceOf<EmergencyAreaIDCancelledNRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EmergencyAreaID>> for EmergencyAreaIDList {
    fn from(value: SequenceOf<EmergencyAreaID>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EmergencyAreaID>> for EmergencyAreaIDListForRestart {
    fn from(value: SequenceOf<EmergencyAreaID>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PLMNIdentity>> for EquivalentPLMNs {
    fn from(value: SequenceOf<PLMNIdentity>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<EquivalentSNPNsItem>> for EquivalentSNPNsList {
    fn from(value: SequenceOf<EquivalentSNPNsItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for ExpectedActivityPeriod {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for ExpectedIdlePeriod {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<ExpectedUEMovingTrajectoryItem>> for ExpectedUEMovingTrajectory {
    fn from(value: SequenceOf<ExpectedUEMovingTrajectoryItem>) -> Self {
        Self(value)
    }
}
impl From<u8> for ExtendedConnectedTime {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<32usize>> for ExtendedMobilityInformation {
    fn from(value: FixedBitString<32usize>) -> Self {
        Self(value)
    }
}
impl From<Integer> for ExtendedPacketDelayBudget {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<u16> for ExtendedRNCID {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SliceSupportItem>> for ExtendedSliceSupportList {
    fn from(value: SequenceOf<SliceSupportItem>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<16usize>> for ExtendedUEIdentityIndexValue {
    fn from(value: FixedBitString<16usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<FiveGProSePC5QoSFlowItem>> for FiveGProSePC5QoSFlowList {
    fn from(value: SequenceOf<FiveGProSePC5QoSFlowItem>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<4usize>> for FiveGTMSI {
    fn from(value: FixedOctetString<4usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 4usize]> for FiveGTMSI {
    fn from(value: [u8; 4usize]) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for FiveQI {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<ForbiddenAreaInformationItem>> for ForbiddenAreaInformation {
    fn from(value: SequenceOf<ForbiddenAreaInformationItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAC>> for ForbiddenTACs {
    fn from(value: SequenceOf<TAC>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<20usize>> for FurtherExtendedUEIdentityIndexValue {
    fn from(value: FixedBitString<20usize>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<22usize>> for GNBSetID {
    fn from(value: FixedBitString<22usize>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<4usize>> for GTPTEID {
    fn from(value: FixedOctetString<4usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 4usize]> for GTPTEID {
    fn from(value: [u8; 4usize]) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<GUAMIListItem>> for GUAMIList {
    fn from(value: SequenceOf<GUAMIListItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for GlobalCableID {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for GlobalCableID {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for GlobalLineIdentity {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for GlobalLineIdentity {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for HFCNodeID {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for HFCNodeID {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<u16> for HandoverWindowDuration {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<u64> for HandoverWindowStart {
    fn from(value: u64) -> Self {
        Self(value)
    }
}
impl From<BitString> for HashedUEIdentityIndexValue {
    fn from(value: BitString) -> Self {
        Self(value)
    }
}
impl From<u8> for Hysteresis {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<Integer> for IndexToRFSP {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for IntendedNumberOfPagingAttempts {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<OctetString> for IntendedServiceAreaCoordinates {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for IntendedServiceAreaCoordinates {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<FixedBitString<8usize>> for InterfacesToTrace {
    fn from(value: FixedBitString<8usize>) -> Self {
        Self(value)
    }
}
impl From<u8> for IntersystemResourceThreshold {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<2usize>> for LAC {
    fn from(value: FixedOctetString<2usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 2usize]> for LAC {
    fn from(value: [u8; 2usize]) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for LPWUSCNsubgroupID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<OctetString> for LTEUERLFReportContainer {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for LTEUERLFReportContainer {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for LastVisitedEUTRANCellInformation {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for LastVisitedEUTRANCellInformation {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for LastVisitedGERANCellInformation {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for LastVisitedGERANCellInformation {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<LastVisitedPSCellInformation>> for LastVisitedPSCellList {
    fn from(value: SequenceOf<LastVisitedPSCellInformation>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for LastVisitedUTRANCellInformation {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for LastVisitedUTRANCellInformation {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for LocationReportingReferenceID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for M7period {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for MBSAreaSessionID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAI>> for MBSAreaTAIList {
    fn from(value: SequenceOf<TAI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSDataForwardingResponseMRBItem>> for MBSDataForwardingResponseMRBList {
    fn from(value: SequenceOf<MBSDataForwardingResponseMRBItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<IntendedServiceAreaCoordinates>> for MBSIntendedServiceAreaList {
    fn from(value: SequenceOf<IntendedServiceAreaCoordinates>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowIdentifier>> for MBSQoSFlowList {
    fn from(value: SequenceOf<QosFlowIdentifier>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSQoSFlowsToBeSetupItem>> for MBSQoSFlowsToBeSetupList {
    fn from(value: SequenceOf<MBSQoSFlowsToBeSetupItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NRCGI>> for MBSServiceAreaCellList {
    fn from(value: SequenceOf<NRCGI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSServiceAreaInformationItem>> for MBSServiceAreaInformationList {
    fn from(value: SequenceOf<MBSServiceAreaInformationItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAI>> for MBSServiceAreaTAIList {
    fn from(value: SequenceOf<TAI>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<3usize>> for MBSSessionFSAID {
    fn from(value: FixedOctetString<3usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 3usize]> for MBSSessionFSAID {
    fn from(value: [u8; 3usize]) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<MBSSessionFSAID>> for MBSSessionFSAIDList {
    fn from(value: SequenceOf<MBSSessionFSAID>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSSessionFailedtoSetupItem>> for MBSSessionFailedtoSetupList {
    fn from(value: SequenceOf<MBSSessionFailedtoSetupItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSSessionSetupRequestItem>> for MBSSessionSetupRequestList {
    fn from(value: SequenceOf<MBSSessionSetupRequestItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSSessionSetupResponseItem>> for MBSSessionSetupResponseList {
    fn from(value: SequenceOf<MBSSessionSetupResponseItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSSessionTNLInfo5GCItem>> for MBSSessionTNLInfo5GCList {
    fn from(value: SequenceOf<MBSSessionTNLInfo5GCItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSSessionTNLInfoNGRANItem>> for MBSSessionTNLInfoNGRANList {
    fn from(value: SequenceOf<MBSSessionTNLInfoNGRANItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSSessionToReleaseItem>> for MBSSessionToReleaseList {
    fn from(value: SequenceOf<MBSSessionToReleaseItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MBSUPFailureIndicationItem>> for MBSUPFailureIndicationList {
    fn from(value: SequenceOf<MBSUPFailureIndicationItem>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<8usize>> for MDTLocationInformation {
    fn from(value: FixedBitString<8usize>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for MDTModeEutra {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for MDTModeEutra {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<PLMNIdentity>> for MDTPLMNList {
    fn from(value: SequenceOf<PLMNIdentity>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PLMNIdentity>> for MDTPLMNModificationList {
    fn from(value: SequenceOf<PLMNIdentity>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for MDTPolygon {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for MDTPolygon {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<FixedOctetString<1usize>> for MMSID {
    fn from(value: FixedOctetString<1usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 1usize]> for MMSID {
    fn from(value: [u8; 1usize]) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for MRBID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<64usize>> for MaskedIMEISV {
    fn from(value: FixedBitString<64usize>) -> Self {
        Self(value)
    }
}
impl From<Integer> for MaxNrofRSIndexesToReport {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for MaximumDataBurstVolume {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<8usize>> for MeasurementsToActivate {
    fn from(value: FixedBitString<8usize>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<16usize>> for MessageIdentifier {
    fn from(value: FixedBitString<16usize>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<16usize>> for MobilityInformation {
    fn from(value: FixedBitString<16usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<MulticastGroupPagingAreaItem>> for MulticastGroupPagingAreaList {
    fn from(value: SequenceOf<MulticastGroupPagingAreaItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for NASPDU {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for NASPDU {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for NASSecurityParametersFromNGRAN {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for NASSecurityParametersFromNGRAN {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for NBIoTUEPriority {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NGRANCellReportItem>> for NGRANCellReportList {
    fn from(value: SequenceOf<NGRANCellReportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NGRANCellToReportItem>> for NGRANCellToReportList {
    fn from(value: SequenceOf<NGRANCellToReportItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for NGRANNoofRRCConnections {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for NGRANNumberOfActiveUEs {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NGRANTNLAssociationToRemoveItem>> for NGRANTNLAssociationToRemoveList {
    fn from(value: SequenceOf<NGRANTNLAssociationToRemoveItem>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<8usize>> for NGRANTraceID {
    fn from(value: FixedOctetString<8usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 8usize]> for NGRANTraceID {
    fn from(value: [u8; 8usize]) -> Self {
        Self(value.into())
    }
}
impl From<FixedBitString<44usize>> for NID {
    fn from(value: FixedBitString<44usize>) -> Self {
        Self(value)
    }
}
impl From<u32> for NRARFCN {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NRCGI>> for NRCGIList {
    fn from(value: SequenceOf<NRCGI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NRCGI>> for NRCGIListForWarning {
    fn from(value: SequenceOf<NRCGI>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<36usize>> for NRCellIdentity {
    fn from(value: FixedBitString<36usize>) -> Self {
        Self(value)
    }
}
impl From<Integer> for NRFrequencyBand {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NRFrequencyBandItem>> for NRFrequencyBandList {
    fn from(value: SequenceOf<NRFrequencyBandItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for NRMobilityHistoryReport {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for NRMobilityHistoryReport {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<Integer> for NRPCI {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<OctetString> for NRPPaPDU {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for NRPPaPDU {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for NRUERLFReportContainer {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for NRUERLFReportContainer {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<BitString> for NRencryptionAlgorithms {
    fn from(value: BitString) -> Self {
        Self(value)
    }
}
impl From<BitString> for NRintegrityProtectionAlgorithms {
    fn from(value: BitString) -> Self {
        Self(value)
    }
}
impl From<Integer> for NSAGID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NTNGeographicalAreaItem>> for NTNGeographicalAreaList {
    fn from(value: SequenceOf<NTNGeographicalAreaItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for NetworkInstance {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NetworkSliceItemforMDT>> for NetworkSliceListforMDT {
    fn from(value: SequenceOf<NetworkSliceItemforMDT>) -> Self {
        Self(value)
    }
}
impl From<u8> for NextHopChainingCount {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAC>> for NotAllowedTACs {
    fn from(value: SequenceOf<TAC>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NotificationCellItem>> for NotificationCellList {
    fn from(value: SequenceOf<NotificationCellItem>) -> Self {
        Self(value)
    }
}
impl From<u16> for NumberOfBroadcasts {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<u16> for NumberOfBroadcastsRequested {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<OverloadStartNSSAIItem>> for OverloadStartNSSAIList {
    fn from(value: SequenceOf<OverloadStartNSSAIItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PC5QoSFlowItem>> for PC5QoSFlowList {
    fn from(value: SequenceOf<PC5QoSFlowItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<NRPCI>> for PCIListForMDT {
    fn from(value: SequenceOf<NRPCI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionForPagingItem>> for PDUSessionForPagingList {
    fn from(value: SequenceOf<PDUSessionForPagingItem>) -> Self {
        Self(value)
    }
}
impl From<u8> for PDUSessionID {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionListMTCommHReqItem>> for PDUSessionListMTCommHReq {
    fn from(value: SequenceOf<PDUSessionListMTCommHReqItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for PDUSessionPairID {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceAdmittedItem>> for PDUSessionResourceAdmittedList {
    fn from(value: SequenceOf<PDUSessionResourceAdmittedItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceHandoverItem>> for PDUSessionResourceHandoverList {
    fn from(value: SequenceOf<PDUSessionResourceHandoverItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceInformationItem>> for PDUSessionResourceInformationList {
    fn from(value: SequenceOf<PDUSessionResourceInformationItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceItemCxtRelCpl>> for PDUSessionResourceListCxtRelCpl {
    fn from(value: SequenceOf<PDUSessionResourceItemCxtRelCpl>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceItemCxtRelReq>> for PDUSessionResourceListCxtRelReq {
    fn from(value: SequenceOf<PDUSessionResourceItemCxtRelReq>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceItemHORqd>> for PDUSessionResourceListHORqd {
    fn from(value: SequenceOf<PDUSessionResourceItemHORqd>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceNotifyItem>> for PDUSessionResourceNotifyList {
    fn from(value: SequenceOf<PDUSessionResourceNotifyItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceReleasedItemNot>> for PDUSessionResourceReleasedListNot {
    fn from(value: SequenceOf<PDUSessionResourceReleasedItemNot>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceSetupItemCxtReq>> for PDUSessionResourceSetupListCxtReq {
    fn from(value: SequenceOf<PDUSessionResourceSetupItemCxtReq>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceSetupItemCxtRes>> for PDUSessionResourceSetupListCxtRes {
    fn from(value: SequenceOf<PDUSessionResourceSetupItemCxtRes>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceSetupItemHOReq>> for PDUSessionResourceSetupListHOReq {
    fn from(value: SequenceOf<PDUSessionResourceSetupItemHOReq>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceSetupItemSUReq>> for PDUSessionResourceSetupListSUReq {
    fn from(value: SequenceOf<PDUSessionResourceSetupItemSUReq>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceSetupItemSURes>> for PDUSessionResourceSetupListSURes {
    fn from(value: SequenceOf<PDUSessionResourceSetupItemSURes>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PDUSessionResourceSwitchedItem>> for PDUSessionResourceSwitchedList {
    fn from(value: SequenceOf<PDUSessionResourceSwitchedItem>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<3usize>> for PLMNIdentity {
    fn from(value: FixedOctetString<3usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 3usize]> for PLMNIdentity {
    fn from(value: [u8; 3usize]) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<PLMNIdentity>> for PLMNListforQMC {
    fn from(value: SequenceOf<PLMNIdentity>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PLMNSupportItem>> for PLMNSupportList {
    fn from(value: SequenceOf<PLMNSupportItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for PacketDelayBudget {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for PacketLossRate {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<Integer> for PagingAttemptCount {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PagingPolicyDifferentiationItem>> for PagingPolicyDifferentiationList {
    fn from(value: SequenceOf<PagingPolicyDifferentiationItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for PagingPolicyIndicator {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<PartiallyAllowedNSSAIItem>> for PartiallyAllowedNSSAI {
    fn from(value: SequenceOf<PartiallyAllowedNSSAIItem>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<8usize>> for PeriodicRegistrationUpdateTimer {
    fn from(value: FixedBitString<8usize>) -> Self {
        Self(value)
    }
}
impl From<Integer> for Periodicity {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<2usize>> for PortNumber {
    fn from(value: FixedOctetString<2usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 2usize]> for PortNumber {
    fn from(value: [u8; 2usize]) -> Self {
        Self(value.into())
    }
}
impl From<u8> for PriorityLevelARP {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<Integer> for PriorityLevelQos {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<AnonymousPrivateMessagePrivateIEs>> for PrivateMessagePrivateIEs {
    fn from(value: SequenceOf<AnonymousPrivateMessagePrivateIEs>) -> Self {
        Self(value)
    }
}
impl From<u8> for ProcedureCode {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<ProtocolExtensionField>> for ProtocolExtensionContainer {
    fn from(value: SequenceOf<ProtocolExtensionField>) -> Self {
        Self(value)
    }
}
impl From<u16> for ProtocolExtensionID {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<ProtocolIEField>> for ProtocolIEContainer {
    fn from(value: SequenceOf<ProtocolIEField>) -> Self {
        Self(value)
    }
}
impl From<u16> for ProtocolIEID {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<6usize>> for QoEReference {
    fn from(value: FixedOctetString<6usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 6usize]> for QoEReference {
    fn from(value: [u8; 6usize]) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<QoEReference>> for QoEReferenceList {
    fn from(value: SequenceOf<QoEReference>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowIdentifier>> for QoSFlowList {
    fn from(value: SequenceOf<QosFlowIdentifier>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QoSFlowTSCItem>> for QoSFlowTSCList {
    fn from(value: SequenceOf<QoSFlowTSCItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QoSFlowsUsageReportItem>> for QoSFlowsUsageReportList {
    fn from(value: SequenceOf<QoSFlowsUsageReportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowAcceptedItem>> for QosFlowAcceptedList {
    fn from(value: SequenceOf<QosFlowAcceptedItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowAddOrModifyRequestItem>> for QosFlowAddOrModifyRequestList {
    fn from(value: SequenceOf<QosFlowAddOrModifyRequestItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowAddOrModifyResponseItem>> for QosFlowAddOrModifyResponseList {
    fn from(value: SequenceOf<QosFlowAddOrModifyResponseItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowAdditionalInfoItemRelCom>> for QosFlowAdditionalInfoListRelCom {
    fn from(value: SequenceOf<QosFlowAdditionalInfoItemRelCom>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowAdditionalInfoItemRelRes>> for QosFlowAdditionalInfoListRelRes {
    fn from(value: SequenceOf<QosFlowAdditionalInfoItemRelRes>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowFeedbackItem>> for QosFlowFeedbackList {
    fn from(value: SequenceOf<QosFlowFeedbackItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for QosFlowIdentifier {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowInformationItem>> for QosFlowInformationList {
    fn from(value: SequenceOf<QosFlowInformationItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowWithCauseItem>> for QosFlowListWithCause {
    fn from(value: SequenceOf<QosFlowWithCauseItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowItemWithDataForwarding>> for QosFlowListWithDataForwarding {
    fn from(value: SequenceOf<QosFlowItemWithDataForwarding>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowModifyConfirmItem>> for QosFlowModifyConfirmList {
    fn from(value: SequenceOf<QosFlowModifyConfirmItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowNotifyItem>> for QosFlowNotifyList {
    fn from(value: SequenceOf<QosFlowNotifyItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowParametersItem>> for QosFlowParametersList {
    fn from(value: SequenceOf<QosFlowParametersItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowPerTNLInformationItem>> for QosFlowPerTNLInformationList {
    fn from(value: SequenceOf<QosFlowPerTNLInformationItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowSetupRequestItem>> for QosFlowSetupRequestList {
    fn from(value: SequenceOf<QosFlowSetupRequestItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<QosFlowToBeForwardedItem>> for QosFlowToBeForwardedList {
    fn from(value: SequenceOf<QosFlowToBeForwardedItem>) -> Self {
        Self(value)
    }
}
impl From<Integer> for QosMonitoringReportingFrequency {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<u32> for RANAIOTDeviceNGAPID {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
impl From<PrintableString> for RANNodeName {
    fn from(value: PrintableString) -> Self {
        Self(value)
    }
}
impl From<Utf8String> for RANNodeNameUTF8String {
    fn from(value: Utf8String) -> Self {
        Self(value)
    }
}
impl From<VisibleString> for RANNodeNameVisibleString {
    fn from(value: VisibleString) -> Self {
        Self(value)
    }
}
impl From<u16> for RANPagingPriority {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<RANTSSCellItem>> for RANTSSCellList {
    fn from(value: SequenceOf<RANTSSCellItem>) -> Self {
        Self(value)
    }
}
impl From<u32> for RANUENGAPID {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
impl From<BitString> for RATRestrictionInformation {
    fn from(value: BitString) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<RATRestrictionsItem>> for RATRestrictions {
    fn from(value: SequenceOf<RATRestrictionsItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for RGLevelWirelineAccessCharacteristics {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for RGLevelWirelineAccessCharacteristics {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<u16> for RNCID {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<OctetString> for RRCContainer {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for RRCContainer {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<RSPPQoSFlowItem>> for RSPPQoSFlowList {
    fn from(value: SequenceOf<RSPPQoSFlowItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<RecommendedCellItem>> for RecommendedCellList {
    fn from(value: SequenceOf<RecommendedCellItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<RecommendedRANNodeItem>> for RecommendedRANNodeList {
    fn from(value: SequenceOf<RecommendedRANNodeItem>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<32usize>> for RejectedNSSAIinPLMN {
    fn from(value: FixedOctetString<32usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 32usize]> for RejectedNSSAIinPLMN {
    fn from(value: [u8; 32usize]) -> Self {
        Self(value.into())
    }
}
impl From<FixedOctetString<32usize>> for RejectedNSSAIinTA {
    fn from(value: FixedOctetString<32usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 32usize]> for RejectedNSSAIinTA {
    fn from(value: [u8; 32usize]) -> Self {
        Self(value.into())
    }
}
impl From<u8> for RelativeAMFCapacity {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<u32> for RepetitionPeriod {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<32usize>> for ReportCharacteristics {
    fn from(value: FixedBitString<32usize>) -> Self {
        Self(value)
    }
}
impl From<Integer> for ReportingThreshold {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<RequestedNSSAIItem>> for RequestedNSSAI {
    fn from(value: SequenceOf<RequestedNSSAIItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for RoutingID {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for RoutingID {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<u16> for SCGActivationTime {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TransportLayerAddress>> for SCTPTLAs {
    fn from(value: SequenceOf<TransportLayerAddress>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<3usize>> for SD {
    fn from(value: FixedOctetString<3usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 3usize]> for SD {
    fn from(value: [u8; 3usize]) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<SNPNCellIdListforMDTItem>> for SNPNCellIdListforMDT {
    fn from(value: SequenceOf<SNPNCellIdListforMDTItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SNPNListforMDTItem>> for SNPNListforMDT {
    fn from(value: SequenceOf<SNPNListforMDTItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SNPNTAIListforMDTItem>> for SNPNTAIListforMDT {
    fn from(value: SequenceOf<SNPNTAIListforMDTItem>) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<1usize>> for SST {
    fn from(value: FixedOctetString<1usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 1usize]> for SST {
    fn from(value: [u8; 1usize]) -> Self {
        Self(value.into())
    }
}
impl From<FixedBitString<256usize>> for SecurityKey {
    fn from(value: FixedBitString<256usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SensorMeasConfigNameItem>> for SensorMeasConfigNameList {
    fn from(value: SequenceOf<SensorMeasConfigNameItem>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<16usize>> for SerialNumber {
    fn from(value: FixedBitString<16usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<ServedGUAMIItem>> for ServedGUAMIList {
    fn from(value: SequenceOf<ServedGUAMIItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<ServiceAreaInformationItem>> for ServiceAreaInformation {
    fn from(value: SequenceOf<ServiceAreaInformationItem>) -> Self {
        Self(value)
    }
}
impl From<u32> for SgNBUEX2APID {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SliceMDTItem>> for SliceMDTList {
    fn from(value: SequenceOf<SliceMDTItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SliceOverloadItem>> for SliceOverloadList {
    fn from(value: SequenceOf<SliceOverloadItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SliceSupportItem>> for SliceSupportList {
    fn from(value: SequenceOf<SliceSupportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SliceSupportQMCItem>> for SliceSupportListQMC {
    fn from(value: SequenceOf<SliceSupportQMCItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for SourceToTargetTransparentContainer {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for SourceToTargetTransparentContainer {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<SuccessfulHandoverReportItem>> for SuccessfulHandoverReportList {
    fn from(value: SequenceOf<SuccessfulHandoverReportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SuccessfulPSCellChangeReportItem>> for SuccessfulPSCellChangeReportList {
    fn from(value: SequenceOf<SuccessfulPSCellChangeReportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SupportedTAItem>> for SupportedTAList {
    fn from(value: SequenceOf<SupportedTAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<SupportedUEType>> for SupportedUETypeList {
    fn from(value: SequenceOf<SupportedUEType>) -> Self {
        Self(value)
    }
}
impl From<Integer> for SurvivalTime {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<3usize>> for TAC {
    fn from(value: FixedOctetString<3usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 3usize]> for TAC {
    fn from(value: [u8; 3usize]) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<TAC>> for TACListInNRNTN {
    fn from(value: SequenceOf<TAC>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAIBroadcastEUTRAItem>> for TAIBroadcastEUTRA {
    fn from(value: SequenceOf<TAIBroadcastEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAIBroadcastNRItem>> for TAIBroadcastNR {
    fn from(value: SequenceOf<TAIBroadcastNRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAICancelledEUTRAItem>> for TAICancelledEUTRA {
    fn from(value: SequenceOf<TAICancelledEUTRAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAICancelledNRItem>> for TAICancelledNR {
    fn from(value: SequenceOf<TAICancelledNRItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAIListForInactiveItem>> for TAIListForInactive {
    fn from(value: SequenceOf<TAIListForInactiveItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAIListForPagingItem>> for TAIListForPaging {
    fn from(value: SequenceOf<TAIListForPagingItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAI>> for TAIListForRestart {
    fn from(value: SequenceOf<TAI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAI>> for TAIListForWarning {
    fn from(value: SequenceOf<TAI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAI>> for TAIListforMDT {
    fn from(value: SequenceOf<TAI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAI>> for TAIListforQMC {
    fn from(value: SequenceOf<TAI>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAIMBSSupportItem>> for TAIMBSSupportList {
    fn from(value: SequenceOf<TAIMBSSupportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAINSAGSupportItem>> for TAINSAGSupportList {
    fn from(value: SequenceOf<TAINSAGSupportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAC>> for TAListforMDT {
    fn from(value: SequenceOf<TAC>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TAC>> for TAListforQMC {
    fn from(value: SequenceOf<TAC>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for TLContainer {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for TLContainer {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<FixedOctetString<6usize>> for TMGI {
    fn from(value: FixedOctetString<6usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 6usize]> for TMGI {
    fn from(value: [u8; 6usize]) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for TNAPID {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for TNAPID {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<u8> for TNLAddressWeightFactor {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TNLAssociationItem>> for TNLAssociationList {
    fn from(value: SequenceOf<TNLAssociationItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for TWAPID {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for TWAPID {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<TargetNSSAIItem>> for TargetNSSAI {
    fn from(value: SequenceOf<TargetNSSAIItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for TargetToSourceTransparentContainer {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for TargetToSourceTransparentContainer {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for TargettoSourceFailureTransparentContainer {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for TargettoSourceFailureTransparentContainer {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<u8> for ThresholdRSRP {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<u8> for ThresholdRSRQ {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<u8> for ThresholdSINR {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<Integer> for TimeSinceFailure {
    fn from(value: Integer) -> Self {
        Self(value)
    }
}
impl From<FixedOctetString<4usize>> for TimeStamp {
    fn from(value: FixedOctetString<4usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 4usize]> for TimeStamp {
    fn from(value: [u8; 4usize]) -> Self {
        Self(value.into())
    }
}
impl From<u16> for TimeUEStayedInCell {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<u16> for TimeUEStayedInCellEnhancedGranularity {
    fn from(value: u16) -> Self {
        Self(value)
    }
}
impl From<u8> for TrafficLoadReductionIndication {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
impl From<BitString> for TransportLayerAddress {
    fn from(value: BitString) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<UEAppLayerMeasInfoItem>> for UEAppLayerMeasInfoList {
    fn from(value: SequenceOf<UEAppLayerMeasInfoItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<LastVisitedCellItem>> for UEHistoryInformation {
    fn from(value: SequenceOf<LastVisitedCellItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<UEPagingItem>> for UEPagingList {
    fn from(value: SequenceOf<UEPagingItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<UEPresenceInAreaOfInterestItem>> for UEPresenceInAreaOfInterestList {
    fn from(value: SequenceOf<UEPresenceInAreaOfInterestItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for UERadioCapability {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for UERadioCapability {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for UERadioCapabilityForPagingOfEUTRA {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for UERadioCapabilityForPagingOfEUTRA {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for UERadioCapabilityForPagingOfNBIoT {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for UERadioCapabilityForPagingOfNBIoT {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for UERadioCapabilityForPagingOfNR {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for UERadioCapabilityForPagingOfNR {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for UERadioCapabilityID {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for UERadioCapabilityID {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<UESliceMaximumBitRateItem>> for UESliceMaximumBitRateList {
    fn from(value: SequenceOf<UESliceMaximumBitRateItem>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<5usize>> for ULNASCount {
    fn from(value: FixedBitString<5usize>) -> Self {
        Self(value)
    }
}
impl From<FixedBitString<16usize>> for ULNASMAC {
    fn from(value: FixedBitString<16usize>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<ULNGUUPTNLModifyItem>> for ULNGUUPTNLModifyList {
    fn from(value: SequenceOf<ULNGUUPTNLModifyItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<UPTransportLayerInformationItem>> for UPTransportLayerInformationList {
    fn from(value: SequenceOf<UPTransportLayerInformationItem>) -> Self {
        Self(value)
    }
}
impl From<VisibleString> for URIAddress {
    fn from(value: VisibleString) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<UnavailableGUAMIItem>> for UnavailableGUAMIList {
    fn from(value: SequenceOf<UnavailableGUAMIItem>) -> Self {
        Self(value)
    }
}
impl From<BitString> for UpdateFeedback {
    fn from(value: BitString) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<VolumeTimedReportItem>> for VolumeTimedReportList {
    fn from(value: SequenceOf<VolumeTimedReportItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<WLANMeasConfigNameItem>> for WLANMeasConfigNameList {
    fn from(value: SequenceOf<WLANMeasConfigNameItem>) -> Self {
        Self(value)
    }
}
impl From<OctetString> for WLANName {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for WLANName {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for WarningAreaCoordinates {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for WarningAreaCoordinates {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<OctetString> for WarningMessageContents {
    fn from(value: OctetString) -> Self {
        Self(value)
    }
}
impl From<Vec<u8>> for WarningMessageContents {
    fn from(value: Vec<u8>) -> Self {
        Self(value.into())
    }
}
impl From<FixedOctetString<50usize>> for WarningSecurityInfo {
    fn from(value: FixedOctetString<50usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 50usize]> for WarningSecurityInfo {
    fn from(value: [u8; 50usize]) -> Self {
        Self(value.into())
    }
}
impl From<FixedOctetString<2usize>> for WarningType {
    fn from(value: FixedOctetString<2usize>) -> Self {
        Self(value)
    }
}
impl From<[u8; 2usize]> for WarningType {
    fn from(value: [u8; 2usize]) -> Self {
        Self(value.into())
    }
}
impl From<SequenceOf<XnExtTLAItem>> for XnExtTLAs {
    fn from(value: SequenceOf<XnExtTLAItem>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TransportLayerAddress>> for XnGTPTLAs {
    fn from(value: SequenceOf<TransportLayerAddress>) -> Self {
        Self(value)
    }
}
impl From<SequenceOf<TransportLayerAddress>> for XnTLAs {
    fn from(value: SequenceOf<TransportLayerAddress>) -> Self {
        Self(value)
    }
}
