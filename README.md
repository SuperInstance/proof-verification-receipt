# proof-verification-receipt

A stranger is handed a small Lean fixture and a receipt. The question is
whether that receipt can be re-walked from the retained bodies: whether
the named theorems sit inside a declared axiom allowlist, whether the
attested bodies still hash to the MAV2 pins, and whether a rebuild
reproduced the export bytes.

This crate answers that question for a **bounded mock corpus**. `issue()`
writes the chain. `verify()` re-walks it. The stored verdict is never
trusted.

This prototype is published to crates.io as `proof-verification-receipt` 0.1.0. Root gates and publishes.

## What a pass means on this run

The certificate is a `receipt-ledger` chain. Each implemented stage writes
one receipt. The payload digest is SHA-256 of the canonical attested body.
The body is retained so a stranger can re-hash it. A MAV2 manifest pins
those bodies.

Implemented stages on this bounded prototype:

| stage | attested body | Accept means |
|---|---|---|
| `pin-toolchain` | job pin beside the recorded running toolchain id | the recorded running id matches the pin |
| `source-tree` | sorted path+sha256 fold of the `.lean` sources | the tree digest was written |
| `hazard-scan` | `lean-trust-scan` JSON, including `coverage_complete` | scan finished with complete coverage; findings recorded |
| `axiom-audit` | ingested per-theorem footprint plus the environment census as a separate field | every named theorem's footprint is a subset of the declared allowlist |
| `export` | uncompressed **mock-export** bytes | mock export written and hashed |
| `kernel-independent` | ingested kernel log, when the job requires one | ingested exit 0 |
| `rebuild` | second **mock** export of the same source | rebuild mock-export sha256 equals the first mock-export sha256 |
| `verdict` | fold of the stages above | every required implemented stage Accept |

Fold rule: Refuse dominates Inconclusive dominates CouldNotLook dominates Accept.

The environment census may contain `sorryAx`. That is a fact about Lean
`Init`. The cheat is a named theorem whose footprint names `sorryAx` or
any axiom outside the declared allowlist.

The export on this run is a mock (`PVR-EXPORT1` over the source hash).
The axiom-audit bodies on this run are ingested mock footprints. The
`pin-toolchain` stage compares the job pin to a recorded fixture id.

## What stays `[design]`

The scout design named a 12-stage chain. Four stages are absent from this
crate:

| stage | status |
|---|---|
| `build` | `[design]` — no sandboxed `lake build` is run |
| `index` | `[design]` — `lean-export-index` 0.1.6 is not composed |
| `kernel-lean` | `[design]` — `leanchecker` / paranoid is not run |
| `compare` | `[design]` — Comparator / `--compare` is not run |

Live independent kernels (nanoda, con-leche, con-ron, lean4lean) stay
`[design]`. The ingest path scores a supplied exit code: exit 2 is
Inconclusive.

A live Lean rebuild on pin `leanprover/lean4:v4.36.0` stays `[design]`.
The implemented `rebuild` stage regenerates the mock export from the
fixture source.

## Scope of this receipt

- The crate packages a receipt over the implemented stages above.
- A clean `lean-trust-scan` is heuristic triage. Findings are recorded.
- `lean-export-index` is an index of export bytes. It is not composed here.
- A MAV pass re-hashes the attested bodies against the manifest.
- The receipt emits no faithfulness verdict. Asking for one is Refuse
  `UncertifiedClaim`.
- The job pin is `leanprover/lean4:v4.36.0`. Live Lean arms are
  CouldNotLook when that pin is absent. The K-TOOLCHAIN fixture records
  `leanprover/lean4:v4.34.0-rc2` as a non-pin running id.

## Composition (pinned)

- `receipt-ledger` `=0.1.0`
- `honest-core` `=0.1.2`
- `manifest-audit-verifier` `=0.1.1`
- `lean-trust-scan` `=0.1.6`

Zero third-party dependencies. `#![forbid(unsafe_code)]`. MSRV 1.70,
inherited from those four organs. `lean-export-index` 0.1.6 declares 1.73
and is not composed here.

Without an out-of-band ledger anchor, verify reports `OK-UNANCHORED`.

## Verify it yourself

A stranger can issue the Clean fixture and re-walk the receipt:

```rust
use proof_verification_receipt::{issue, verify};

let certificate = issue().expect("the Clean fixture issues");
let report = verify(&certificate);
assert!(report.accepted());
assert_eq!(
    report.companions().map(|c| (c.rebuild_matched, c.rebuild_compared)),
    Some((1, 1))
);
```

The rebuild companion on this run is the mock-export pair: 1 matched of 1
compared.

A flipped export byte after the MAV pin is Refuse. The first bad record
is named.

## Pre-registered kill

See `PRE-REGISTRATION.md` (sha256 `d5eb8a3d7c0d526a0e85fb8a7f69713b61ccbc732ae86e8bae221faea2e95326`). Thresholds were frozen before any plant. They are not re-tuned after measurement.

Measured outcomes for this bounded mock run are in `RESULTS.md`.

## Host

A live Riemann-scale check is out of scope. This crate targets the small
fixture corpus in `fixtures/`.

```sh
TMPDIR=/home/proart/tmp cargo test
TMPDIR=/home/proart/tmp cargo +1.70.0 test
```

## License

MIT or Apache-2.0, at your option. See `LICENSE-MIT` and `LICENSE-APACHE`.
