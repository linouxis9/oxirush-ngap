#![cfg(feature = "inspect")]
//! The trees of the PDUs of NGAP: those of the fixtures and the paths of each of their
//! values, the forms that are NGAP's, and its registry. TOY, the protocol of the tests of
//! oxirush-aper, has the tests of what `to_tree`, `from_tree` and the paths do with the
//! tree of any PDU.

use oxirush_ngap::tree;
use oxirush_ngap::tree::Value;
use oxirush_ngap::{Ngap, inspect, ngap::*};

/// The name that ASN.1 gives the message of a PDU.
fn name_of(pdu: &NGAPPDU<'_>) -> Option<&'static str> {
    Ngap::object_set(pdu.direction(), pdu.procedure_code()).map(|set| set.name)
}

/// The octets of the message `name` of the fixtures.
fn fixture(name: &str) -> Vec<u8> {
    let mut lines = include_str!("fixtures/messages.tsv").lines();
    let line = lines.find(|line| line.split('\t').next() == Some(name));
    hex::decode(line.unwrap().split('\t').nth(1).unwrap()).unwrap()
}

/// The messages of the fixtures: the name of each, and its octets.
fn fixtures() -> impl Iterator<Item = (&'static str, Vec<u8>)> {
    let lines = include_str!("fixtures/messages.tsv").lines();
    let lines = lines.filter(|line| !line.starts_with('#') && !line.is_empty());
    lines.map(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        (fields[0], hex::decode(fields[1]).unwrap())
    })
}

/// The tree of the PDU that `tree` writes, which is written and decoded again.
fn sent(tree: &Value) -> Result<Value, oxirush_ngap::Error> {
    Ok(NGAPPDU::from_tree(tree)?.to_tree())
}

/// The tree of a UE CONTEXT RELEASE REQUEST of the IEs `ies`, written and decoded again.
fn released(ies: Value) -> Result<Value, oxirush_ngap::Error> {
    sent(&tree!({"message": "UEContextReleaseRequest", "ies": ies}))
}

/// The values at `path` in `tree`.
fn select(tree: &Value, path: &str) -> Vec<Value> {
    let selected = inspect::select(tree, path).unwrap();
    selected.into_iter().cloned().collect()
}

/// The value of the IE `name` of a tree, the first one of that name.
fn ie<'t>(tree: &'t mut Value, name: &str) -> &'t mut Value {
    let ies = tree["ies"].as_array_mut().unwrap();
    let entry = ies.iter_mut().find(|ie| ie.get(name).is_some()).unwrap();
    &mut entry[name]
}

#[test]
fn every_message_of_the_fixtures_is_its_octets_through_its_tree() {
    for (name, wire) in fixtures() {
        let pdu = NGAPPDU::decode(&wire).unwrap();
        let shown = pdu.to_tree();
        assert_eq!(shown["message"], tree!(name));
        // A private message has no IEs of the protocol to name: its octets.
        if name == "PrivateMessage" {
            assert!(shown["octets"].is_string() && shown.get("ies").is_none());
        } else {
            assert!(shown["ies"].is_array(), "{name}");
        }
        let written = NGAPPDU::from_tree(&shown).unwrap();
        assert_eq!(written.encode().unwrap(), wire, "{name}: {shown}");
        assert_eq!(written, pdu, "{name}");
        let generic: NGAPPDU<'static> = tree::from_value(&shown).unwrap();
        assert_eq!(tree::Tree::to_tree(&generic), shown, "{name}");
        assert_eq!(generic.encode().unwrap(), wire, "{name}");
    }
}

/// The members of `value`, a tree or a part of one, that only repeat what its form says:
/// those of an IE or of a transfer of another form, and a `criticality` that the tables
/// could give. `holder` is the name of the member that has `value`, or the list it is in.
fn redundant(value: &Value, holder: &str, found: &mut Vec<String>) {
    match value {
        Value::Object(members) => {
            for (name, member) in members {
                let wraps = match name {
                    "decoded" | "id" | "extensionValue" => true,
                    // A bit string whose size varies has a `value` and a `length`.
                    "value" => !members.contains_key("length"),
                    // The tables have the criticality that an object set assigns to the
                    // IEs of a message and of a transfer, and to those of a single container.
                    "criticality" => true,
                    name => name.starts_with('_'),
                };
                if wraps {
                    found.push(format!("{name} in {holder}"));
                }
                redundant(member, name, found);
            }
        }
        Value::Array(entries) => (entries.iter()).for_each(|entry| redundant(entry, holder, found)),
        _ => {}
    }
}

#[test]
fn the_messages_of_the_fixtures_are_shown_and_written_by_name_to_any_depth() {
    let shown = |wire: &[u8]| NGAPPDU::decode(wire).unwrap().to_tree();
    let written = |tree: &Value| NGAPPDU::from_tree(tree).map(|pdu| pdu.encode().unwrap());
    // A transfer is its decoded value, and the IEs of the message that it contains go
    // by name, with the criticality that the object set of the transfer assigns them.
    let wire = fixture("PDUSessionResourceSetupRequest");
    let tunnel = tree!({"gTPTunnel": {
        "transportLayerAddress": {"value": "00", "length": 1},
        "gTP-TEID": 577899919,
    }});
    let flow = tree!({"qosFlowIdentifier": 0, "qosFlowLevelQosParameters": {
        "qosCharacteristics": {"nonDynamic5QI": {"fiveQI": 0}},
        "allocationAndRetentionPriority": {
            "priorityLevelARP": 1,
            "pre-emptionCapability": "shall-not-trigger-pre-emption",
            "pre-emptionVulnerability": "not-pre-emptable",
        },
    }});
    let request = tree!({
        "message": "PDUSessionResourceSetupRequest",
        "ies": [
            {"AMF-UE-NGAP-ID": 0},
            {"RAN-UE-NGAP-ID": 0},
            {"PDUSessionResourceSetupListSUReq": [{
                "pDUSessionID": 0,
                "s-NSSAI": {"sST": 85},
                "pDUSessionResourceSetupRequestTransfer": {"protocolIEs": [
                    {"UL-NGU-UP-TNLInformation": &tunnel},
                    {"PDUSessionType": "ipv4"},
                    {"QosFlowSetupRequestList": [&flow]},
                ]},
            }]},
        ],
    });
    assert_eq!(shown(&wire), request);
    assert_eq!(written(&request).unwrap(), wire);
    // No message of the fixtures is shown with a member that only wraps a value, nor
    // with a criticality that the tables have.
    let mut found = Vec::new();
    for (name, wire) in fixtures() {
        let shown = shown(&wire);
        if shown.get("ies").is_some() {
            redundant(&shown["ies"], name, &mut found);
        }
    }
    assert_eq!(found, Vec::<String>::new());
}

