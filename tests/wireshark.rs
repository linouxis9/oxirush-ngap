/*
   OxiRush
   Copyright 2025-2026 Valentin D'Emmanuele

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

   http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
*/

//! Compare decoded NGAP fields against TShark 4.6.4.
//!
//! The test requires Python 3 and the sibling checkout of oxirush-aper.
//! Each difference needs an entry in `tests/wireshark/known.tsv`.
//!
//! Other PDUs are compared with `NGAP_WIRESHARK_CORPUS=<rows>`, rows as those
//! of the corpus, and `NGAP_WIRESHARK_OUTPUT=<directory>` keeps the report:
//! `cargo test --features inspect --test wireshark -- --ignored --nocapture`.

#![cfg(feature = "inspect")]

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use oxirush_ngap::inspect;
use oxirush_ngap::ngap::NGAPPDU;
use oxirush_utils::tree::Value as Tree;
use serde_json::{Value, json};

/// The containers of a handover in the tree, decoded where the message says which
/// type their octets carry: TS 38.413 gives them by reference (§9.3.1.20, §9.3.1.21),
/// and they are an NG-RAN node's own when the HandoverType of the message is a
/// handover within the 5GS or to it from the EPS, and in a HANDOVER REQUEST
/// ACKNOWLEDGE, which the target NG-RAN node sends. This is the choice that Wireshark
/// makes; for another HandoverType, or none, the octets stay.
fn containers(tree: &mut Tree) {
    let ies = tree
        .get("ies")
        .and_then(Tree::as_array)
        .cloned()
        .unwrap_or_default();
    let to_ngran = ies.iter().any(|ie| {
        matches!(
            ie.get("HandoverType").and_then(Tree::as_str),
            Some("intra5gs" | "eps-to-5gs")
        )
    });
    let acknowledge =
        tree.get("message").and_then(Tree::as_str) == Some("HandoverRequestAcknowledge");
    for (index, ie) in ies.iter().enumerate() {
        for (container, carried, decoded_when) in [
            (
                "SourceToTarget-TransparentContainer",
                "SourceNGRANNode-ToTargetNGRANNode-TransparentContainer",
                to_ngran,
            ),
            (
                "TargetToSource-TransparentContainer",
                "TargetNGRANNode-ToSourceNGRANNode-TransparentContainer",
                to_ngran || acknowledge,
            ),
        ] {
            if !decoded_when || !ie.get(container).is_some_and(Tree::is_string) {
                continue;
            }
            let mut opened = tree.clone();
            if inspect::open(&mut opened, &format!("/ngap/{index}/{carried}")).is_err() {
                continue;
            }
            // Octets that do not decode as the type keep their place in the tree
            let value = &opened["ies"][index][container][carried];
            if value.get("octets").is_none() {
                *tree = opened;
            }
        }
    }
}

/// What the crate reads of `octets`, as one line of JSON. The tree is
/// written as the crate prints it, whose objects keep the order of the PDU.
fn reading(octets: &[u8]) -> String {
    let head = json!({"octets": hex::encode(octets)}).to_string();
    let head = head.trim_end_matches('}');
    match NGAPPDU::decode(octets) {
        Ok(pdu) => {
            let check: Value = match pdu.check() {
                Ok(deviations) => deviations.iter().map(ToString::to_string).collect(),
                Err(error) => json!([format!("error: {error}")]),
            };
            let mut tree = pdu.to_tree();
            containers(&mut tree);
            format!("{head},\"check\":{check},\"tree\":{tree}}}")
        }
        Err(error) => format!("{head},\"error\":{}}}", json!(error.to_string())),
    }
}

#[test]
#[ignore = "requires TShark 4.6.4, Python 3 and the sibling oxirush-aper checkout"]
fn wireshark_reads_the_pdus_as_the_crate_does() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/wireshark");
    let compare = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../oxirush-aper/protocols/tests/wireshark/compare.py");
    assert!(compare.is_file(), "missing {}", compare.display());
    let corpus = std::env::var_os("NGAP_WIRESHARK_CORPUS")
        .map_or_else(|| here.join("corpus.tsv"), PathBuf::from);
    let output = std::env::var_os("NGAP_WIRESHARK_OUTPUT").map_or_else(
        || Path::new(env!("CARGO_TARGET_TMPDIR")).join("wireshark"),
        PathBuf::from,
    );
    std::fs::create_dir_all(&output).expect("the output directory");

    let rows = std::fs::read_to_string(&corpus).expect("the corpus");
    let mut lines = String::new();
    for row in rows
        .lines()
        .filter(|row| !row.trim().is_empty() && !row.starts_with('#'))
    {
        let octets = row.split('\t').next_back().expect("a column");
        let octets = hex::decode(octets).expect("a hexadecimal NGAP PDU");
        writeln!(lines, "{}", reading(&octets)).expect("a line");
    }
    assert!(!lines.is_empty(), "the corpus contains no NGAP PDUs");
    let mut child = Command::new("python3")
        .arg("-I")
        .arg(&compare)
        .arg("--protocol")
        .arg("ngap")
        .arg("--corpus")
        .arg(&corpus)
        .arg("--crate")
        .arg("-")
        .arg("--mapping")
        .arg(here.join("mapping.tsv"))
        .arg("--known")
        .arg(here.join("known.tsv"))
        .arg("--output")
        .arg(&output)
        .stdin(Stdio::piped())
        .spawn()
        .expect("python3 runs");
    let sent = child.stdin.take().unwrap().write_all(lines.as_bytes());
    let status = child.wait().expect("wait for the comparison");
    sent.expect("send the decoded PDUs to the comparator");
    assert!(
        status.success(),
        "Wireshark and the crate differ: {}",
        output.display()
    );
}
