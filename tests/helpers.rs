//! The helpers that build the values that a program of NGAP writes most from their
//! parts, and what they refuse, and the conversions of the identities.

use oxirush_ngap::ErrorKind;
use oxirush_ngap::aper::{BitString, Bits};
use oxirush_ngap::helpers::*;
use oxirush_ngap::identity::{EpsBearerId, Guti5g, PduSessionId, Plmn, STmsi5g, Tai5gs};
use oxirush_ngap::ngap::*;
use oxirush_ngap::{Error, build_ngap, ie};

/// TS 38.413 clauses 9.3.3.3, 9.3.3.5, 9.3.3.11 and 9.3.3.20.
#[test]
fn an_identity_converts_to_the_value_of_ngap() {
    let network = Plmn::new("310", "410").unwrap();
    let area = Tai5gs::new(network, 0x01_0203).unwrap();
    let written = TAI::from(area);
    assert_eq!(written.plmn_identity.0, [0x13, 0x40, 0x01]);
    assert_eq!(written.tac, TAC([1, 2, 3]));
    assert_eq!(Tai5gs::try_from(written), Ok(area));

    let guti = Guti5g::new(network, 0xca, 0x3ff, 1, 0xdead_beef).unwrap();
    assert_eq!(GUAMI::from(guti), guami(network, 0xca, 0x3ff, 1).unwrap());
    let id = guti.s_tmsi();
    let written = FiveGSTMSI::from(id);
    assert_eq!(written.amf_set_id.0, Bits::new(0x3ff, 10).unwrap());
    assert_eq!(written.amf_pointer.0, Bits::new(1, 6).unwrap());
    assert_eq!(written.five_g_tmsi, FiveGTMSI([0xde, 0xad, 0xbe, 0xef]));
    assert_eq!(STmsi5g::try_from(written), Ok(id));

    let (session, bearer) = (PduSessionId(5), EpsBearerId(6));
    let item = PDUSessionResourceItemCxtRelReq::new(session);
    assert_eq!(item.pdu_session_id, PDUSessionID(5));
    assert_eq!(PduSessionId::from(item.pdu_session_id), session);
    assert_eq!(EpsBearerId::try_from(ERABID::from(bearer)), Ok(bearer));

    // An IE takes them too
    let pdu = build_ngap!(InitialUEMessage, FiveG_S_TMSI(id)).unwrap();
    assert_eq!(pdu.ie::<ie::FiveG_S_TMSI>(), Ok(id.into()));
}

#[test]
fn a_value_that_is_no_identity_does_not_convert() {
    let area = TAI::new(PLMNIdentity([0x02, 0xf8, 0xf9]), [0, 0, 1]);
    assert_eq!(Tai5gs::try_from(area).unwrap_err().member, "mnc");
    // Wider than the field, also once it is cut to 16 or 8 bits
    let id = |set, pointer| {
        FiveGSTMSI::new(
            AMFSetID(Bits::new(set, 64).unwrap()),
            AMFPointer(Bits::new(pointer, 64).unwrap()),
            1,
        )
    };
    assert_eq!(STmsi5g::try_from(id(1, 1)).unwrap().tmsi(), 1);
    let error = STmsi5g::try_from(id(0x1_0001, 1)).unwrap_err();
    assert_eq!(error.member, "amf-set-id");
    let error = STmsi5g::try_from(id(1, 0x101)).unwrap_err();
    assert_eq!(error.member, "amf-pointer");
    let error = EpsBearerId::try_from(ERABID(256)).unwrap_err();
    assert_eq!(error.to_string(), "the E-RAB ID 256 does not fit in 8 bits");
}

#[test]
fn an_argument_that_a_helper_does_not_take_is_an_error_and_no_panic() {
    let network = || Plmn::new("208", "93").unwrap();

    // What was cut short: an AMF Set ID over 10 bits and an AMF Pointer over 6
    // (TS 38.413 clauses 9.3.3.12 and 9.3.3.19), a gNB ID over the bits that it is given,
    // 22 to 32 (clause 9.3.1.6), a cell over the bits that follow them in an NR Cell
    // Identity of 36 (clause 9.3.1.7).
    let cut_short = [
        guami(network(), 1, 2000, 0).unwrap_err(),
        guami(network(), 1, 1, 70).unwrap_err(),
        global_gnb_id(network(), 0x1ff_ffff, 24).unwrap_err(),
        global_gnb_id(network(), 1, 33).unwrap_err(),
        nr_cgi(network(), 0x1ff_ffff, 24, 1).unwrap_err(),
        nr_cgi(network(), 1, 24, 0x1000).unwrap_err(),
    ];
    for error in &cut_short {
        assert_eq!(error.kind(), ErrorKind::Argument, "{error}");
        assert!(std::error::Error::source(error).is_none());
    }
    assert_eq!(
        cut_short[0].to_string(),
        "the AMF Set ID 2000 does not fit in 10 bits"
    );
}