/// Each value of `shown`, a tree or a part of one, with the JSON pointer of the tree that
/// joins the names and the positions on the way to it. A list of plain values is one
/// value.
fn joined(shown: &Value, path: &str, found: &mut Vec<(String, Value)>) {
    match shown {
        Value::Object(members) if !members.is_empty() => {
            for (name, member) in members {
                joined(member, &format!("{path}/{name}"), found);
            }
        }
        Value::Array(entries) if entries.iter().any(|e| e.is_object() || e.is_array()) => {
            for (index, entry) in entries.iter().enumerate() {
                joined(entry, &format!("{path}/{index}"), found);
            }
        }
        value => found.push((path.to_string(), value.clone())),
    }
}

#[test]
fn the_names_and_the_positions_of_a_tree_are_the_path_of_each_value() {
    let mut values = 0;
    for (name, wire) in fixtures() {
        let tree = NGAPPDU::decode(&wire).unwrap().to_tree();
        // A private message has no IEs of the protocol to name.
        let Some(Value::Array(ies)) = tree.get("ies") else {
            continue;
        };
        for (index, ie) in ies.iter().enumerate() {
            // An IE of the message by its position, then by its name, and by its name
            // alone, which selects it when the message has it once.
            let mut found = Vec::new();
            joined(ie, &format!("/ngap/{index}"), &mut found);
            for (path, value) in found {
                let at = format!("{name} {path}");
                assert_eq!(select(&tree, &path), std::slice::from_ref(&value), "{at}");
                assert_eq!(inspect::check_path(name, &path), Ok(()), "{at}");
                let named = path.replacen(&format!("/{index}/"), "/", 1);
                let selected = inspect::select(&tree, &named).expect(&at);
                assert!(selected.contains(&&value), "{at}");
                values += 1;
            }
        }
    }
    assert!(values > 500, "{values}");

    // A member of a value that is named as another IE is that member: the target of a
    // handover has a `targetRANNodeID`, and `Target-RAN-Node-ID` is an IE.
    let required = NGAPPDU::decode(&fixture("HandoverRequired"))
        .unwrap()
        .to_tree();
    assert!(
        Ngap::ie_names()
            .iter()
            .any(|(_, name)| *name == "Target-RAN-Node-ID")
    );
    let area = "/ngap/TargetID/targetRANNodeID/selectedTAI/tAC";
    assert_eq!(select(&required, area), [tree!(1779096)]);
    assert_eq!(inspect::check_path("HandoverRequired", area), Ok(()));
}

/// A path is the names of the tree joined: the name after an IE is a member of its value,
/// and `value` there, which no tree has, is refused with the path that the names of the
/// tree write, without each such `value`. The `value` of a gNB-ID, a bit string whose
/// size varies, is a member of it.
#[test]
fn a_path_is_the_names_of_the_tree_and_value_after_an_ie_is_refused() {
    let transfer = "PDUSessionResourceSetupListSUReq/0/pDUSessionResourceSetupRequestTransfer";
    let gnb = "globalGNB-ID/gNB-ID/gNB-ID/value";
    for (name, path, written, value) in [
        (
            "UEContextReleaseCommand",
            "/ngap/UE-NGAP-IDs/value/uE-NGAP-ID-pair/aMF-UE-NGAP-ID".to_string(),
            "/ngap/UE-NGAP-IDs/uE-NGAP-ID-pair/aMF-UE-NGAP-ID".to_string(),
            tree!(0),
        ),
        (
            "UEContextReleaseCommand",
            "/ngap/Cause/value/radioNetwork".to_string(),
            "/ngap/Cause/radioNetwork".to_string(),
            tree!("unspecified"),
        ),
        (
            "InitialUEMessage",
            "/ngap/NAS-PDU/value".to_string(),
            "/ngap/NAS-PDU".to_string(),
            tree!("7e006416"),
        ),
        (
            "Paging",
            "/ngap/UEPagingIdentity/value/fiveG-S-TMSI/fiveG-TMSI".to_string(),
            "/ngap/UEPagingIdentity/fiveG-S-TMSI/fiveG-TMSI".to_string(),
            tree!(3661752294u32),
        ),
        (
            "PDUSessionResourceSetupRequest",
            "/ngap/PDUSessionResourceSetupListSUReq/value/0/\
             pDUSessionResourceSetupRequestTransfer/QosFlowSetupRequestList/value/0/\
             qosFlowIdentifier"
                .to_string(),
            format!("/ngap/{transfer}/QosFlowSetupRequestList/0/qosFlowIdentifier"),
            tree!(0),
        ),
        (
            "NGSetupRequest",
            format!("/ngap/GlobalRANNodeID/value/{gnb}"),
            format!("/ngap/GlobalRANNodeID/{gnb}"),
            tree!("000000"),
        ),
    ] {
        let mut tree = NGAPPDU::decode(&fixture(name)).unwrap().to_tree();
        let joined = format!("a path is the tree's names joined: write `{written}` at {path}");
        let error = inspect::select(&tree, &path).unwrap_err();
        assert_eq!(error.kind(), oxirush_ngap::ErrorKind::Path, "{path}");
        assert_eq!(error.to_string(), joined);
        let checked = inspect::check_path(name, &path).map_err(|error| error.to_string());
        assert_eq!(checked, Err(joined.clone()));
        let before = tree.clone();
        let set = inspect::set(&mut tree, &path, tree!(1)).map_err(|error| error.to_string());
        assert_eq!(set, Err(joined));
        assert_eq!(tree, before);
        assert_eq!(select(&tree, &written), [value], "{written}");
    }
}

