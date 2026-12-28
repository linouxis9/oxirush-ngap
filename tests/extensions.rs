//! Check extension fields and strict node name constraints in NGAP messages.

use oxirush_ngap::Criticality::{Ignore, Reject};
use oxirush_ngap::helpers::*;
use oxirush_ngap::identity::Plmn;
use oxirush_ngap::{Criticality, Deviation, Error, answer, aper, build_ngap, ngap::*};

/// An identifier that no IE has.
const UNKNOWN: u16 = 65000;

fn extension(
    id: u16,
    criticality: Criticality,
    value: &[u8],
) -> Option<ProtocolExtensionContainer<'static>> {
    Some(ProtocolExtensionContainer(vec![ProtocolExtensionField {
        id: ProtocolExtensionID(id),
        criticality,
        extension_value: value.to_vec().into(),
    }]))
}

/// These PDUs have valid outer structure. Only checking the values can find an extension error.
fn checked(pdu: &NGAPPDU<'_>) -> Result<Vec<Deviation>, Error> {
    let octets = pdu.encode()?;
    let received = NGAPPDU::decode(&octets)?;
    assert_eq!(received.check_structure()?, []);
    received.check()
}

fn told(deviations: &[Deviation]) -> Vec<String> {
    deviations.iter().map(Deviation::to_string).collect()
}

fn slice(sst: u8) -> SliceSupportItem {
    SliceSupportItem {
        s_nssai: s_nssai(sst, None),
        ie_extensions: None,
    }
}

fn setup(
    name: &str,
    extensions: Option<ProtocolExtensionContainer<'static>>,
) -> Result<NGAPPDU<'static>, Error> {
    let network = PLMNIdentity::from(Plmn::new("310", "410")?);
    let broadcast = BroadcastPLMNItem {
        plmn_identity: network,
        tai_slice_support_list: SliceSupportList(vec![slice(1)]),
        ie_extensions: extensions,
    };
    let area = SupportedTAItem {
        tac: TAC([0, 0, 1]),
        broadcast_plmn_list: BroadcastPLMNList(vec![broadcast]),
        ie_extensions: None,
    };
    let node = ExtendedRANNodeName {
        ran_node_name_visible_string: None,
        ran_node_name_utf8_string: Some(name.into()),
        ie_extensions: None,
    };
    build_ngap!(
        NGSetupRequest,
        GlobalRANNodeID(global_gnb_id(network, 123, 24)?),
        SupportedTAList(SupportedTAList(vec![area])),
        DefaultPagingDRX(PagingDRX::v128),
        Extended_RANNodeName(node),
    )
}

// TS 38.413 §9.4.1 and §10.3.6. Compare known IDs in object set order.
#[test]
fn broadcast_plmn_extensions_follow_object_set_order() -> Result<(), Error> {
    let npn = ProtocolExtensionField {
        id: ProtocolExtensionID(258),
        criticality: Reject,
        extension_value: aper::encode(&NPNSupport::sNPN(NID::new(1)?))?.into(),
    };
    let list = ProtocolExtensionField {
        id: ProtocolExtensionID(271),
        criticality: Reject,
        extension_value: aper::encode(&ExtendedSliceSupportList(vec![slice(2)]))?.into(),
    };
    let unknown = ProtocolExtensionField {
        id: ProtocolExtensionID(UNKNOWN),
        criticality: Ignore,
        extension_value: vec![0xcc].into(),
    };
    let check = |items| checked(&setup("gNB", Some(ProtocolExtensionContainer(items)))?);
    assert!(check(vec![npn.clone(), list.clone()])?.is_empty());
    let reversed = check(vec![list.clone(), npn.clone()])?;
    assert!(
        matches!(
            reversed.as_slice(),
            [Deviation::InExtensions {
                extended: "BroadcastPLMNItem",
                ie: (102, "SupportedTAList", 1),
                extension,
            }] if matches!(**extension, Deviation::OutOfOrder {
                id: 258,
                position: 1,
                after: 271,
                ..
            })
        ),
        "{reversed:?}"
    );
    assert_eq!(
        reversed[0].cause(),
        Some(CauseProtocol::abstract_syntax_error_falsely_constructed_message)
    );
    let separated = check(vec![npn, unknown, list])?;
    assert_eq!(separated.len(), 1);
    assert_eq!(separated[0].ie(), Some((UNKNOWN, Ignore)));
    assert!(!separated[0].rejects());
    Ok(())
}

