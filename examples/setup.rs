//! A gNB and an AMF over SCTP: the NG setup, then the first NAS message of a UE and its answer.
//!
//! Run it with `cargo run --example setup --features sctp`. It needs Linux with SCTP:
//! `sudo modprobe sctp`.

use std::error::Error;
use std::net::SocketAddr;

use oxirush_ngap::connection::{Connection, Listener};
use oxirush_ngap::helpers::{global_gnb_id, guami, nr_cgi, plmn, s_nssai, tai};
use oxirush_ngap::{NgapPduKind, build_ngap, extract_ngap_ies, ngap::*};

/// A REGISTRATION REQUEST with the SUCI of a test subscriber, and the algorithms of the UE.
const REGISTRATION_REQUEST: &[u8] = &[
    0x7e, 0x00, 0x41, 0x79, 0x00, 0x0d, 0x01, 0x02, 0xf8, 0x39, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x10, 0x02, 0x2e, 0x02, 0xa0, 0x20,
];

/// An IDENTITY REQUEST for the SUCI.
const IDENTITY_REQUEST: &[u8] = &[0x7e, 0x00, 0x5b, 0x01];

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    // A real AMF listens on `oxirush_ngap::PORT`. With port 0, the kernel chooses a free one.
    let listener = Listener::bind("127.0.0.1:0".parse()?)?;
    let address = listener.socket().local_addr()?;
    tokio::try_join!(amf(listener), gnb(address))?;
    Ok(())
}

/// Answers one gNB until the gNB leaves.
async fn amf(listener: Listener) -> Result<(), Box<dyn Error>> {
    let (gnb, _address) = listener.accept().await?;
    let mut octets = Vec::new();
    while let Some(pdu) = gnb.recv(&mut octets).await? {
        println!("AMF: {pdu}");
        match pdu.kind() {
            NgapPduKind::NGSetupRequest => gnb.send(&setup_response()?).await?,
            NgapPduKind::InitialUEMessage => {
                extract_ngap_ies!(pdu, InitialUEMessage, req ran_id: u32 = RAN_UE_NGAP_ID(id));
                let answer = build_ngap!(
                    DownlinkNASTransport,
                    AMF_UE_NGAP_ID(1u64),
                    RAN_UE_NGAP_ID(ran_id),
                    NAS_PDU(IDENTITY_REQUEST),
                )?;
                gnb.send(&answer).await?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Sets up the interface, sends the message of a UE, and leaves after the answer.
async fn gnb(address: SocketAddr) -> Result<(), Box<dyn Error>> {
    let amf = Connection::connect(address).await?;
    amf.send(&setup_request()?).await?;
    let mut octets = Vec::new();
    while let Some(pdu) = amf.recv(&mut octets).await? {
        println!("gNB: {pdu}");
        match pdu.kind() {
            NgapPduKind::NGSetupResponse => amf.send(&initial_ue_message()?).await?,
            _ => break,
        }
    }
    Ok(())
}

fn setup_request() -> Result<NGAPPDU<'static>, oxirush_ngap::Error> {
    let network = plmn("208", "93")?;
    let area = SupportedTAItem {
        tac: TAC([0, 0, 1]),
        broadcast_plmn_list: BroadcastPLMNList(vec![BroadcastPLMNItem {
            plmn_identity: network,
            tai_slice_support_list: slices()?,
            ie_extensions: None,
        }]),
        ie_extensions: None,
    };
    build_ngap!(
        NGSetupRequest,
        GlobalRANNodeID(GlobalRANNodeID::globalGNB_ID(global_gnb_id(
            network, 1, 24
        )?)),
        SupportedTAList(SupportedTAList(vec![area])),
        DefaultPagingDRX(PagingDRX::v128),
    )
}

fn setup_response() -> Result<NGAPPDU<'static>, oxirush_ngap::Error> {
    let network = plmn("208", "93")?;
    build_ngap!(
        NGSetupResponse,
        AMFName("amf-1"),
        ServedGUAMIList(ServedGUAMIList(vec![ServedGUAMIItem {
            guami: guami(network, 1, 1, 0)?,
            backup_amf_name: None,
            ie_extensions: None,
        }])),
        RelativeAMFCapacity(RelativeAMFCapacity(255)),
        PLMNSupportList(PLMNSupportList(vec![PLMNSupportItem {
            plmn_identity: network,
            slice_support_list: slices()?,
            ie_extensions: None,
        }])),
    )
}

fn initial_ue_message() -> Result<NGAPPDU<'static>, oxirush_ngap::Error> {
    let network = plmn("208", "93")?;
    let location = UserLocationInformationNR {
        nr_cgi: nr_cgi(network, 1, 24, 1)?,
        tai: tai(network, [0, 0, 1]),
        time_stamp: None,
        ie_extensions: None,
    };
    build_ngap!(
        InitialUEMessage,
        RAN_UE_NGAP_ID(7u32),
        NAS_PDU(REGISTRATION_REQUEST),
        UserLocationInformation(UserLocationInformation::userLocationInformationNR(location)),
        RRCEstablishmentCause(RRCEstablishmentCause::mo_Signalling),
    )
}

fn slices() -> Result<SliceSupportList, oxirush_ngap::Error> {
    Ok(SliceSupportList(vec![SliceSupportItem {
        s_nssai: s_nssai(1, None),
        ie_extensions: None,
    }]))
}
