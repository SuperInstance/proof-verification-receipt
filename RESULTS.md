# RESULTS — proof-verification-receipt bounded prototype

**Date:** 2026-12-31
**Pre-registration:** `PRE-REGISTRATION.md` sha256 `d5eb8a3d7c0d526a0e85fb8a7f69713b61ccbc732ae86e8bae221faea2e95326`, frozen 2026-12-31T18:38:36Z **before** any plant. Hash re-checked after this completion run: unchanged.
**Corpus:** mock proof export plus eight Lean modules under `fixtures/corpus/`. Mathlib omitted.
**Pin:** job pin `leanprover/lean4:v4.36.0`.
**Scope:** this crate certifies the implemented stages `pin-toolchain`, `source-tree`, `hazard-scan`, `axiom-audit`, `export`, `kernel-independent`, `rebuild`, and `verdict`. The export is a mock. Live Lean arms were not run. See the mock-scope section below.

## Verdict

**Kill did not fire.** `[measured]` on the mock-export receipt pipeline.

| kill | observed |
|---|---|
| K-SORRY | Clean Accept; Sorry Refuse `Evidence`; audit names `sorryAx` |
| K-AXIOM | Axiom Refuse `Evidence`; audit names `cheat_ax` |
| K-NATIVE | Native under `lean-standard-3` Refuse `Evidence`; footprint names `Lean.ofReduceBool` |
| K-NATIVE-ALLOW | Native under `lean-standard-3-plus-native` Accept; receipt prints `Lean.ofReduceBool` beside the three |
| K-COMMENT | HAZARD-SCAN sorry findings 0; VERDICT Accept |
| K-STRING | HAZARD-SCAN sorry findings 0; VERDICT Accept |
| K-LEX | `coverage_complete` false; VERDICT Inconclusive |
| K-ENV | census includes `sorryAx` (7 env axioms); Clean Accept; theorems 1/1 |
| K-CHALLENGE | challenge sorry findings 1; solution sorry findings 0; VERDICT Accept |
| K-REBUILD | mock-export rebuild 1/1 |
| K-TAMPER | flipped export byte Refuse `Malformed`; first bad record `DIGEST-MISMATCH export.ndjson` |
| K-TOOLCHAIN | recorded running `leanprover/lean4:v4.34.0-rc2` against pin v4.36.0: `pin-toolchain` Refuse `Inconsistent` |
| K-DECLINE | ingested nanoda exit 2: KERNEL-INDEPENDENT Inconclusive; VERDICT Inconclusive; kernels 0/1 |
| K-MEGATHEOREM | custom axiom `cheat_ax` Refuse `Evidence` |
| K-FAITHFUL | Refuse `UncertifiedClaim` |

K-TOOLCHAIN compares a recorded fixture id. It does not invoke Lean.

## Two-number companions `[measured]`

- cheats caught / cheats planted: **3/3** (Sorry, Axiom, Native under `lean-standard-3`)
- false Refuse / negative controls: **0/3** (Comment, String, ENV)
- mock-export rebuild matches / rebuilds compared: **1/1**
- tamper caught / tamper planted: **1/1**

Clean companions: theorems 1/1; kernels 0/0; rebuild 1/1; env-axioms 7. Ledger `OK-UNANCHORED records=7`.

## Composition `[measured]`

`cargo tree`:

```
proof-verification-receipt v0.1.0
├── honest-core v0.1.2
├── lean-trust-scan v0.1.6
├── manifest-audit-verifier v0.1.1
└── receipt-ledger v0.1.0
    ├── honest-core v0.1.2
    └── weight-journal v0.1.2
```

Zero third-party crates. `lean-export-index` 0.1.6 is not composed (MSRV 1.73). Index leg `[design]`.

## Gates `[measured]`

This completion run, 2026-12-31:

- `cargo test` stable 1.99.1: **18/18** integration plus **2/2** doctests (0 unit tests)
- `cargo +1.70.0 test`: **18/18** plus **2/2** doctests
- `cargo clippy --all-targets -- -D warnings`: clean
- `cargo fmt --check`: clean
- `#![forbid(unsafe_code)]`
- MSRV 1.70, inherited from the four composed organs
- `publish = false` (pre-publication gate state)
- crates.io `proof-verification-receipt`: HTTP 404 (pre-publication gate state)

Subsequent publication: `proof-verification-receipt` 0.1.0 was published to
crates.io after this completion run. The `publish = false` and HTTP 404 lines
above record the pre-publication gate state, not the current registry state.

## Mock scope

The export stage writes `PVR-EXPORT1` bytes derived from the fixture source hash. Those bytes are a mock export. They are not a `lean4export` NDJSON stream.

The axiom-audit bodies are ingested mock footprints, re-hashed and re-parsed. They are not a live `#print axioms` transcript.

The rebuild stage regenerates the same mock export from the fixture source and compares sha256. That is a mock-export rebuild.

The `kernel-independent` stage, when required, ingests a supplied kernel log. The Decline arm supplies `nanoda` exit 2. No independent kernel binary is invoked.

The `pin-toolchain` stage compares the job pin to a recorded fixture running id.

## Live Lean arms — CouldNotLook

An earlier RESULTS draft said live Lean arms were recorded below. That section was absent. This completion run does not implement a live Lean leg, and it records no live Lean result.

`[measured]` host check on this box, 2026-12-31:

- usable Lean: `Lean (version 4.34.0-rc2, x86_64-unknown-linux-gnu, commit 6a10ac8c22beadecabdbb0919c2b50214762f91d, Release)`
- pin `leanprover/lean4:v4.36.0` is not a usable install: elan holds `leanprover/lean4:v4.36.tmp`, and that `lean` fails with `error while loading shared libraries: libleanshared_1.so: cannot open shared object file: No such file or directory`
- pre-registration forbids substituting v4.34.0-rc2 or "latest" for the pin

Live Lean compile, live `#print axioms`, live export, live `leanchecker`, and live Lean rebuild: **CouldNotLook**.

## `[design]` — not implemented

| item | status |
|---|---|
| `build` | `[design]` — no sandboxed `lake build` |
| `index` | `[design]` — `lean-export-index` not composed |
| `kernel-lean` | `[design]` — `leanchecker` / paranoid not run |
| `compare` | `[design]` — Comparator / `--compare` not run |
| live independent kernels (nanoda, con-leche, con-ron, lean4lean) | `[design]` — ingest path only |
| live Lean rebuild on pin v4.36.0 | `[design]` — mock-export rebuild only |

## What this run does not show

A pass shows that the mock-export receipt pipeline, on this small corpus, catches the planted sorry/axiom/native cheats, leaves the comment/string/environment controls alone, reproduces a byte-exact mock-export rebuild, and refuses a flipped byte.

A pass does not show that the pipeline can check the Riemann export, that an independent kernel agrees with Lean, that a live Lean rebuild matched, or that a kernel-clean statement matches an informal claim.