/// TS 38.413 clause 9.3.1.56: ENUMERATED (1s, 2s, 5s, 10s, 20s, 60s, ...).
#[test]
fn a_time_to_wait_is_its_seconds() {
    let seconds = [
        TimeToWait::v1s,
        TimeToWait::v2s,
        TimeToWait::v5s,
        TimeToWait::v10s,
        TimeToWait::v20s,
        TimeToWait::v60s,
    ]
    .map(TimeToWait::seconds);
    assert_eq!(seconds, [1, 2, 5, 10, 20, 60]);
}

/// Each alternative of an ng-eNB ID of TS 38.413 clause 9.3.1.8 has its bits, the
/// leftmost of the E-UTRA Cell Identity, and the cell the rest of the 28.
#[test]
fn each_ng_enb_id_has_its_bits_and_the_cell_the_rest() {
    let network = Plmn::new("208", "93").unwrap();
    for (ng_enb, bits) in [
        (NgENBID::macroNgENB_ID as fn(Bits) -> NgENBID, 20),
        (NgENBID::shortMacroNgENB_ID, 18),
        (NgENBID::longMacroNgENB_ID, 21),
    ] {
        for width in (0..=64).filter(|width| *width != bits) {
            let error = eutra_cgi(network, &ng_enb(Bits::low(1, width)), 0).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::Argument, "{width} bits");
        }
        let id = ng_enb(Bits::new(1, bits).unwrap());
        let cell = (1u16 << (28 - bits)) - 1;
        let cgi = eutra_cgi(network, &id, cell).unwrap();
        assert_eq!(
            cgi.eutra_cell_identity.0.value(),
            (1 << (28 - bits)) | u64::from(cell)
        );
        assert_eq!(
            eutra_cgi(network, &id, cell + 1).unwrap_err().to_string(),
            format!(
                "the cell number {} does not fit in {} bits",
                cell + 1,
                28 - bits
            )
        );
    }
    let id = NgENBID::macroNgENB_ID(Bits::new(1, 22).unwrap());
    assert_eq!(
        eutra_cgi(network, &id, 7).unwrap_err().to_string(),
        "invalid macroNgENB-ID: expected 20 bits, found 22"
    );
}

#[test]
fn common_identifiers_have_the_required_widths() {
    let plmn = Plmn::new("208", "93").unwrap();
    // The 24-bit gNB ID and the 12-bit cell: a 36-bit NR cell identity,
    // octet-aligned after the PLMN (X.691 (02/2021) §16.10).
    let cgi = nr_cgi(plmn, 0xab_cdef, 24, 0x123).unwrap();
    assert_eq!(
        cgi.nr_cell_identity.0,
        Bits::new(0xa_bcde_f123, 36).unwrap()
    );
    assert_eq!(
        oxirush_aper::encode(&cgi).unwrap(),
        [0x00, 0x02, 0xf8, 0x39, 0xab, 0xcd, 0xef, 0x12, 0x30]
    );
    let gnb = global_gnb_id(plmn, 0xab_cdef, 24).unwrap();
    let GNBID::gNB_ID(bits) = gnb.gnb_id else {
        panic!("expected gNB ID");
    };
    assert_eq!(bits, Bits::new(0xab_cdef, 24).unwrap());
    // The gNB ID is the leftmost bits whatever its length: 22 leave 14 for the cell,
    // 32 leave 4.
    let short = nr_cgi(plmn, 0x3f_ffff, 22, 0x2abc).unwrap();
    assert_eq!(
        short.nr_cell_identity.0,
        Bits::new(0x3f_ffff << 14 | 0x2abc, 36).unwrap()
    );
    let long = nr_cgi(plmn, 0xffff_ffff, 32, 0xa).unwrap();
    assert_eq!(
        long.nr_cell_identity.0,
        Bits::new(0xf_ffff_fffa, 36).unwrap()
    );
    let GNBID::gNB_ID(bits) = global_gnb_id(plmn, 1, 22).unwrap().gnb_id else {
        panic!("expected gNB ID");
    };
    assert_eq!((bits.value(), bits.len()), (1, 22));
}