/// `set` through `*` at an optional member gives it to every entry that lacks it, as to
/// one; `select`, `remove` and `insert` act where it is there. Here the SD of the slices
/// of an NG SETUP RESPONSE, which three slices of seven have, in the list of the PLMN
/// and in its extension, and an extension that one PLMN of two has.
#[test]
fn an_edit_through_each_entry_reaches_every_entry_that_lacks_an_optional_member() {
    let slice = |at: usize| match at % 3 {
        0 => tree!({"s-NSSAI": {"sST": 1, "sD": (format!("00000{at}"))}}),
        _ => tree!({"s-NSSAI": {"sST": 2}}),
    };
    let slices = Value::Array((0..7).map(slice).collect());
    let mut tree = NGAPPDU::decode(&fixture("NGSetupResponse"))
        .unwrap()
        .to_tree();
    let plmn = select(&tree, "/ngap/PLMNSupportList/0/pLMNIdentity").remove(0);
    let plmns = tree!([
        {"pLMNIdentity": (plmn.clone()), "sliceSupportList": (slices.clone()),
         "iE-Extensions": [{"ExtendedSliceSupportList": (slices.clone()), "criticality": "reject"}]},
        {"pLMNIdentity": (plmn), "sliceSupportList": (slices)},
    ]);
    inspect::set(&mut tree, "/ngap/PLMNSupportList", plmns).unwrap();
    let tree = sent(&tree).unwrap();
    let lists = [
        "/ngap/PLMNSupportList/0/sliceSupportList",
        "/ngap/PLMNSupportList/1/sliceSupportList",
        "/ngap/PLMNSupportList/0/iE-Extensions/ExtendedSliceSupportList",
    ];
    for list in lists {
        let sd = format!("{list}/*/s-NSSAI/sD");
        let sst = format!("{list}/*/s-NSSAI/sST");
        let three = [tree!("000000"), tree!("000003"), tree!("000006")];
        assert_eq!(select(&tree, &sd), three, "{sd}");

        let mut set = tree.clone();
        inspect::set(&mut set, &sd, tree!("0000ff")).unwrap();
        let set = sent(&set).unwrap();
        assert_eq!(select(&set, &sd), vec![tree!("0000ff"); 7], "{sd}");
        assert_eq!(select(&set, &sst), select(&tree, &sst), "{sst}");
        // Each entry is as `set` at its own position leaves it.
        for at in 0..7 {
            let mut one = tree.clone();
            let path = format!("{list}/{at}/s-NSSAI/sD");
            inspect::set(&mut one, &path, tree!("0000ff")).unwrap();
            let entry = format!("{list}/{at}");
            assert_eq!(select(&set, &entry), select(&one, &entry), "{path}");
        }

        let mut removed = tree.clone();
        inspect::remove(&mut removed, &sd).unwrap();
        let removed = sent(&removed).unwrap();
        assert_eq!(select(&removed, &sd), Vec::<Value>::new(), "{sd}");
        assert_eq!(select(&removed, &sst), select(&tree, &sst), "{sst}");
    }
    // Every slice of every PLMN is given the member that `set` writes through both.
    let every = "/ngap/PLMNSupportList/*/sliceSupportList/*/s-NSSAI/sD";
    let mut set = tree.clone();
    inspect::set(&mut set, every, tree!("0000ff")).unwrap();
    assert_eq!(
        select(&sent(&set).unwrap(), every),
        vec![tree!("0000ff"); 14]
    );
    // An entry is inserted into the extension that one PLMN has, and into none for the
    // PLMN that has no extension.
    let extended = "/ngap/PLMNSupportList/*/iE-Extensions/ExtendedSliceSupportList";
    let mut inserted = tree.clone();
    let added = tree!({"s-NSSAI": {"sST": 3}});
    inspect::insert(&mut inserted, &format!("{extended}/-"), added.clone()).unwrap();
    let inserted = sent(&inserted).unwrap();
    let lists = select(&inserted, extended);
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0].as_array().unwrap().last(), Some(&added));
    assert_eq!(
        select(&inserted, "/ngap/PLMNSupportList/1"),
        select(&tree, "/ngap/PLMNSupportList/1")
    );
}

