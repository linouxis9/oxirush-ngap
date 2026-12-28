//! Builds, encodes and decodes a PDU without the macros, with the generated types only.
//!
//! The macros are shorter: see `ngap_build_pdu.rs` and `ngap_extract_ies.rs`.

use oxirush_ngap::ngap::*;
use oxirush_ngap::{Error, decode, encode};

fn main() -> Result<(), Error> {
    // The response has the name, the GUAMIs, the capacity and the PLMNs of the AMF.
    let plmn_identity = PLMNIdentity([0x02, 0xF8, 0x39]);
    let guami = GUAMI {
        plmn_identity,
        // A bit string of up to 64 bits is a number with a length.
        amf_region_id: AMFRegionID::new(1)?,
        amf_set_id: AMFSetID::new(1)?,
        amf_pointer: AMFPointer::new(0)?,
        ie_extensions: None,
    };
    let served_guamis = ServedGUAMIList(vec![ServedGUAMIItem::new(guami)]);
    let slice = SNSSAI {
        sd: Some(SD([0x00, 0x00, 0x01])),
        ..SNSSAI::new(1)
    };
    let slices = vec![SliceSupportItem::new(slice)];
    let plmn_support = PLMNSupportList(vec![PLMNSupportItem::new(plmn_identity, slices)]);

    // An IE has a number, a criticality and the octets of its value.
    let ies = vec![
        ProtocolIEField {
            id: ID_AMFNAME,
            criticality: Criticality::Reject,
            value: encode(&AMFName("amf-1".into()))?.into(),
        },
        ProtocolIEField {
            id: ID_SERVED_GUAMILIST,
            criticality: Criticality::Reject,
            value: encode(&served_guamis)?.into(),
        },
        ProtocolIEField {
            id: ID_RELATIVE_AMFCAPACITY,
            criticality: Criticality::Ignore,
            value: encode(&RelativeAMFCapacity(255))?.into(),
        },
        ProtocolIEField {
            id: ID_PLMNSUPPORT_LIST,
            criticality: Criticality::Reject,
            value: encode(&plmn_support)?.into(),
        },
    ];
    let response = NGSetupResponse {
        protocol_ies: ProtocolIEContainer(ies),
    };

    // The PDU has the direction, the procedure code and the octets of the message.
    let pdu = NGAPPDU::successfulOutcome(SuccessfulOutcome {
        procedure_code: ID_NGSETUP,
        criticality: Criticality::Reject,
        value: encode(&response)?.into(),
    });
    // `pdu.encode()` does the same.
    let octets = encode(&pdu)?;
    println!("Encoded NGSetupResponse: {} octets", octets.len());

    // `NGAPPDU::decode(&octets)` does the same. The PDU borrows from `octets`.
    let decoded: NGAPPDU = decode(&octets)?;
    assert!(decoded.check()?.is_empty());
    println!("Decoded: {decoded}");

    // Match the direction, decode the message, then decode each known IE.
    let NGAPPDU::successfulOutcome(outcome) = &decoded else {
        println!("Another direction: {}", decoded.direction());
        return Ok(());
    };
    println!("Procedure code: {}", outcome.procedure_code.0);
    println!("Criticality:    {:?}", outcome.criticality);
    let response: NGSetupResponse = decode(&outcome.value)?;
    assert_eq!(response.protocol_ies.0.len(), 4);
    for ie in &response.protocol_ies.0 {
        match ie.id {
            ID_AMFNAME => {
                let name: AMFName = decode(&ie.value)?;
                println!("AMF Name:       {}", name.0);
            }
            ID_RELATIVE_AMFCAPACITY => {
                let capacity: RelativeAMFCapacity = decode(&ie.value)?;
                println!("AMF Capacity:   {}", capacity.0);
            }
            ID_SERVED_GUAMILIST => {
                let list: ServedGUAMIList = decode(&ie.value)?;
                for item in &list.0 {
                    println!("Served GUAMI:   PLMN {}", item.guami.plmn_identity);
                }
            }
            ID_PLMNSUPPORT_LIST => {
                let list: PLMNSupportList = decode(&ie.value)?;
                for item in &list.0 {
                    let slices = item.slice_support_list.0.len();
                    println!("PLMN Support:   {}, slices: {slices}", item.plmn_identity);
                }
            }
            _ => println!("Another IE:     {}", ie.id.0),
        }
    }

    assert_eq!(decoded.encode()?, octets);
    Ok(())
}
