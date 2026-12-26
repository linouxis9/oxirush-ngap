//! Builds, encodes and decodes a PDU without the macros, with the generated types only.
//!
//! The macros are shorter: see `ngap_build_pdu.rs` and `ngap_extract_ies.rs`.

use oxirush_ngap::aper;
use oxirush_ngap::ngap::*;

fn main() {
    // ── 1. Build an NGSetupResponse by hand ─────────────────────────────────
    //
    // The response has the name, the GUAMIs, the capacity and the PLMNs of the AMF.

    let plmn_identity = PLMNIdentity([0x02, 0xF8, 0x39]);

    // The GUAMI of the AMF.
    let guami = GUAMI {
        plmn_identity,
        // A bit string of up to 64 bits is a number with a length.
        amf_region_id: AMFRegionID::new(1).expect("an AMF Region ID of 8 bits"),
        amf_set_id: AMFSetID::new(1).expect("an AMF Set ID of 10 bits"),
        amf_pointer: AMFPointer::new(0).expect("an AMF Pointer of 6 bits"),
        ie_extensions: None,
    };
    let served_guamis = ServedGUAMIList(vec![ServedGUAMIItem {
        guami,
        backup_amf_name: None,
        ie_extensions: None,
    }]);

    // A PLMN with one slice.
    let slice = SNSSAI {
        sst: SST([1]),
        sd: Some(SD([0x00, 0x00, 0x01])),
        ie_extensions: None,
    };
    let slices = SliceSupportList(vec![SliceSupportItem {
        s_nssai: slice,
        ie_extensions: None,
    }]);
    let plmn_support = PLMNSupportList(vec![PLMNSupportItem {
        plmn_identity,
        slice_support_list: slices,
        ie_extensions: None,
    }]);

    let amf_name = AMFName("amf-1".into());

    // An IE has a number, a criticality and the octets of its value.
    let ies = vec![
        ProtocolIEField {
            id: ID_AMFNAME,
            criticality: Criticality::Reject,
            value: oxirush_ngap::encode(&amf_name)
                .expect("encode AMF name")
                .into(),
        },
        ProtocolIEField {
            id: ID_SERVED_GUAMILIST,
            criticality: Criticality::Reject,
            value: oxirush_ngap::encode(&served_guamis)
                .expect("encode served GUAMIs")
                .into(),
        },
        ProtocolIEField {
            id: ID_RELATIVE_AMFCAPACITY,
            criticality: Criticality::Ignore,
            value: oxirush_ngap::encode(&RelativeAMFCapacity(255))
                .expect("encode AMF capacity")
                .into(),
        },
        ProtocolIEField {
            id: ID_PLMNSUPPORT_LIST,
            criticality: Criticality::Reject,
            value: oxirush_ngap::encode(&plmn_support)
                .expect("encode PLMN support")
                .into(),
        },
    ];
    let response = NGSetupResponse {
        protocol_ies: ProtocolIEContainer(ies),
    };

    // The PDU has the direction, the procedure code and the octets of the message.
    let pdu = NGAPPDU::successfulOutcome(SuccessfulOutcome {
        procedure_code: ID_NGSETUP,
        criticality: Criticality::Reject,
        value: oxirush_ngap::encode(&response)
            .expect("encode NG Setup Response")
            .into(),
    });

    // ── 2. Encode to APER ───────────────────────────────────────────────────
    // `pdu.encode()` does the same.

    let aper_bytes = aper::encode(&pdu).expect("APER encode failed");

    println!("Encoded NGSetupResponse: {} bytes", aper_bytes.len());

    // ── 3. Decode from APER ─────────────────────────────────────────────────
    // `NGAPPDU::decode(&aper_bytes)` does the same.

    // The PDU borrows its octets from `aper_bytes`.
    let decoded: NGAPPDU = aper::decode(&aper_bytes).expect("APER decode failed");

    assert!(decoded.check().expect("check NG setup response").is_empty());
    println!("\n=== Decoded: {decoded} ===");
    println!(
        "Message: {:?}, Direction: {}\n",
        decoded.kind(),
        decoded.direction()
    );

    // ── 4. Inspect the decoded PDU and its typed open values ────────────────
    //
    // Match the direction, decode the message, then decode each known IE.

    match &decoded {
        NGAPPDU::successfulOutcome(outcome) => {
            println!("Type:           SuccessfulOutcome");
            println!("Procedure code: {}", outcome.procedure_code.0);
            println!("Criticality:    {:?}", outcome.criticality);

            let response: NGSetupResponse =
                oxirush_ngap::decode(&outcome.value).expect("decode NG Setup Response");

            assert_eq!(response.protocol_ies.0.len(), 4);
            for ie in &response.protocol_ies.0 {
                match ie.id {
                    ID_AMFNAME => {
                        let name: AMFName =
                            oxirush_ngap::decode(&ie.value).expect("decode AMF name");
                        println!("AMF Name:       {}", name.0);
                    }

                    ID_RELATIVE_AMFCAPACITY => {
                        let capacity: RelativeAMFCapacity =
                            oxirush_ngap::decode(&ie.value).expect("decode AMF capacity");

                        println!("AMF Capacity:   {}", capacity.0);
                    }

                    ID_SERVED_GUAMILIST => {
                        let list: ServedGUAMIList =
                            oxirush_ngap::decode(&ie.value).expect("decode served GUAMIs");

                        println!("Served GUAMIs:  {} entries", list.0.len());
                        for item in &list.0 {
                            let plmn = &item.guami.plmn_identity.0;
                            let plmn_hex: String =
                                plmn.iter().map(|b| format!("{b:02x}")).collect();
                            println!("  PLMN: {plmn_hex}");
                        }
                    }

                    ID_PLMNSUPPORT_LIST => {
                        let list: PLMNSupportList =
                            oxirush_ngap::decode(&ie.value).expect("decode PLMN support");

                        println!("PLMN Support:   {} entries", list.0.len());
                        for item in &list.0 {
                            let plmn = &item.plmn_identity.0;
                            let plmn_hex: String =
                                plmn.iter().map(|b| format!("{b:02x}")).collect();
                            let slices = item.slice_support_list.0.len();
                            println!("  PLMN: {plmn_hex}, slices: {slices}");
                        }
                    }

                    _ => println!("  (other IE: id={})", ie.id.0),
                }
            }
        }
        _ => println!("Unexpected PDU type"),
    }

    // ── 5. Verify round-trip ────────────────────────────────────────────────

    let re_encoded = decoded.encode().expect("re-encode failed");
    assert_eq!(aper_bytes, re_encoded, "Round-trip mismatch!");

    println!("\nRound-trip OK ({} bytes)", re_encoded.len());
}