#[test]
fn node_name_limits_count_characters_and_per_counts_octets() -> Result<(), Error> {
    for (count, valid) in [(0, false), (1, true), (150, true), (151, false)] {
        let text = "é".repeat(count);
        let name = RANNodeNameUTF8String::from(text.as_str());
        let octets = aper::encode(&name)?;
        assert_eq!(aper::decode_strict::<RANNodeNameUTF8String>(&octets)?, name);
        if count == 150 {
            assert_eq!(octets[..2], [0x81, 0x2c]); // 300 UTF-8 octets
        }
        let amf = AMFNameUTF8String::from(text.as_str());
        let aiotf = AIOTFNameUTF8String::from(text.as_str());
        assert_eq!(aper::encode_strict(&name).is_ok(), valid, "{count}");
        assert_eq!(aper::encode_strict(&amf).is_ok(), valid, "{count}");
        assert_eq!(aper::encode_strict(&aiotf).is_ok(), valid, "{count}");
        let deviations = checked(&setup(&text, None)?)?;
        if valid {
            assert!(deviations.is_empty(), "{deviations:?}");
        } else {
            assert_eq!(deviations.len(), 1);
            assert_eq!(deviations[0].cause(), None);
            assert!(matches!(
                deviations.as_slice(),
                [Deviation::OutsideRoot {
                    id: 273,
                    criticality: Ignore,
                    ..
                }]
            ));
        }
    }
    Ok(())
}

/// UserLocationInformationNR assigns Reject criticality to the NID.
const NID: (u16, &[u8]) = (263, &[0, 0, 0, 0, 0, 0x10]);

/// An INITIAL UE MESSAGE with these extensions in its UserLocationInformationNR, and in the
/// TAI in it. TAI-ExtIEs has no IE.
fn initial(
    of_location: Option<ProtocolExtensionContainer<'static>>,
    of_tai: Option<ProtocolExtensionContainer<'static>>,
) -> Result<NGAPPDU<'static>, Error> {
    let network = Plmn::new("208", "93")?;
    let location = UserLocationInformationNR {
        nr_cgi: nr_cgi(network, 0x123456, 24, 1)?,
        tai: TAI {
            ie_extensions: of_tai,
            ..TAI::new(network, [0, 0, 1])
        },
        time_stamp: None,
        ie_extensions: of_location,
    };
    build_ngap!(
        InitialUEMessage,
        RAN_UE_NGAP_ID(7u32),
        NAS_PDU(vec![0x7e, 0, 0x41]),
        UserLocationInformation(UserLocationInformation::userLocationInformationNR(location)),
        RRCEstablishmentCause(RRCEstablishmentCause::mo_Signalling),
    )
}

#[test]
fn an_assigned_nid_is_accepted() -> Result<(), Error> {
    assert_eq!(checked(&initial(None, None)?)?, []);
    assert_eq!(
        checked(&initial(extension(NID.0, Reject, NID.1), None)?)?,
        []
    );
    Ok(())
}

#[test]
fn an_extension_with_another_criticality_is_reported() -> Result<(), Error> {
    let deviations = checked(&initial(extension(NID.0, Ignore, NID.1), None)?)?;
    assert_eq!(
        told(&deviations),
        [
            "in the extensions of UserLocationInformationNR of UserLocationInformation (IE 121), at \
          position 2: the criticality of NID (IE 263), at position 0, is ignore, and the \
          extension set assigns it reject"
        ]
    );
    Ok(())
}

