//! Verify re-derives the receipt. The stored verdict is never trusted.

use crate::chain::{build_ledger, render_ledger};
use crate::hex::digest_hex;
use crate::issue::{derive_stages, temp_root, verdict_label, Certificate, Companions};
use crate::job::parse_job;
use crate::mav::{verify_manifest, write_bodies};
use crate::scan::{scan_named, sorry_findings};
use honest_core::{Outcome, Refusal, Verdict};
use receipt_ledger::Ledger;

/// Outcome of verifying a certificate.
#[derive(Clone, Debug)]
pub struct Report {
    verdict: Verdict,
    detail: String,
    first_bad: Option<String>,
    companions: Option<Companions>,
    ledger_outcome: Option<String>,
}

impl Report {
    /// Re-derived verdict.
    pub fn verdict(&self) -> Verdict {
        self.verdict
    }

    /// Whether the re-derived verdict is Accept.
    pub fn accepted(&self) -> bool {
        self.verdict.accepted()
    }

    /// Why, in either direction.
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// First bad record, when verification named one.
    pub fn first_bad(&self) -> Option<&str> {
        self.first_bad.as_deref()
    }

    /// Re-derived companions.
    pub fn companions(&self) -> Option<&Companions> {
        self.companions.as_ref()
    }

    /// Ledger verify line (`OK-UNANCHORED` without an out-of-band anchor).
    pub fn ledger_outcome(&self) -> Option<&str> {
        self.ledger_outcome.as_deref()
    }
}

