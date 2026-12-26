# NGAP benchmarks

The codec comparison uses six PDUs from [compare/pdus.tsv](compare/pdus.tsv).
The full decoder reads every IE as its Rust type. It leaves embedded transfers as octets
and drops the values after each call. The envelope measurement stops before the IEs.

The tables show version 0.8.0 (`e09770b`), measured on 2026-11-15.
The test ran on core 3 of an Intel Xeon E5-2680 v4 (Broadwell, 2.4 GHz).
The KVM guest used NUMA node 0, Linux 7.0 and Rust 1.100.0.

## Run the comparison

Check out oxirush-aper beside this repository at the revision in `build/revisions`.
From this repository's root, run the following command. The script downloads the other codecs.

```sh
python3 ../oxirush-aper/protocols/benches/compare/compare.py --core 3
```

The current harness uses rasn 0.30. To reproduce the historical comparison with rasn 0.29,
use `e09770b` and the APER revision from that checkout.

## The six PDUs

The encoder starts from the decoded IE values. The harness compares the result with the
input bytes before timing the encoder. The timing excludes message checks and transfer decoding.

### Decoding in nanoseconds per call

| PDU (octets) | this crate, the envelope alone | this crate | rasn 0.29 | hampi 0.7.2 | asn1c (Open5GS 2.8.0) | free5GC ngap 1.2.0 | pycrate 0.8.1 |
|---|---|---|---|---|---|---|---|
| UEContextReleaseRequest (25) | 29 | 206 | 1,052 | 1,198 | 3,431 | 2,186 | 125,142 |
| InitialUEMessage (70) | 30 | 323 | 2,267 | 3,290 | 5,844 | 3,745 | 233,039 |
| InitialContextSetupRequest (212) | 30 | 899 | 6,073 | 8,437 | 13,452 | 8,669 | 812,835 |
| NGSetupResponse (58) | 30 | 633 | 3,194 | 4,650 | 7,124 | 4,701 | 322,949 |
| PDUSessionResourceSetupRequest (192) | 30 | 368 | 1,994 | 3,570 | 6,630 | 4,087 | 497,047 |
| HandoverRequest (238) | 31 | 973 | 6,664 | 9,681 | 15,316 | 9,552 | 873,394 |

### Encoding in nanoseconds per call

| PDU (octets) | this crate | rasn 0.29 | hampi 0.7.2 | asn1c (Open5GS 2.8.0) | free5GC ngap 1.2.0 | pycrate 0.8.1 |
|---|---|---|---|---|---|---|
| UEContextReleaseRequest (25) | 158 | 2,204 | 2,137 | 1,976 | 1,199 | 82,217 |
| InitialUEMessage (70) | 216 | 3,178 | 3,875 | 3,282 | 1,766 | 141,552 |
| InitialContextSetupRequest (212) | 573 | 6,633 | 9,388 | 7,505 | 3,953 | 557,557 |
| NGSetupResponse (58) | 302 | 3,646 | 4,697 | 3,412 | 2,085 | 199,897 |
| PDUSessionResourceSetupRequest (192) | 263 | 3,281 | 5,095 | 4,422 | 2,321 | 365,377 |
| HandoverRequest (238) | 615 | 7,664 | 10,663 | 8,608 | 4,487 | 601,733 |

## HandoverRequest counters

|  | this crate | rasn 0.29 | hampi 0.7.2 | asn1c (Open5GS 2.8.0) | free5GC ngap 1.2.0 | pycrate 0.8.1 |
|---|---|---|---|---|---|---|
| decode ns | 973 | 6,664 | 9,681 | 15,316 | 9,552 | 873,394 |
| decode cycles | 2,817 | 19,486 | 27,976 | 43,666 | 34,453 | 2,521,899 |
| decode instructions | 6,827 | 40,254 | 69,558 | 118,852 | 95,444 | 4,475,049 |
| decode allocations | 3 | 35 | 76 | 121 | 179 |  |
| decode octets allocated | 584 | 2,168 | 7,641 | 15,532 | 2,952 |  |
| encode ns | 615 | 7,664 | 10,663 | 8,608 | 4,487 | 601,733 |
| encode cycles | 1,759 | 22,195 | 30,608 | 24,359 | 16,432 | 1,730,210 |
| encode instructions | 4,436 | 47,035 | 89,813 | 65,578 | 42,703 | 2,984,052 |
| encode allocations | 2 | 53 | 27 | 32 | 36 |  |
| encode octets allocated | 497 | 2,171 | 2,315 | 4,504 | 1,184 |  |
| most memory held, KiB | 4,364 | 5,256 | 4,086 | 6,392 | 9,566 | 36,828 |