#[test]
fn the_parts_of_a_guami_are_numbers_of_their_bits() {
    let wire = fixture("InitialContextSetupRequest");
    let mut tree = NGAPPDU::decode(&wire).unwrap().to_tree();
    let guami = ie(&mut tree, "GUAMI");
    assert_eq!(guami["aMFSetID"], tree!(0));
    guami["pLMNIdentity"] = tree!("310-410");
    guami["aMFRegionID"] = tree!(0xCA);
    guami["aMFSetID"] = tree!(0x3FF);
    guami["aMFPointer"] = tree!(1);
    let edited = NGAPPDU::from_tree(&tree).unwrap();
    // The same GUAMI as the crate's helper builds from these numbers.
    let network = oxirush_ngap::helpers::plmn("310", "410").unwrap();
    let expected = oxirush_ngap::helpers::guami(network, 0xCA, 0x3FF, 1).unwrap();
    let expected = oxirush_ngap::encode(&expected).unwrap();
    let ies = edited.protocol_ies().unwrap();
    let held = ies.0.iter().find(|ie| ie.id.0 == 28).unwrap();
    assert_eq!(held.value.to_vec(), expected);
    assert_eq!(ie(&mut edited.to_tree(), "GUAMI")["aMFSetID"], tree!(0x3FF));
    // The AMF Set ID has ten bits.
    ie(&mut tree, "GUAMI")["aMFSetID"] = tree!(0x400);
    assert!(NGAPPDU::from_tree(&tree).is_err());
}

#[test]
fn two_enumerated_types_that_spell_one_name_in_two_ways_each_take_it_in_its_own() {
    // UserPlaneErrorIndicator and the UserPlaneFailureType of UserPlaneFailureIndication
    // spell one name in two ways: each takes it in its own.
    let tunnel = tree!({"gTPTunnel": {"transportLayerAddress": "10.0.0.1", "gTP-TEID": 1}});
    let mut shown = released(tree!([
        {"UserPlaneErrorIndicator": "GTP-U-ERROR-INDICATION-RECEIVED", "criticality": "ignore"},
        {"UserPlaneFailureIndication": {
            "userPlaneFailureType": "GTP-U-ERROR-INDICATION-RECEIVED",
            "uL-NGU-UP-TNLInformation": &tunnel, "dL-NGU-UP-TNLInformation": &tunnel},
         "criticality": "ignore"},
    ]))
    .unwrap();
    assert_eq!(
        *ie(&mut shown, "UserPlaneErrorIndicator"),
        tree!("gTP-U-error-indication-received")
    );
    assert_eq!(
        ie(&mut shown, "UserPlaneFailureIndication")["userPlaneFailureType"],
        tree!("gtp-u-error-indication-received")
    );
}

#[test]
fn every_path_of_every_message_selects_its_value_and_is_one_that_its_message_can_have() {
    for (name, wire) in fixtures() {
        let tree = NGAPPDU::decode(&wire).unwrap().to_tree();
        for (path, value) in inspect::paths(&tree) {
            // The list that holds the IEs of a message is never named.
            assert!(!path.contains("protocolIEs"), "{name} {path}");
            assert_eq!(select(&tree, &path), [value], "{name} {path}");
            let checked = inspect::check_path(name, &path);
            assert!(checked.is_ok(), "{name} {path}: {checked:?}");
        }
    }
}

#[test]
fn the_messages_of_the_fixtures_go_by_the_names_that_asn1_gives_them() {
    for (name, wire) in fixtures() {
        let pdu = NGAPPDU::decode(&wire).unwrap();
        assert_eq!(name_of(&pdu), Some(name));
    }
}

#[test]
fn the_identifiers_of_the_registry_are_the_constants_of_the_bindings() {
    use std::collections::BTreeMap;
    let letters = |name: &str| -> String {
        let letters = name.chars().filter(char::is_ascii_alphanumeric);
        letters.flat_map(char::to_lowercase).collect()
    };
    // `pub const ID_<NAME>: <Type> = <Type>(<number>);`, as the compiler writes them.
    let mut constants: BTreeMap<(String, String), u64> = BTreeMap::new();
    for constant in include_str!("../src/ngap.rs")
        .split("pub const ID_")
        .skip(1)
    {
        let constant: String = constant
            .split(';')
            .next()
            .unwrap()
            .split_whitespace()
            .collect();
        let (name, value) = constant.split_once(':').unwrap();
        let (kind, number) = value.split_once('=').unwrap();
        let number = number.trim_start_matches(kind).trim_matches(['(', ')']);
        constants.insert((kind.into(), letters(name)), number.parse().unwrap());
    }
    for (id, name) in Ngap::ie_names() {
        let constant = constants.get(&("ProtocolIEID".into(), letters(name)));
        assert_eq!(constant, Some(&u64::from(*id)), "{name}");
    }
    // The procedures of the list: `<code> <Name> <criticality> {`.
    let mut procedures = 0;
    for line in include_str!("../src/registry.rs").lines() {
        let words: Vec<_> = line.split_whitespace().take(4).collect();
        let [code, name, _, "{"] = words[..] else {
            continue;
        };
        let constant = constants.get(&("ProcedureCode".into(), letters(name)));
        assert_eq!(constant, Some(&code.parse().unwrap()), "{name}");
        procedures += 1;
    }
    assert!(procedures > 50, "{procedures}");
}

/// `open` cannot decode the container without the tables of S1AP. It leaves the octets
/// under its name, and `from_tree` writes them.
#[test]
fn unregistered_handover_containers_preserve_both_raw_forms() {
    use oxirush_aper::{inspect::message_in_one_pass, protocol::Pdu};

    let ie = "SourceToTarget-TransparentContainer";
    let name = "SourceeNB-ToTargeteNB-TransparentContainer";
    let pdu = NGAPPDU::from_tree(
        &oxirush_ngap::tree!({"message": "HandoverRequired", "ies": [
            {(ie): "0102"},
        ]}),
    )
    .unwrap();
    let mut tree = pdu.to_tree();
    inspect::open(&mut tree, &format!("/ngap/{ie}/{name}")).unwrap();
    assert_eq!(tree["ies"][0][ie][name], oxirush_ngap::tree!("0102"));
    // The two forms of the octets. The message is written in one pass, and a debug build
    // compares it with what the view of the tree writes.
    for octets in [
        oxirush_ngap::tree!("0102"),
        oxirush_ngap::tree!({"octets": "0102"}),
    ] {
        tree["ies"][0][ie][name] = octets;
        let message = message_in_one_pass(inspect::__tables(), &tree);
        assert_eq!(
            message.as_deref(),
            Some(Pdu::value(&pdu).as_ref()),
            "{tree}"
        );
        assert_eq!(NGAPPDU::from_tree(&tree).unwrap(), pdu, "{tree}");
    }
}

