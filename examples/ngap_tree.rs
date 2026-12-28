//! Decodes a PDU, prints each value with its path, edits one IE, adds two and encodes the
//! PDU again.
//!
//! ```sh
//! cargo run --example ngap_tree --features tree
//! ```

use oxirush_ngap::tree;
use oxirush_ngap::{Ngap, ngap::NGAPPDU, paths};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // NG SETUP REQUEST: GlobalRANNodeID, SupportedTAList and DefaultPagingDRX.
    let wire = hex::decode(
        "00150025000003001b00080002f839000000000066000d000060b72f0002f839000002c80015400100",
    )?;
    let pdu = NGAPPDU::decode(&wire)?;
    let mut tree = pdu.to_tree();

    // The name of the message, then each value with its path.
    let set = Ngap::object_set(pdu.direction(), pdu.procedure_code());
    let name = set.ok_or("no message of the specification")?.name;
    println!("{name}");
    for (path, value) in paths::paths(&tree) {
        println!("{path} = {value}");
    }

    // The PLMN identity is "208-93", and the TAC and the SST are numbers.
    let area = "/ngap/SupportedTAList/0";
    let tac = format!("{area}/tAC");
    let plmn = format!("{area}/broadcastPLMNList/0/pLMNIdentity");
    assert_eq!(paths::select(&tree, &tac)?, [&tree!(0x60b72f)]);
    assert_eq!(paths::select(&tree, &plmn)?, [&tree!("208-93")]);

    // Edit an IE. The other IEs keep their octets.
    paths::set(&mut tree, &tac, tree!(7))?;
    paths::set(&mut tree, &plmn, tree!("001-01"))?;

    // The NG Setup object set places the node name before the tracking areas.
    let name = tree!({"RANNodeName": "gnb-1"});
    paths::insert(&mut tree, "/ngap/SupportedTAList", name)?;

    // Add an unknown IE as octets, before the paging DRX.
    let unknown = tree!({"60000": {"octets": "C0FFEE"}, "criticality": "ignore"});
    paths::insert(&mut tree, "/ngap/DefaultPagingDRX", unknown)?;

    // Encode the tree.
    let edited = NGAPPDU::from_tree(&tree)?;
    let octets = edited.encode()?;
    let received = NGAPPDU::decode(&octets)?;
    let deviations = received.check()?;
    assert_eq!(deviations.len(), 1);
    assert_eq!(
        deviations[0].ie(),
        Some((60000, oxirush_ngap::Criticality::Ignore))
    );
    assert!(!deviations[0].rejects());
    println!("Edited {received}, {} bytes", octets.len());

    // An IE that was not edited has the same octets.
    let (before, after) = (pdu.protocol_ies()?, received.protocol_ies()?);
    assert_eq!(before.0[0], after.0[0]);
    assert_eq!(before.0[2], after.0[4]);
    assert_eq!(&*after.0[3].value, [0xc0, 0xff, 0xee]);

    Ok(())
}
