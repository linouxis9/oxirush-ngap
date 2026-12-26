# Contributing to oxirush-ngap

## Pull requests

Add a test for what you change. Sign off each commit with `git commit -s` to certify the
[Developer Certificate of Origin](https://developercertificate.org/).

## Tests

```sh
cargo test
cargo test --all-features
```

The all-feature build needs about 3 GiB of memory. It also runs the README examples.

## Generated code

The generator reads TS 38.413 V19.4.0, clause 9.4. Regenerate the following files whenever the
ASN.1 or generator changes. Do not edit them by hand.

| File | Contents |
|------|----------|
| `src/ngap.rs` | The types and their codecs |
| `src/registry.rs` | Procedure codes, IE IDs and the IEs allowed in each message |
| `src/inspect_registry.rs` | The types and their members, for the feature `inspect` |
| `rasn/src/bindings.rs` | The same types for rasn, for the benchmarks |
| `fuzz/names.dict`, `fuzz/octets.dict` | The dictionaries of the fuzz targets |

The generator is in [oxirush-aper](https://github.com/linouxis9/oxirush-aper). Clone it beside
this repository at the commit in `build/revisions`. Run these commands from this repository
with Rust 1.88.0 and rustfmt, the versions used by the reproduction workflow.

```sh
curl -A "Mozilla/5.0" -O https://www.3gpp.org/ftp/Specs/archive/38_series/38.413/38413-j40.zip
python3 ../oxirush-aper/protocols/build/extract_asn1.py 38413-j40.zip
CARGO="$(command -v cargo)" cargo run --locked --manifest-path build/Cargo.toml
rustfmt --edition 2024 src/ngap.rs src/registry.rs src/inspect_registry.rs \
    rasn/src/bindings.rs
python3 ../oxirush-aper/protocols/tests/extension_sets.py ngap
```

The ASN.1 modules are not in the repository, because their text belongs to 3GPP.
`build/asn1.sha256` has their digests, and the generator refuses other modules.

The `Reproduce` workflow compares generated files with the committed versions.
The extension check independently reads the ASN.1 and compares each type with its bindings.

## What is shared with oxirush-s1ap

The two protocol crates share the following code in oxirush-aper.

| Directory of oxirush-aper | Contents |
|------|----------------|
| `src/protocol/`, `src/check.rs`, `src/inspect/` | The methods of a PDU, the macros, `check` and the JSON trees |
| `generator/` | The generator. `build/main.rs` here has the part for NGAP |
| `protocols/build/`, `protocols/tests/` | The scripts for the ASN.1, the revisions, the package and the fixtures |
| `protocols/fuzz/`, `protocols/benches/` | The fuzz targets and the benchmarks |
| `.github/workflows/` | The jobs that the workflows here call |

### Use another revision of oxirush-aper

1. Write the commit in `build/revisions`, and check it out beside this repository.
2. Run `python3 ../oxirush-aper/protocols/build/pin.py`. It writes the commit in `Cargo.toml` and
   in the workflows.
3. Generate the code again.
4. Run `python3 ../oxirush-aper/protocols/build/pin.py --check`. Commit the updated references
   and generated files together.

This crate needs an exact version of oxirush-aper. Release oxirush-aper, oxirush-ngap and
oxirush-s1ap together.

## Fixtures

The fixture directory is `tests/fixtures/`.

| File | Contents |
|------|----------------|
| `messages.tsv` | 144 messages with only their mandatory IEs |
| `vectors.tsv` | 479 vectors covering IE values, alternatives, bounds and fragmented strings and lists |
| `later.tsv` | 9 messages with additions of a later version |
| `captured.tsv` | 177 PDUs that other implementations sent |
| `trees.tsv` | The digest of the tree of each PDU, written by this crate |
| `null_paths.tsv` | The paths of the values of the type NULL |
| `fuzzed.tsv` | PDUs that made a fuzz target fail |

pycrate 0.8.1 encoded the first three files from the ASN.1. The captures use test subscribers.

| Sender | PDUs |
|--------|------|
| Open5GS v2.8.0, AMF | 85 |
| free5GC v4.2.3, AMF | 79 |
| PacketRusher 20250225, gNB | 13 |

The captured PDUs cover 18 of the 144 message types. They come from lab networks.

### Write the fixtures again

Follow [Generated code](#generated-code) to extract the ASN.1 modules first.

```sh
python3 -m venv venv && venv/bin/pip install pycrate==0.8.1
venv/bin/python ../oxirush-aper/protocols/tests/fixtures/generate.py
```

Use `--check` to compare files without rewriting them. The script describes
the vector categories and known limitations of pycrate.

For an intentional tree format change, run the following commands. Inspect the diff of
`trees.tsv` and check that each re-encoded PDU retains its digest.

```sh
OXIRUSH_BLESS=1 cargo test --features inspect --test trees
cargo test --features inspect --test trees
```

### Compare them with other implementations

The ordinary tests decode the fixtures. These independent comparisons require external tools.

- pycrate writes the values of its vectors as JSON and the crate encodes them.

  ```sh
  venv/bin/python ../oxirush-aper/protocols/tests/fixtures/generate.py --check --values values.jsonl
  REFERENCE_VALUES=values.jsonl cargo test --features inspect --test vectors -- --ignored
  ```

- Wireshark reads the vectors and captures. Install `tshark` and `text2pcap` first.

  ```sh
  python3 ../oxirush-aper/protocols/tests/fixtures/dissect.py
  cargo test --test plmn_identity tshark_reads_the_identities_of_the_paging -- --ignored --exact
  ```

## Compare NGAP fields with TShark

Install TShark 4.6.4 and Python 3. Check out the matching oxirush-aper revision as described
under [Generated code](#generated-code). The ignored test compares the fields in
`tests/wireshark/corpus.tsv` and checks differences against `tests/wireshark/known.tsv`.

```sh
cargo test --features inspect --test wireshark -- --ignored --nocapture
```

Set `NGAP_WIRESHARK_CORPUS` to compare a different file.
Use `NGAP_WIRESHARK_OUTPUT` to choose a report directory.
The test requires actual field comparisons. Missing tools or an incompatible TShark
version fail this explicit run.

## Comparison with free5GC

The test compares the crate with free5GC ngap v1.2.0 from free5GC v4.3.0.
Install Python 3 and the Go version in `tests/free5gc/go.mod`.
The default input is `tests/wireshark/corpus.tsv`.

```sh
python3 -I tests/free5gc/compare_test.py
cargo test --release --test free5gc -- --ignored --nocapture
```

Set `NGAP_FREE5GC_CORPUS` to compare a different file.
Use `NGAP_FREE5GC_OUTPUT` to choose a report directory.
The test fails if no IE values were compared or a difference has no entry in
`tests/free5gc/known.tsv`. The report counts caught Go panics separately.

Both comparisons accept tab-separated rows with the hexadecimal PDU in the final column.
Use synthetic inputs and keep the original corpus private. The reports refer to PDU positions.

## Fuzzing

```sh
cargo install cargo-fuzz
../oxirush-aper/protocols/fuzz/seed.sh
cargo +nightly fuzz run decode -- -max_total_time=60 -max_len=4096 -dict=fuzz/octets.dict
cargo +nightly fuzz run edit -- -max_total_time=60 -max_len=1024 -len_control=0 -dict=fuzz/names.dict
```

`seed.sh` fills the corpora from the fixtures. Each target also checks a specific property.

| Target | Input | Check |
|--------|---|------------------------|
| `decode` | Any octets | A PDU encodes and decodes to the same PDU |
| `exact` | Any octets | A PDU encodes to the same octets, unless `check` finds a fault of the encoding |
| `json` | Any octets | The tree of a PDU gives the same PDU back, and every path selects its value |
| `paths` | Any path and value | The functions of `inspect` return a value or an error |
| `edit` | Edits of a fixture | Only the edited IEs change |
| `tree` | A tree with any IEs | Its PDU encodes and decodes to the same tree |
| `transfer` | Any octets inside a fixture | The PDU encodes and decodes to the same tree |
| `jer` | A fixture as pycrate writes it, with changes | The PDU encodes and decodes to the same tree |
| `walker` | Any octets in an IE | The tree and the typed decoder read the same value |
| `generated` | A message from the protocol tables | The tree round-trips and the checker finds no unexpected deviation |

CI runs each target for a minute on a push. Scheduled fuzz runs use a longer budget.

## Benchmarks

Run the benchmark package from the root of this repository.

```sh
cd benches
cargo bench --bench codec -- decode/            # time
cargo bench --bench allocations                 # allocations
cargo bench --bench heap -- to-tree/fixtures    # where they are made
```

From `benches/`, profile an operation with [pprof](https://crates.io/crates/pprof).

```sh
cargo bench --bench codec -- --profile-time 10 to-tree/fixtures
go tool pprof -top target/criterion/to-tree/fixtures/profile/profile.pb
```

With `PROFILE=flamegraph` in the environment, it writes a `flamegraph.svg` instead. See
[`benches/README.md`](benches/README.md) for the figures.
