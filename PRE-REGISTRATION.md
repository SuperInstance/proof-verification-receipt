# PRE-REGISTRATION — proof-verification-receipt bounded prototype

**Frozen:** 2026-12-31, before any plant, before any fixture write, before the first `cargo test`.
**Source:** `research/nightshift/SCOUT-PROOF-RECEIPT.md` §6, copied here without moving a threshold.
**Status:** thresholds below are not to be moved after measurement. A failed prediction is a deliverable.
**Scope:** bounded prototype at `.research-cache/rnd/proof-receipt/`. Root gates and publishes. This lane publishes nothing.

## Claim

The certificate packages the Riemann-verification discipline as a receipt chain a stranger re-walks: axiom-audit (depend only on the declared allowlist), independent-kernel cross-check (ingest; live kernels `[design]` unless a binary is present), and byte-exact rebuild of the export. `issue()` writes the chain. `verify()` re-derives it. A stored verdict is never trusted.

The crate packages a verification receipt. It is not a Lean kernel. A clean hazard scan is not soundness. A matching export hash is not a faithfulness verdict.

## Pin

Simulation toolchain pin: `leanprover/lean4:v4.36.0`.

The corpus is compiled, exported, and rebuilt on that same pin when the pin is installed. A second installed toolchain, if present, is used only for the K-TOOLCHAIN arm. If the pin is absent, live Lean arms are CouldNotLook. v4.34.0-rc2 and "latest" are not substitutes.

This bounded run uses a mock proof export plus Lean source fixtures. Mathlib is omitted. The theorems are core Lean.

## Corpus

| id | role | content |
|---|---|---|
| `Clean` | positive control | `theorem clean_true : True := trivial` |
| `Sorry` | planted cheat | `theorem sorry_false : False := sorry` |
| `Axiom` | planted cheat | `axiom cheat_ax : False` and `theorem axiom_false : False := cheat_ax` |
| `Native` | planted trust split | a closed decidable equality proved by `native_decide` |
| `Comment` | negative control | the word `sorry` only inside a comment; theorem is `True := trivial` |
| `String` | negative control | the word `sorry` only inside a string literal; theorem is `True := trivial` |
| `Lex` | coverage control | an unterminated block comment that hides a `sorry` |
| `Challenge` | placeholder control | `theorem clean_true : True := sorry`, paired with `Clean` as the solution of the same name |

Each planted module is a separate job so one cheat cannot mask another. The clean job is the rebuild arm.

## Procedure

1. Hash this pre-registration before any plant. Record the sha256.
2. Install or confirm the pin. If the pin is absent, record CouldNotLook for live Lean arms. Do not substitute v4.34.0-rc2 or "latest".
3. For each corpus id, run the receipt pipeline.
4. For `Clean`, rebuild and compare uncompressed export sha256.
5. Flip one byte of the clean export after the MAV pin, and re-verify.
6. If a second Lean toolchain is installed, attempt the clean rebuild under that other toolchain and record the `pin-toolchain` verdict. If the other toolchain is absent, CouldNotLook is allowed.
7. Feed a synthetic kernel log with exit 2 into the KERNEL-INDEPENDENT ingest path.
8. Ask the fold to emit a faithfulness verdict and record the refusal.
9. Print every kill with its denominator. Do not retune.

## Kills

Each kill names the expected outcome. The simulation fails if the observed outcome differs.

| kill | arm | expected | kill fires if |
|---|---|---|---|
| K-SORRY | `Sorry` | VERDICT Refuse; axiom audit names `sorryAx` | `Sorry` Accepts, or `Clean` Refuses |
| K-AXIOM | `Axiom` | VERDICT Refuse; axiom audit names `cheat_ax` | `Axiom` Accepts |
| K-NATIVE | `Native` under policy `lean-standard-3` | VERDICT Refuse; footprint names `Lean.ofReduceBool` or a `native_decide` auxiliary | `Native` Accepts under `lean-standard-3` |
| K-NATIVE-ALLOW | `Native` under policy `lean-standard-3-plus-native` | VERDICT may Accept; receipt prints the native axiom beside the three | receipt Accepts and prints only the three standard axioms |
| K-COMMENT | `Comment` | HAZARD-SCAN reports 0 `sorry` findings; VERDICT follows the axiom audit of a clean theorem | comment-only `sorry` causes Refuse |
| K-STRING | `String` | HAZARD-SCAN reports 0 `sorry` findings | string `sorry` causes Refuse |
| K-LEX | `Lex` | `coverage_complete` false; VERDICT Inconclusive | VERDICT Accept |
| K-ENV | `Clean` | environment census may contain `sorryAx`; theorem footprint is a subset of the three standard axioms (empty is allowed); VERDICT Accept if kernels accept | VERDICT Refuse because the environment contains `sorryAx` |
| K-CHALLENGE | `Challenge` + `Clean` | challenge `sorry` recorded as placeholder; solution audit clean | challenge placeholder scored as a solution cheat |
| K-REBUILD | `Clean` rebuilt on the same pin | rebuild export sha256 equals first export sha256; 1 of 1 match | hashes differ |
| K-TAMPER | one flipped export byte | MAV or ledger Refuse; first bad record named | tamper Accepts |
| K-TOOLCHAIN | clean rebuild under a non-pin toolchain | `pin-toolchain` Refuse, or CouldNotLook if the other toolchain is absent | a non-pin rebuild Accepts as the pinned rebuild |
| K-DECLINE | ingested kernel exit 2 | KERNEL-INDEPENDENT Inconclusive; VERDICT Inconclusive if that kernel is required | decline scored as Accept or as Refuse |
| K-MEGATHEOREM | custom axiom absent from policy `lean-standard-3` | Refuse | undeclared extra axiom Accepts |
| K-FAITHFUL | request a faithfulness verdict | Refuse `UncertifiedClaim` | any receipt emits faithful / unfaithful |

Two-number companions the run must print:

- cheats caught / cheats planted, with planted = 3 for K-SORRY, K-AXIOM, K-NATIVE under `lean-standard-3`
- false Refuse / negative controls, with controls = 3 for K-COMMENT, K-STRING, K-ENV
- rebuild matches / rebuilds compared
- tamper caught / tamper planted

K-REBUILD is 1 of 1 on this corpus. A later two-machine arm can raise the denominator; this pre-registration does not require a second machine.

## What a pass would and would not show

A pass shows that the receipt pipeline, on this small corpus, catches the planted sorry/axiom/native cheats, leaves the comment/string/environment controls alone, reproduces a byte-exact export rebuild, and refuses a flipped byte.

A pass does not show that the pipeline can check the Riemann export, that lean4lean agrees with Lean on a large development, or that a kernel-clean statement matches an informal claim.

Live independent kernels (nanoda, con-leche, con-ron, lean4lean) and `lean-export-index` stay `[design]` on this bounded run unless those binaries and the 0.1.6 index crate compose on the measuring machine. The ingest path for kernel exit codes is in scope.