#[test]
fn a_duplicate_extension_reports_both_positions() -> Result<(), Error> {
    let mut twice = extension(NID.0, Reject, NID.1).unwrap();
    twice.0.push(twice.0[0].clone());
    let deviations = checked(&initial(Some(twice), None)?)?;
    assert_eq!(
        told(&deviations),
        [
            "in the extensions of UserLocationInformationNR of UserLocationInformation (IE 121), at \
             position 2: NID (IE 263), at position 1, is also at position 0"
        ]
    );
    assert!(deviations[0].rejects());
    Ok(())
}

/// The receiver acts on the criticality of an unknown extension.
#[test]
fn unknown_extensions_follow_their_received_criticality() -> Result<(), Error> {
    for (criticality, rejects) in [(Reject, true), (Ignore, false)] {
        let deviations = checked(&initial(None, extension(UNKNOWN, criticality, &[0]))?)?;
        assert_eq!(
            told(&deviations),
            [
                "in the extensions of TAI of UserLocationInformation (IE 121), at position 2: IE \
              65000, at position 0, is not an IE of the extension set, nor of the protocol"
            ]
        );
        assert_eq!(deviations[0].rejects(), rejects);
        assert_eq!(deviations[0].ie(), Some((UNKNOWN, criticality)));
    }
    // The NID is an IE of another type
    let deviations = checked(&initial(None, extension(NID.0, Reject, NID.1))?)?;
    assert_eq!(
        told(&deviations),
        [
            "in the extensions of TAI of UserLocationInformation (IE 121), at position 2: NID (IE \
          263), at position 0, is not an IE of the extension set"
        ]
    );
    Ok(())
}

/// The one IE of `choice-Extensions`. Cause-ExtIEs has no IE.
#[test]
fn a_choice_extension_is_checked_against_its_set() -> Result<(), Error> {
    let field = ProtocolIEField {
        id: ProtocolIEID(UNKNOWN),
        criticality: Reject,
        value: vec![0].into(),
    };
    let pdu = build_ngap!(ErrorIndication, Cause(Cause::choice_Extensions(field)))?;
    let deviations = checked(&pdu)?;
    assert!(matches!(
        deviations.first(),
        Some(Deviation::UnknownChoice {
            id: 15,
            criticality: Ignore,
            extension: UNKNOWN,
            ..
        })
    ));
    assert_eq!(
        told(&deviations[1..]),
        [
            "in the extensions of Cause (IE 15), at position 0: IE 65000, at position 0, is not an \
          IE of the extension set, nor of the protocol"
        ]
    );
    assert!(!deviations[0].rejects());
    assert!(deviations[1].rejects());
    Ok(())
}

/// A receiver cannot apply a reset whose only alternative it does not
/// recognize. Report Reset Type and, where required, the extension itself
/// (TS 38.413 §10.3.2 and §10.3.4.2).
#[test]
fn the_reset_scope_distinguishes_an_unknown_choice_from_a_missing_ie() -> Result<(), Error> {
    let cause = || Cause::misc(CauseMisc::unspecified);
    for criticality in [Ignore, Criticality::Notify, Reject] {
        let field = ProtocolIEField {
            id: ProtocolIEID(UNKNOWN),
            criticality,
            value: vec![0].into(),
        };
        let request = build_ngap!(
            NGReset,
            Cause(cause()),
            ResetType(ResetType::choice_Extensions(field)),
        )?;
        let deviations = checked(&request)?;
        assert!(matches!(
            deviations.as_slice(),
            [
                Deviation::UnknownChoice {
                    id: 88,
                    criticality: Reject,
                    extension: UNKNOWN,
                    ..
                },
                Deviation::InExtensions { .. },
            ]
        ));
        assert_eq!(
            answer(&deviations),
            Some((CauseProtocol::abstract_syntax_error_reject, true))
        );
        let report = request.criticality_diagnostics(&deviations);
        let items = report.ies_criticality_diagnostics.unwrap().0;
        assert!(
            items
                .iter()
                .all(|item| item.type_of_error == TypeOfError::not_understood)
        );
        let mut ids: Vec<_> = items
            .iter()
            .map(|item| (item.ie_id.0, item.ie_criticality))
            .collect();
        ids.sort_by_key(|item| item.0);
        let mut expected = vec![(88, Reject)];
        if criticality != Ignore {
            expected.push((UNKNOWN, criticality));
        }
        assert_eq!(ids, expected);
    }
    let missing = build_ngap!(NGReset, Cause(cause()))?;
    let faults = missing.check()?;
    assert!(matches!(
        faults.as_slice(),
        [Deviation::MissingIe { id: 88, .. }]
    ));
    assert_eq!(faults[0].type_of_error(), Some(TypeOfError::missing));
    let full = build_ngap!(NGReset, Cause(cause()), ResetType(ResetAll::reset_all))?;
    assert!(checked(&full)?.is_empty());
    Ok(())
}