/// The handover container of S1AP that the IE may carry is written by the name of
/// its type once the program registers the tables of oxirush-s1ap: before, the name is
/// refused with the call that registers them. No test of this file registers them.
#[test]
fn a_container_of_the_other_protocol_says_the_call_that_registers_its_tables() {
    let tree = oxirush_ngap::tree!({"message": "HandoverRequired", "ies": [
        {"AMF-UE-NGAP-ID": 42},
        {"RAN-UE-NGAP-ID": 7},
        {"SourceToTarget-TransparentContainer": {"SourceeNB-ToTargeteNB-TransparentContainer": {}}},
    ]});
    let error = NGAPPDU::from_tree(&tree).unwrap_err().to_string();
    let call = "SourceeNB-ToTargeteNB-TransparentContainer is a type of S1AP: call oxirush_s1ap::inspect::register()";
    assert!(error.contains(call), "{error}");
    let path =
        "/ngap/SourceToTarget-TransparentContainer/SourceeNB-ToTargeteNB-TransparentContainer/rRC";
    let error = inspect::check_path("HandoverRequired", path)
        .unwrap_err()
        .to_string();
    assert!(error.contains(call), "{error}");
}

#[test]
fn the_messages_of_the_fixtures_have_the_criticality_that_asn1_assigns() {
    let mut ies = 0;
    for (name, wire) in fixtures() {
        let pdu = NGAPPDU::decode(&wire).unwrap();
        let set = Ngap::object_set_named(name).unwrap();
        assert_eq!(pdu.criticality(), set.criticality, "{name}");
        // Their trees leave out what the object sets assign.
        let tree = pdu.to_tree();
        assert!(tree.get("criticality").is_none(), "{name}");
        let assigned = set.ies.unwrap_or_default();
        // A private message has no IEs of an object set.
        let Ok(listed) = pdu.protocol_ies() else {
            continue;
        };
        for ie in &listed.0 {
            let mut assigned = assigned.iter().filter(|(known, ..)| *known == ie.id.0);
            let assigned = assigned.next().map(|(_, criticality, _)| *criticality);
            assert_eq!(Some(ie.criticality), assigned, "{name}");
            ies += 1;
        }
        let shown = tree["ies"].as_array().unwrap();
        assert!(
            shown.iter().all(|ie| ie.get("criticality").is_none()),
            "{name}"
        );
    }
    assert!(ies > 300, "{ies}");
}

