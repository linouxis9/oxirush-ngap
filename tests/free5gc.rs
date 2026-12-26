/*
   OxiRush
   Copyright 2026 Valentin D'Emmanuele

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

//! Compare the NGAP message and its IE values with free5GC ngap v1.2.0.
//!
//! The test requires Go and Python 3. Use `NGAP_FREE5GC_CORPUS` to select a
//! tab-separated corpus with a hexadecimal PDU in the last column. The default
//! corpus is `tests/wireshark/corpus.tsv`.
//!
//! `NGAP_FREE5GC_OUTPUT` selects the report directory. Each unexplained
//! difference fails the test. The summary counts caught Go panics separately.

use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use oxirush_ngap::ngap::NGAPPDU;
use oxirush_ngap::{Deviation, ErrorKind, Fault};
use serde_json::{Value, json};

/// What the crate reads of `octets`, as one line of JSON.
fn reading(octets: &[u8]) -> Value {
    let mut entry = json!({"octets": hex::encode(octets)});
    let pdu = match NGAPPDU::decode(octets) {
        Ok(pdu) => pdu,
        Err(error) => {
            entry["error"] = json!(error.to_string());
            return entry;
        }
    };
    entry["pdu"] = json!(match pdu {
        NGAPPDU::initiatingMessage(_) => 0,
        NGAPPDU::successfulOutcome(_) => 1,
        NGAPPDU::unsuccessfulOutcome(_) => 2,
        // An extension of the CHOICE
        _ => -1,
    });
    entry["procedure"] = json!(pdu.procedure_code());
    entry["message"] = json!(format!("{:?}", pdu.kind()));
    match pdu.protocol_ies() {
        Ok(ies) => {
            let ies: Vec<Value> = ies
                .0
                .iter()
                .map(|ie| json!({"id": ie.id.0, "value": hex::encode(&*ie.value)}))
                .collect();
            entry["ies"] = json!(ies);
        }
        // A PRIVATE MESSAGE has private IEs. Every other container must decode.
        Err(error) if error.kind() == ErrorKind::WrongMessage => {
            entry["private"] = json!(true);
            return entry;
        }
        Err(error) => {
            entry["error"] = json!(error.to_string());
            return entry;
        }
    }
    match pdu.check() {
        Ok(deviations) => {
            let mut trailing = Vec::new();
            for deviation in deviations {
                if matches!(deviation.inner(), Deviation::UndecodableIe { .. }) {
                    entry["error"] = json!(deviation.to_string());
                    break;
                }
                // Compare top-level IE values only. A nested IE with the same
                // ID may have trailing octets of its own.
                if let Deviation::NotCanonical {
                    ie: Some((id, _, _)),
                    fault: Fault::TrailingOctets,
                    ..
                } = deviation
                {
                    trailing.push(id);
                }
            }
            entry["trailing"] = json!(trailing);
        }
        Err(error) => entry["error"] = json!(error.to_string()),
    }
    entry
}

#[test]
fn a_malformed_ie_container_is_a_decode_error() {
    // An ERROR INDICATION with an empty open type.
    let entry = reading(&[0x00, 0x09, 0x40, 0x00]);
    assert_eq!(entry["message"], "ErrorIndication");
    assert!(entry["error"].is_string());
    assert!(entry.get("private").is_none());
}

/// The output of `command`, which must succeed.
fn output(command: &mut Command) -> Vec<u8> {
    let output = command
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|error| panic!("{command:?}: {error}"));
    assert!(
        output.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

#[test]
#[ignore = "needs go, which fetches free5GC's NGAP library, and python3"]
fn free5gc_reads_the_pdus_as_the_crate_does() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/free5gc");
    let corpus = std::env::var_os("NGAP_FREE5GC_CORPUS")
        .map_or_else(|| here.join("../wireshark/corpus.tsv"), PathBuf::from);
    let out = std::env::var_os("NGAP_FREE5GC_OUTPUT").map_or_else(
        || Path::new(env!("CARGO_TARGET_TMPDIR")).join("free5gc"),
        PathBuf::from,
    );
    std::fs::create_dir_all(&out).expect("the output directory");

    // The library at the version of go.mod, the ids of its fields, and what it reads
    let module: Value = serde_json::from_slice(&output(
        Command::new("go")
            .args(["mod", "download", "-json", "github.com/free5gc/ngap"])
            .current_dir(&here),
    ))
    .expect("the module as JSON");
    let ids = out.join("ids.tsv");
    output(
        Command::new("python3")
            .arg("-I")
            .arg(here.join("ids.py"))
            .arg(module["Dir"].as_str().expect("the directory of the module"))
            .arg(&ids),
    );
    let free5gc = output(
        Command::new("go")
            .args(["run", "."])
            .arg(&ids)
            .arg(&corpus)
            .current_dir(&here),
    );
    let peer = std::str::from_utf8(&free5gc).expect("free5GC JSON lines");
    let corpus = std::fs::read_to_string(&corpus).expect("the corpus");
    let rows = corpus
        .lines()
        .filter(|row| !row.is_empty() && !row.starts_with('#'));
    assert_eq!(rows.clone().count(), peer.lines().count(), "PDU count");

    // Send the values directly to the comparator. They can include private data.
    let mut compare = Command::new("python3")
        .arg("-I")
        .arg(here.join("compare.py"))
        .arg("--known")
        .arg(here.join("known.tsv"))
        .arg("--output")
        .arg(&out)
        .stdin(Stdio::piped())
        .spawn()
        .expect("python3 runs");
    {
        let mut input = BufWriter::new(compare.stdin.take().unwrap());
        for (row, theirs) in rows.zip(peer.lines()) {
            let value = row.split('\t').next_back().unwrap();
            let octets = hex::decode(value).expect("a hexadecimal NGAP PDU");
            writeln!(input, "[{},{theirs}]", reading(&octets)).expect("write the two readings");
        }
        input.flush().expect("send all comparisons");
    }
    let status = compare.wait().expect("wait for the comparison");
    assert!(
        status.success(),
        "free5GC and the crate differ: {}",
        out.display()
    );
}