/// Some types have an `iE-Extension`, and not `iE-Extensions`.
#[test]
fn singular_ie_extension_containers_are_checked() -> Result<(), Error> {
    let count = COUNTValueForPDCPSN12 {
        pdcp_sn12: 1,
        hfn_pdcp_sn12: 0,
        ie_extensions: None,
    };
    let status = |of_item, of_status| {
        let item = DRBsSubjectToStatusTransferItem {
            drb_id: DRBID(1),
            drb_status_ul: DRBStatusUL::dRBStatusUL12(DRBStatusUL12 {
                ul_count_value: count.clone(),
                receive_status_of_ul_pdcp_sdus: None,
                ie_extension: of_status,
            }),
            drb_status_dl: DRBStatusDL::dRBStatusDL12(DRBStatusDL12 {
                dl_count_value: count.clone(),
                ie_extension: None,
            }),
            ie_extension: of_item,
        };
        let container = RANStatusTransferTransparentContainer {
            drbs_subject_to_status_transfer_list: DRBsSubjectToStatusTransferList(vec![item]),
            ie_extensions: None,
        };
        build_ngap!(
            UplinkRANStatusTransfer,
            AMF_UE_NGAP_ID(1),
            RAN_UE_NGAP_ID(7),
            RANStatusTransfer_TransparentContainer(container),
        )
    };
    assert_eq!(checked(&status(None, None)?)?, []);
    for (pdu, ty) in [
        (
            status(extension(UNKNOWN, Reject, &[0]), None)?,
            "DRBsSubjectToStatusTransferItem",
        ),
        (
            status(None, extension(UNKNOWN, Reject, &[0]))?,
            "DRBStatusUL12",
        ),
    ] {
        let deviations = checked(&pdu)?;
        let expected = format!(
            "in the extensions of {ty} of RANStatusTransfer-TransparentContainer (IE 84), at \
             position 2: IE 65000, at position 0, is not an IE of the extension set, nor of the \
             protocol"
        );
        assert_eq!(told(&deviations), [expected]);
        assert!(deviations[0].rejects());
    }
    Ok(())
}

/// The IE that MBS-ServiceAreaInformation-ExtIEs assigns the criticality ignore: a list of one
/// area, whose coordinates are two octets.
const AREAS: (u16, &[u8]) = (449, &[1, 2, 0xca, 0xfe]);