/// What a PDU that is written from `tree` has for the IE of the extension container at
/// `extension`, a path to its value, whose type is the one that the type which the
/// container extends gives it: the value at `at` under it is `value`, and the octets of
/// the IE are `octets`, which the bindings give a value of its type. The PDU is the same
/// octets through its tree. Set to `other`, the IE has `other_octets`.
fn an_extension_has_its_type(
    tree: Value,
    extension: &str,
    at: &str,
    (value, octets): (Value, Vec<u8>),
    (other, other_octets): (Value, Vec<u8>),
    octets_at: impl Fn(&NGAPPDU<'_>) -> Vec<u8>,
) {
    let at = match at {
        "" => extension.to_string(),
        at => format!("{extension}/{at}"),
    };
    // Written from its tree, and typed in the tree of what was received.
    let pdu = NGAPPDU::from_tree(&tree).unwrap();
    assert_eq!(octets_at(&pdu), octets, "{at}");
    let wire = pdu.encode().unwrap();
    let mut shown = NGAPPDU::decode(&wire).unwrap().to_tree();
    assert_eq!(select(&shown, &at), [value], "{at}");
    assert_eq!(shown, tree);
    assert_eq!(NGAPPDU::from_tree(&shown).unwrap().encode().unwrap(), wire);
    // Edited.
    inspect::set(&mut shown, &at, other.clone()).unwrap();
    let edited = NGAPPDU::from_tree(&shown).unwrap();
    assert_eq!(select(&edited.to_tree(), &at), [other], "{at}");
    assert_eq!(octets_at(&edited), other_octets, "{at}");
}

/// id-QosFlowAdditionalInfoList is a QosFlowAdditionalInfoListRelCom where it extends the
/// transfer of a release command and a QosFlowAdditionalInfoListRelRes where it extends
/// that of a release response: the items of the first have a downlink container, and
/// those of the second an uplink one.
#[test]
fn the_additional_information_of_qos_flows_has_the_type_of_what_it_extends() {
    let flow = || QosFlowIdentifier(1);
    let container = |octets: &[u8]| Some(TLContainer(octets.to_vec().into()));
    let command = |octets: &[u8]| {
        let item = QosFlowAdditionalInfoItemRelCom {
            qos_flow_identifier: flow(),
            downlink_tl_container: container(octets),
            ie_extensions: None,
        };
        oxirush_ngap::encode(&QosFlowAdditionalInfoListRelCom(vec![item])).unwrap()
    };
    let response = |octets: &[u8]| {
        let item = QosFlowAdditionalInfoItemRelRes {
            qos_flow_identifier: flow(),
            uplink_tl_container: container(octets),
            ie_extensions: None,
        };
        oxirush_ngap::encode(&QosFlowAdditionalInfoListRelRes(vec![item])).unwrap()
    };
    // Of the transfer of a release command.
    let flows = |container: &'static str| tree!([{"qosFlowIdentifier": 1, container: "0102"}]);
    let released = |container: &'static str| {
        tree!({"message": "PDUSessionResourceReleaseCommand", "ies": [
            {"AMF-UE-NGAP-ID": 1},
            {"RAN-UE-NGAP-ID": 2},
            {"PDUSessionResourceToReleaseListRelCmd": [{
                "pDUSessionID": 5,
                "pDUSessionResourceReleaseCommandTransfer": {
                    "cause": {"nas": "normal-release"},
                    "iE-Extensions": [
                        {"QosFlowAdditionalInfoList": flows(container)},
                    ],
                },
            }]},
        ]})
    };
    let command_transfer = "/ngap/PDUSessionResourceToReleaseListRelCmd/0\
        /pDUSessionResourceReleaseCommandTransfer/iE-Extensions";
    let of_command = |pdu: &NGAPPDU<'_>| {
        let ies = pdu.protocol_ies().unwrap();
        let list: PDUSessionResourceToReleaseListRelCmd =
            oxirush_ngap::decode(&ies.0[2].value).unwrap();
        let transfer: PDUSessionResourceReleaseCommandTransfer =
            oxirush_ngap::decode(&list.0[0].pdu_session_resource_release_command_transfer).unwrap();
        transfer.ie_extensions.unwrap().0[0]
            .extension_value
            .to_vec()
    };
    an_extension_has_its_type(
        released("downlinkTLContainer"),
        &format!("{command_transfer}/QosFlowAdditionalInfoList"),
        "0/downlinkTLContainer",
        (tree!("0102"), command(&[1, 2])),
        (tree!("0a0b0c"), command(&[10, 11, 12])),
        of_command,
    );
    // Of the transfer of a release response.
    let responded = |container: &'static str| {
        tree!({"message": "PDUSessionResourceReleaseResponse", "ies": [
            {"AMF-UE-NGAP-ID": 1},
            {"RAN-UE-NGAP-ID": 2},
            {"PDUSessionResourceReleasedListRelRes": [{
                "pDUSessionID": 5,
                "pDUSessionResourceReleaseResponseTransfer": {"iE-Extensions": [
                    {"QosFlowAdditionalInfoList": flows(container)},
                ]},
            }]},
        ]})
    };
    let response_transfer = "/ngap/PDUSessionResourceReleasedListRelRes/0\
        /pDUSessionResourceReleaseResponseTransfer/iE-Extensions";
    let of_response = |pdu: &NGAPPDU<'_>| {
        let ies = pdu.protocol_ies().unwrap();
        let list: PDUSessionResourceReleasedListRelRes =
            oxirush_ngap::decode(&ies.0[2].value).unwrap();
        let transfer: PDUSessionResourceReleaseResponseTransfer =
            oxirush_ngap::decode(&list.0[0].pdu_session_resource_release_response_transfer)
                .unwrap();
        transfer.ie_extensions.unwrap().0[0]
            .extension_value
            .to_vec()
    };
    an_extension_has_its_type(
        responded("uplinkTLContainer"),
        &format!("{response_transfer}/0"),
        "0/uplinkTLContainer",
        (tree!("0102"), response(&[1, 2])),
        (tree!("0a0b0c"), response(&[10, 11, 12])),
        of_response,
    );
    // Each has the members of its type, written and at a path, and not those of the other.
    for wrong in [
        released("uplinkTLContainer"),
        responded("downlinkTLContainer"),
    ] {
        let refused = NGAPPDU::from_tree(&wrong).unwrap_err().to_string();
        assert!(refused.contains("unknown member"), "{refused}");
    }
    for (message, extensions, has, has_not) in [
        (
            "PDUSessionResourceReleaseCommand",
            command_transfer,
            "downlinkTLContainer",
            "uplinkTLContainer",
        ),
        (
            "PDUSessionResourceReleaseResponse",
            response_transfer,
            "uplinkTLContainer",
            "downlinkTLContainer",
        ),
    ] {
        for ie in [
            "QosFlowAdditionalInfoList",
            "@id=397",
            "0/QosFlowAdditionalInfoList",
        ] {
            let item = format!("{extensions}/{ie}/0");
            assert_eq!(
                inspect::check_path(message, &format!("{item}/{has}")),
                Ok(()),
                "{item}"
            );
            let refused = inspect::check_path(message, &format!("{item}/{has_not}"))
                .unwrap_err()
                .to_string();
            assert!(
                refused.contains("is not a member of QosFlowAdditionalInfoItemRel"),
                "{refused}"
            );
            assert!(refused.contains(has), "{refused}");
        }
    }
}