## How the comparison works

- Each time is the median of ten rounds. Each implementation runs in turn.
- The script reports a ratio only if the ranges do not overlap and the medians differ by more than 10%.
- `perf stat` estimates cycles and instructions by subtracting counters for N calls from
  counters for 2N calls. Pass `--perf ""` to skip counters.
- Rust uses a counting allocator. The C measurement counts allocation calls. Go uses
  `runtime.MemStats`. No allocation count is available for Python.
- Peak resident memory (`VmHWM`) includes the runtime.

| Implementation | Version |
|---|---|
| rasn, hampi | 0.29.0 and 0.7.2, from crates.io |
| asn1c | The generated code of Open5GS v2.8.0 |
| free5GC ngap | v1.2.0, with Go 1.27.4 |
| pycrate | 0.8.1, with Python 3.14 |

## Reading the IEs

Each column reports the median of ten runs on one core. The first pair of columns measures
`decode_value()` followed by `extract_ngap_ies!` on the decoded message.
Calling the macro on the PDU reads the selected IEs directly.
Use `ie::<T>()` to read one IE.

| Message | The first IE: `decode_value()`, then the macro | Allocations | The macro on the PDU | Allocations | `ie::<T>()` | Allocations | Every IE: `decode_value()`, then the macro | Allocations | The macro on the PDU | Allocations |
|---|---|---|---|---|---|---|---|---|---|---|
| An INITIAL CONTEXT SETUP REQUEST of 2 PDU sessions and a NAS-PDU of 1,500 octets | 221 ns | 1 | 72 ns | 0 | 46 ns | 0 | 1,126 ns | 3 | 963 ns | 2 |
| A PDU SESSION RESOURCE SETUP REQUEST of 8 PDU sessions | 133 ns | 1 | 44 ns | 0 | 46 ns | 0 | 865 ns | 2 | 793 ns | 1 |
| A HANDOVER REQUIRED of a container of 4,000 octets | 176 ns | 1 | 56 ns | 0 | 46 ns | 0 | 598 ns | 2 | 474 ns | 1 |
| A PAGING of 16 tracking areas | 191 ns | 1 | 102 ns | 0 | 110 ns | 0 | 991 ns | 2 | 924 ns | 1 |

```sh
cd benches && cargo run --release --bin readers --features readers
```

## Checking a PDU

These medians cover ten runs. `check()` decodes the known IE values.
`check_structure()` checks only the container.

| PDU (octets) | `check()` | Allocations | `check_structure()` | Allocations | `check()` / `check_structure()` |
|---|---|---|---|---|---|
| UEContextReleaseRequest (25) | 820 ns | 6 | 258 ns | 3 | 3.2x |
| InitialUEMessage (70) | 1,454 ns | 10 | 337 ns | 3 | 4.3x |
| InitialContextSetupRequest (212) | 3,624 ns | 21 | 508 ns | 3 | 7.1x |
| NGSetupResponse (58) | 1,792 ns | 12 | 304 ns | 3 | 5.9x |
| PDUSessionResourceSetupRequest (192) | 1,433 ns | 11 | 278 ns | 3 | 5.2x |
| HandoverRequest (238) | 4,146 ns | 24 | 526 ns | 3 | 7.9x |

```sh
cd benches && cargo run --release --bin checks
```

## Building the crate

Each time is the median of five clean builds with `cargo build -j 5` and Rust 1.88.
Each build includes dependencies. The last column disables debug information.

| Build | Time | Peak memory | Peak memory, `CARGO_PROFILE_DEV_DEBUG=0` |
|-------|------|-------------|------------------------------------------|
| No feature | 20 s | 1.05 GiB | 0.93 GiB |
| `inspect` | 30 s | 1.61 GiB | 1.36 GiB |
| `inspect`, `--release` | 57 s | 1.47 GiB | the same |

```sh
python3 ../oxirush-aper/protocols/benches/build_cost.py +1.88.0 --features inspect
```

## A very large message

This 393 KB message repeats one IE 65,535 times. Each time is the median of ten runs.

| Operation | Time |
|---|---|
| `decode` | 0.04 ms |
| `check` | 14.2 ms |
| `to_tree` | 25 ms, with 9.4 MB of memory |
| `from_tree` | 11.5 ms |
| `inspect::paths` | 27 ms |
| An edit at a path | 0.006 ms |

```sh
cd benches && cargo bench --bench scale
```