#[test]
fn a_number_that_does_not_fit_its_field_is_an_error_and_is_not_cut_short() {
    let network = || Plmn::new("208", "93").unwrap();
    let argument = |error: Error| {
        assert_eq!(error.kind(), ErrorKind::Argument);
        error.to_string()
    };

    // An AMF Set ID of 10 bits and an AMF Pointer of 6: the last value of each,
    // and the one after it.
    let amf = guami(network(), 0xff, 1023, 63).unwrap();
    assert_eq!(
        (amf.amf_region_id.0.value(), amf.amf_region_id.0.len()),
        (0xff, 8)
    );
    assert_eq!(
        (amf.amf_set_id.0.value(), amf.amf_set_id.0.len()),
        (1023, 10)
    );
    assert_eq!(
        (amf.amf_pointer.0.value(), amf.amf_pointer.0.len()),
        (63, 6)
    );
    assert_eq!(
        argument(guami(network(), 1, 1024, 0).unwrap_err()),
        "the AMF Set ID 1024 does not fit in 10 bits"
    );
    assert_eq!(
        argument(guami(network(), 1, 1, 64).unwrap_err()),
        "the AMF Pointer 64 does not fit in 6 bits"
    );

    // A gNB ID of 24 bits, alone and before the 12 bits of a cell.
    assert!(global_gnb_id(network(), 0xff_ffff, 24).is_ok());
    assert_eq!(
        argument(global_gnb_id(network(), 0x100_0000, 24).unwrap_err()),
        "the gNB ID 16777216 does not fit in 24 bits"
    );
    assert!(nr_cgi(network(), 0xff_ffff, 24, 0xfff).is_ok());
    assert_eq!(
        argument(nr_cgi(network(), 0x100_0000, 24, 1).unwrap_err()),
        "the gNB ID 16777216 does not fit in 24 bits"
    );
    assert_eq!(
        argument(nr_cgi(network(), 1, 24, 0x1000).unwrap_err()),
        "the cell number 4096 does not fit in 12 bits"
    );
    assert_eq!(
        argument(nr_cgi(network(), 1, 32, 0x10).unwrap_err()),
        "the cell number 16 does not fit in 4 bits"
    );
    // A length that a gNB ID does not have.
    for length in [0, 21, 33] {
        assert_eq!(
            argument(global_gnb_id(network(), 1, length).unwrap_err()),
            format!("invalid gNB ID: expected 22 to 32 bits, found {length}")
        );
        assert!(nr_cgi(network(), 1, length, 1).is_err());
    }
}

/// The octets of the NAS UE security capability IE lead with algorithm 0,
/// which the bitmaps of NGAP leave out (TS 24.501 §9.11.3.54, TS 38.413
/// §9.3.1.86): every other algorithm of the four octets is kept.
#[test]
fn security_capabilities_keep_every_algorithm_of_the_nas_octets() {
    // 5G-EA0, 128-NEA1, 128-NEA2 and 5G-EA7; 128-NIA2; EEA0, 128-EEA1 and
    // EEA4 to EEA7; 128-EIA2 and EIA4 to EIA7.
    let capabilities = ue_security_capabilities(&[0xe1, 0x20, 0xcf, 0x2f]);
    let octets = |bits: &BitString| (bits.len(), bits.as_octets().to_vec());
    assert_eq!(
        octets(&capabilities.nr_encryption_algorithms.0),
        (16, vec![0xc2, 0x00])
    );
    assert_eq!(
        octets(&capabilities.nr_integrity_protection_algorithms.0),
        (16, vec![0x40, 0x00])
    );
    assert_eq!(
        octets(&capabilities.eutra_encryption_algorithms.0),
        (16, vec![0x9e, 0x00])
    );
    assert_eq!(
        octets(&capabilities.eutra_integrity_protection_algorithms.0),
        (16, vec![0x5e, 0x00])
    );
    // Without the E-UTRA octets, the E-UTRA bitmaps have no algorithm:
    // EEA0 and EIA0 alone.
    let capabilities = ue_security_capabilities(&[0xf0, 0xf0]);
    assert_eq!(
        octets(&capabilities.nr_encryption_algorithms.0),
        (16, vec![0xe0, 0x00])
    );
    assert_eq!(
        octets(&capabilities.eutra_integrity_protection_algorithms.0),
        (16, vec![0x00, 0x00])
    );
    assert_eq!(
        ue_security_capabilities(&[]),
        ue_security_capabilities(&[0; 4])
    );
}

#[test]
fn pdu_encode_decode_round_trip() {
    let pdu = build_ngap!(IGNORE UEContextReleaseRequest,
        REJECT AMF_UE_NGAP_ID(1u64),
        REJECT RAN_UE_NGAP_ID(7u32),
        IGNORE Cause(Cause::radioNetwork(CauseRadioNetwork::user_inactivity)),
    )
    .expect("build PDU");
    let bytes = pdu.encode().expect("encode PDU");
    let decoded = NGAPPDU::decode(&bytes).expect("decode PDU");
    assert_eq!(pdu, decoded);
    assert_eq!(
        decoded.kind(),
        oxirush_ngap::NgapPduKind::UEContextReleaseRequest
    );
    assert_eq!(decoded.direction(), oxirush_ngap::Direction::Initiating);
}

#[test]
fn an_ip_address_is_a_transport_layer_address() {
    use std::net::{Ipv4Addr, Ipv6Addr};
    let (v4, v6) = (Ipv4Addr::new(10, 0, 0, 1), Ipv6Addr::LOCALHOST);
    let both = TransportLayerAddress::from((v4, v6));
    assert_eq!(both.ip_addresses(), (Some(v4), Some(v6)));
    // The extension bit and the length less one, 1 to 160, then the octets
    let four = oxirush_ngap::encode(&TransportLayerAddress::from(v4)).unwrap();
    assert_eq!(four, [0x0f, 0x80, 10, 0, 0, 1]);
}