/// Place the extension in the information or its enclosing list item.
fn paging(
    of_area: Option<ProtocolExtensionContainer<'static>>,
    of_item: Option<ProtocolExtensionContainer<'static>>,
) -> Result<NGAPPDU<'static>, Error> {
    let area = MBSServiceAreaInformation {
        mbs_service_area_cell_list: None,
        mbs_service_area_tai_list: None,
        ie_extensions: of_area,
    };
    let item = MBSServiceAreaInformationItem {
        mbs_area_session_id: MBSAreaSessionID(1),
        mbs_service_area_information: area,
        ie_extensions: of_item,
    };
    let session = MBSSessionID {
        tmgi: TMGI([1; 6]),
        nid: None,
        ie_extensions: None,
    };
    let areas = MBSServiceArea::locationdependent(MBSServiceAreaInformationList(vec![item]));
    let paged = MulticastGroupPagingAreaItem {
        multicast_group_paging_area: MulticastGroupPagingArea {
            mbs_area_tai_list: MBSAreaTAIList(vec![TAI::new(Plmn::new("208", "93")?, [0, 0, 1])]),
            ie_extensions: None,
        },
        ue_paging_list: None,
        ie_extensions: None,
    };
    build_ngap!(
        MulticastGroupPaging,
        MBS_SessionID(session),
        MBS_ServiceArea(areas),
        MulticastGroupPagingAreaList(vec![paged]),
    )
}

#[test]
fn service_area_extension_449_belongs_to_the_information_not_the_item() -> Result<(), Error> {
    let areas = |criticality| extension(AREAS.0, criticality, AREAS.1);
    assert_eq!(checked(&paging(areas(Ignore), None)?)?, []);
    let deviations = checked(&paging(None, areas(Reject))?)?;
    assert_eq!(
        told(&deviations),
        [
            "in the extensions of MBS-ServiceAreaInformationItem of MBS-ServiceArea (IE 298), at \
             position 1: MBS-IntendedServiceAreaList (IE 449), at position 0, is not an IE of the \
             extension set"
        ]
    );
    Ok(())
}

/// A truncated value in an assigned open type is a transfer syntax error,
/// including for an extension with criticality ignore (TS 38.413 §10.2).
#[test]
fn assigned_extensions_must_decode_in_their_enclosing_type() -> Result<(), Error> {
    let bad_nid = extension(NID.0, Reject, &NID.1[..5]);
    let bad_areas = extension(AREAS.0, Ignore, &AREAS.1[..3]);
    for (pdu, owner, id) in [
        (initial(bad_nid, None)?, "UserLocationInformationNR", NID.0),
        (
            paging(bad_areas, None)?,
            "MBS-ServiceAreaInformation",
            AREAS.0,
        ),
    ] {
        let deviations = checked(&pdu)?;
        let [fault] = deviations.as_slice() else {
            panic!("expected one deviation for {owner}")
        };
        assert!(matches!(
            fault, Deviation::InExtensions { extended, .. } if *extended == owner
        ));
        assert!(matches!(
            fault.inner(),
            Deviation::UndecodableIe { id: bad, position: 0, .. } if *bad == id
        ));
        assert_eq!(
            answer(&deviations),
            Some((CauseProtocol::transfer_syntax_error, true))
        );
    }
    Ok(())
}

/// A tree records an extension criticality only when it differs from the assignment.
#[cfg(feature = "tree")]
#[test]
fn extension_trees_omit_assigned_criticality_and_keep_overrides()
-> Result<(), Box<dyn std::error::Error>> {
    use oxirush_ngap::{paths, tree};

    let extensions =
        "/ngap/MBS-ServiceArea/locationdependent/0/mBS-ServiceAreaInformation/iE-Extensions";
    let areas = |criticality| extension(AREAS.0, criticality, AREAS.1);
    let shown = paging(areas(Ignore), None)?.to_tree();
    let expected = tree!([{"MBS-IntendedServiceAreaList": ["cafe"]}]);
    assert_eq!(paths::select(&shown, extensions)?, [&expected]);
    assert_eq!(NGAPPDU::from_tree(&shown)?, paging(areas(Ignore), None)?);
    let shown = paging(areas(Reject), None)?.to_tree();
    let shown = paths::select(&shown, &format!("{extensions}/0/criticality"))?;
    assert_eq!(shown, [&tree!("reject")]);
    Ok(())
}