/// Verify a certificate by re-deriving every stage from retained bodies.
pub fn verify(cert: &Certificate) -> Report {
    let job = match parse_job(&cert.job_text) {
        Ok(j) => j,
        Err(e) => {
            return refuse(
                Refusal::Malformed,
                format!("job: {e}"),
                Some("job.pvr1".into()),
            )
        }
    };

    let root = match temp_root(&format!("verify-{}", cert.fixture_id)) {
        Ok(p) => p,
        Err(e) => return refuse(Refusal::Malformed, e.to_string(), Some("temp".into())),
    };
    if let Err(e) = write_bodies(&root, &cert.bodies) {
        return refuse(Refusal::Malformed, e.to_string(), Some("bodies".into()));
    }
    if let Err(e) = std::fs::write(root.join("manifest.mav"), cert.manifest.as_bytes()) {
        return refuse(
            Refusal::Malformed,
            e.to_string(),
            Some("manifest.mav".into()),
        );
    }
    if let Err(detail) = verify_manifest(&root, &cert.manifest) {
        return Report {
            verdict: Verdict::refuse(Refusal::Malformed),
            detail: detail.clone(),
            first_bad: Some(detail),
            companions: None,
            ledger_outcome: None,
        };
    }

    let derived = match derive_stages(&job, &cert.bodies, "") {
        Ok(d) => d,
        Err(e) => return refuse(Refusal::Malformed, e.to_string(), Some("derive".into())),
    };

    let ledger = match build_ledger(&derived.stages) {
        Ok(l) => l,
        Err(e) => return refuse(Refusal::Malformed, e, Some("ledger".into())),
    };
    let ledger_text = render_ledger(&ledger);
    if cert.bodies.get("ledger.txt").map(|b| b.as_slice()) != Some(ledger_text.as_bytes()) {
        return refuse(
            Refusal::Inconsistent,
            "ledger text disagrees with re-derived chain".into(),
            Some("ledger.txt".into()),
        );
    }
    if cert.ledger_root != digest_hex(&ledger.root()) {
        return refuse(
            Refusal::Inconsistent,
            "ledger root disagrees with re-derived chain".into(),
            Some("ledger-root".into()),
        );
    }

    let ledger_outcome = match ledger.verify(None) {
        Ok(Outcome::Unanchored { records }) => format!("OK-UNANCHORED records={records}"),
        Ok(other) => format!("{other:?}"),
        Err(fault) => {
            return Report {
                verdict: Verdict::refuse(Refusal::Malformed),
                detail: format!("ledger verify: {fault}"),
                first_bad: Some(format!("{fault}")),
                companions: None,
                ledger_outcome: None,
            };
        }
    };

    if cert.stored_verdict != derived.verdict {
        return refuse(
            Refusal::Inconsistent,
            format!(
                "stored verdict {} disagrees with re-derived {}",
                verdict_label(cert.stored_verdict),
                verdict_label(derived.verdict)
            ),
            Some("verdict".into()),
        );
    }

    let solution_src = cert
        .bodies
        .get("solution.lean")
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default();
    let solution_scan = scan_named("solution.lean", &solution_src);
    let challenge_sorry = cert
        .bodies
        .get("challenge.lean")
        .map(|b| {
            let src = String::from_utf8_lossy(b);
            sorry_findings(&scan_named("challenge.lean", &src))
        })
        .unwrap_or(0);

    let companions = Companions {
        theorems_inside: derived.theorems_inside,
        theorems_named: derived.theorems_named,
        kernels_accepted: derived.kernels_accepted,
        kernels_required: derived.kernels_required,
        rebuild_matched: derived.rebuild_matched,
        rebuild_compared: derived.rebuild_compared,
        solution_sorry_findings: sorry_findings(&solution_scan),
        challenge_sorry_findings: challenge_sorry,
        coverage_complete: solution_scan.coverage_complete()
            && cert
                .bodies
                .get("challenge.lean")
                .map(|b| {
                    scan_named("challenge.lean", &String::from_utf8_lossy(b)).coverage_complete()
                })
                .unwrap_or(true),
        native_printed: derived.native_printed,
        env_axiom_count: derived.env_axiom_count,
    };

    Report {
        verdict: derived.verdict,
        detail: {
            let mut d = format!(
                "re-derived {}; theorems {}/{}; kernels {}/{}; rebuild {}/{}; env-axioms {}",
                verdict_label(derived.verdict),
                companions.theorems_inside,
                companions.theorems_named,
                companions.kernels_accepted,
                companions.kernels_required,
                companions.rebuild_matched,
                companions.rebuild_compared,
                companions.env_axiom_count
            );
            if let Ok(audit) = crate::axiom::parse_audit(&String::from_utf8_lossy(
                cert.bodies
                    .get("audit.txt")
                    .map(Vec::as_slice)
                    .unwrap_or(b""),
            )) {
                let score = crate::axiom::score_audit(&audit, &job.policy, &job.theorems);
                if !score.offenders.is_empty() {
                    d.push_str(&format!("; offenders {}", score.offenders.join(", ")));
                }
                if !score.native_printed.is_empty() {
                    d.push_str(&format!("; native {}", score.native_printed.join(", ")));
                }
            }
            d
        },
        first_bad: None,
        companions: Some(companions),
        ledger_outcome: Some(ledger_outcome),
    }
}

/// A request for a faithfulness verdict. Always Refuse `UncertifiedClaim`.
pub fn request_faithfulness(_cert: &Certificate) -> Report {
    Report {
        verdict: Verdict::refuse(Refusal::UncertifiedClaim),
        detail: "this crate emits no faithfulness verdict".into(),
        first_bad: Some("faithfulness".into()),
        companions: None,
        ledger_outcome: None,
    }
}

fn refuse(why: Refusal, detail: String, first_bad: Option<String>) -> Report {
    Report {
        verdict: Verdict::refuse(why),
        detail,
        first_bad,
        companions: None,
        ledger_outcome: None,
    }
}

/// Verify the ledger of a certificate against its own anchor.
pub fn verify_ledger_anchored(ledger: &Ledger) -> Result<Outcome, String> {
    let anchor = ledger.anchor();
    ledger.verify(Some(&anchor)).map_err(|e| e.to_string())
}