#[test]
fn every_pdu_is_its_octets_through_its_tree_whatever_its_ies_hold() {
    // Each PDU of the fixtures, and each with the last bit of the value of one of its IEs
    // changed, which is a padding bit of many.
    let mut octets = 0;
    let mut same = |wire: &[u8]| {
        let Ok(pdu) = NGAPPDU::decode(wire) else {
            return;
        };
        let tree = pdu.to_tree();
        assert_eq!(NGAPPDU::from_tree(&tree).as_ref(), Ok(&pdu), "{tree}");
        octets += tree.to_string().matches("\"octets\"").count();
    };
    for file in [
        include_str!("fixtures/messages.tsv"),
        include_str!("fixtures/vectors.tsv"),
        include_str!("fixtures/captured.tsv"),
        include_str!("fixtures/later.tsv"),
        include_str!("fixtures/fuzzed.tsv"),
    ] {
        let lines = file
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty());
        for line in lines {
            let wire = hex::decode(line.split('\t').nth(1).unwrap()).unwrap();
            same(&wire);
            let Ok(pdu) = NGAPPDU::decode(&wire) else {
                continue;
            };
            let Ok(ies) = pdu.protocol_ies() else {
                continue;
            };
            let ies = ies.into_owned();
            for at in 0..ies.0.len() {
                let mut changed = ies.clone();
                let mut value = changed.0[at].value.to_vec();
                let Some(last) = value.last_mut() else {
                    continue;
                };
                *last ^= 1;
                changed.0[at].value = oxirush_ngap::Octets::owned(value);
                let mut pdu = pdu.clone();
                pdu.set_protocol_ies(changed).unwrap();
                same(&pdu.encode().unwrap());
            }
        }
    }
    // Some of them have IEs that the tree has as their octets.
    assert!(octets > 100, "{octets}");
}

#[test]
fn a_path_through_a_list_and_a_transfer_names_the_type_of_an_ie_of_the_transfer() {
    use oxirush_ngap::tree::Takes;
    use oxirush_ngap::{Criticality, Presence};
    let item = "/ngap/PDUSessionResourceSetupListSUReq/0";
    // The transfer, as the type that its octets contain, with the IEs of its set.
    let transfer = inspect::at(&format!("{item}/pDUSessionResourceSetupRequestTransfer")).unwrap();
    assert_eq!(transfer.name, "PDUSessionResourceSetupRequestTransfer");
    let ies = transfer.ies.expect("the IEs of the transfer");
    assert!(ies.contains(&(130, Criticality::Reject, Presence::Optional)));
    assert!(ies.contains(&(139, Criticality::Reject, Presence::Mandatory)));
    // An IE of the transfer by its name, and a member of its value.
    let path =
        format!("{item}/pDUSessionResourceSetupRequestTransfer/PDUSessionAggregateMaximumBitRate");
    let rate = inspect::at(&path).unwrap();
    assert_eq!(
        (rate.name, rate.ie),
        ("PDUSessionAggregateMaximumBitRate", Some(130))
    );
    let downlink = inspect::at(&format!("{path}/pDUSessionAggregateMaximumBitRateDL")).unwrap();
    assert_eq!(downlink.name, "BitRate");
    assert!(matches!(downlink.takes, Takes::Number(_)));
    // The extension container of the item lists the IEs of its extension set.
    let extensions = inspect::at(&format!("{item}/iE-Extensions")).unwrap();
    assert_eq!(
        extensions.ies,
        Some(&[(281, Criticality::Ignore, Presence::Optional)][..])
    );
    // The octets of the IE at the path give its tree.
    let tree = tree!({"pDUSessionAggregateMaximumBitRateDL": 1000, "pDUSessionAggregateMaximumBitRateUL": 2000});
    let value: PDUSessionAggregateMaximumBitRate = inspect::value_from_tree(&tree).unwrap();
    let octets = oxirush_aper::encode(&value).unwrap();
    assert_eq!(inspect::tree_at(&path, &octets), Ok(tree));
}

/// A parsed path can be reused across edits. A failed edit leaves the
/// tree, including the order of its IEs, unchanged.
#[test]
fn parsed_paths_read_and_edit_a_message() {
    let path = |name| tree::Path::new(name).unwrap();
    let mut value = tree!({"message": "UEContextReleaseRequest", "ies": [
        {"AMF-UE-NGAP-ID": 42}, {"RAN-UE-NGAP-ID": 7},
        {"Cause": {"radioNetwork": "user-inactivity"}}
    ]});
    let ran = path("/ngap/RAN-UE-NGAP-ID");
    let cause = path("/ngap/Cause");
    let extra = tree!({"65000": {"octets": "ab"}, "criticality": "ignore"});
    inspect::insert(&mut value, &cause, extra.clone()).unwrap();
    assert_eq!(value["ies"][2], extra);
    inspect::set(&mut value, &ran, tree!(8)).unwrap();
    assert_eq!(inspect::select(&value, &ran).unwrap(), [&tree!(8)]);
    let wire = NGAPPDU::from_tree(&value).unwrap().encode().unwrap();
    let mut read = NGAPPDU::decode(&wire).unwrap().to_tree();
    assert_eq!(read, value);
    inspect::remove(&mut read, &ran).unwrap();
    assert_eq!(read["ies"][1], extra);
    let unchanged = read.clone();
    assert!(inspect::remove(&mut read, &ran).is_err());
    assert_eq!(read, unchanged);
}

/// A caller reading an NGAP message inside another tree keeps the location
/// of the PDU and the same reason as the direct NGAP reader.
#[test]
fn the_shared_tree_reader_explains_invalid_pdus() {
    for (value, kind) in [
        (
            tree!({"message":"UnknownMessage", "ies":[]}),
            tree::ErrorKind::NoSuchMember,
        ),
        (
            tree!({"message":"UEContextReleaseRequest", "ies":[{"RAN-UE-NGAP-ID":"invalid"}]}),
            tree::ErrorKind::Value,
        ),
    ] {
        let direct = NGAPPDU::from_tree(&value).unwrap_err();
        let err = tree::from_value::<NGAPPDU<'static>>(&value).unwrap_err();
        assert_eq!(
            err.type_name(),
            Some(<NGAPPDU as oxirush_ngap::AsnType>::NAME)
        );
        assert_eq!(err.kind(), kind);
        assert_eq!(err.at(), "");
        assert_eq!(err.reason(), direct.to_string());
        let nested = tree::read(&value, "envelope", |v, reading| {
            reading.within("pdu", v, <NGAPPDU<'static> as tree::Tree>::from_tree)
        })
        .unwrap_err();
        assert_eq!(nested.at(), "/pdu");
        assert_eq!(nested.kind(), kind);
        assert_eq!(nested.reason(), direct.to_string());
    }
}

/// `select_at`, which decodes the IE of the message that a path names alone, selects what
/// `select` selects in the tree of the PDU, errors included; `set_at` writes the PDU that
/// `set` on the tree of the PDU writes. For every path of every message of the fixtures,
/// each IE whole, and paths that select nothing or are refused.
#[test]
fn select_at_and_set_at_read_and_write_what_the_tree_of_the_pdu_does() {
    for (name, wire) in fixtures() {
        let pdu = NGAPPDU::decode(&wire).unwrap();
        let tree = pdu.to_tree();
        let listed = inspect::paths(&tree);
        let mut texts: Vec<String> = listed.iter().map(|(path, _)| path.clone()).collect();
        // Each IE of the message, by its name, and what is not there or refused.
        let ies = (tree["ies"].as_array().into_iter().flatten()).filter_map(|ie| {
            ie.as_object()?
                .keys()
                .find(|key| *key != "criticality")
                .map(str::to_owned)
        });
        texts.extend(ies.map(|ie| format!("/ngap/{}", tree::escape(&ie))));
        // Each path into an IE, with the IE named by its identifier.
        let by_id = texts.clone().into_iter().filter_map(|text| {
            let path = tree::Path::new(&text).ok()?;
            let [_, ie, rest @ ..] = path.segments() else {
                return None;
            };
            let id = (oxirush_ngap::Ngap::ie_names().iter())
                .find(|(_, name)| tree::same_name(name, ie))?
                .0;
            let rest: String = rest
                .iter()
                .map(|part| format!("/{}", tree::escape(part)))
                .collect();
            Some(format!("/ngap/@id={id}{rest}"))
        });
        texts.extend(by_id.collect::<Vec<_>>());
        texts.extend(["/ngap/@id=", "/ngap/@id=x", "/ngap/@id=99999"].map(String::from));
        texts.extend(
            ["/ngap/*", "/ngap/0", "/ngap", "", "/ngap/Nothing", "/other"].map(String::from),
        );
        for text in &texts {
            let path = tree::Path::new(text).unwrap();
            assert!(
                inspect::select(&tree, &path) == inspect::select(&tree, text),
                "{name} {text}"
            );
            let whole = inspect::select(&tree, text)
                .map(|values| values.into_iter().cloned().collect::<Vec<_>>());
            let (at, whole) = (format!("{:?}", pdu.select_at(&path)), format!("{whole:?}"));
            assert_eq!(at, whole, "{name} {text}");
        }
        // Each value set again as it is writes the PDU that the tree writes, which is the
        // PDU received.
        for (text, value) in listed {
            let path = tree::Path::new(&text).unwrap();
            let mut edited = tree.clone();
            let by_tree = inspect::set(&mut edited, &text, value.clone())
                .and_then(|()| NGAPPDU::from_tree(&edited))
                .and_then(|pdu| pdu.encode());
            let mut by_path = pdu.clone();
            let by_set_at = by_path.set_at(&path, value).and_then(|()| by_path.encode());
            assert_eq!(by_set_at.is_ok(), by_tree.is_ok(), "{name} {text}");
            if let (Ok(by_set_at), Ok(by_tree)) = (by_set_at, by_tree) {
                assert_eq!(by_set_at, by_tree, "{name} {text}");
                assert_eq!(by_set_at, wire, "{name} {text}");
            }
        }
    }
}

/// Editing one field must preserve unrelated IE values and their order, even when
/// the message has repeated IDs or an unknown open type split into PER fragments.
#[test]
fn editing_a_cause_preserves_fragmented_and_noncanonical_ies() {
    let wire = hex::decode("002a4015000003000a0002002a005500020007000f40020500").unwrap();
    let mut pdu = NGAPPDU::decode(&wire).unwrap();
    let mut ies = pdu.protocol_ies().unwrap().into_owned();
    let canonical = ies.0[1].clone();
    // The value still reads as 7, but its padding bit is set.
    ies.0[1].value = vec![0x01, 7].into();
    ies.0.insert(
        2,
        ProtocolIEField {
            id: ProtocolIEID(65000),
            criticality: Criticality::Ignore,
            value: vec![0xcc; 16_384].into(),
        },
    );
    ies.0.insert(3, canonical);
    pdu.set_protocol_ies(ies).unwrap();

    let wire = pdu.encode().unwrap();
    let mut received = NGAPPDU::decode(&wire).unwrap();
    let ids = tree::Path::new("/ngap/RAN-UE-NGAP-ID").unwrap();
    let selected = received.select_at(&ids).unwrap();
    assert_eq!(selected.len(), 2);
    assert_eq!(
        selected,
        select(&received.to_tree(), "/ngap/RAN-UE-NGAP-ID")
    );

    let before = received.protocol_ies().unwrap().into_owned();
    let cause = tree::Path::new("/ngap/Cause/radioNetwork").unwrap();
    received.set_at(&cause, tree!("unspecified")).unwrap();
    let after = received.protocol_ies().unwrap();
    assert_eq!(after.0.len(), 5);
    assert_eq!(before.0[..4], after.0[..4]);
    assert_eq!(received.select_at(&cause).unwrap(), [tree!("unspecified")]);
    let edited = received.encode().unwrap();
    // The final IE is the two-octet Cause.
    assert_ne!(before.0[4].value, after.0[4].value);
    assert!(wire[..wire.len() - 2] == edited[..edited.len() - 2]);
}
