//! Issue a certificate from a fixture job and retained bodies.

use crate::axiom::{parse_audit, score_audit};
use crate::chain::{build_ledger, render_ledger, Stage};
use crate::export::{mock_export, parse_kernel, render_kernel, render_pin};
use crate::fixture::fixture;
use crate::fold::fold;
use crate::hex::{digest_hex, sha256_hex};
use crate::job::parse_job;
use crate::mav::{render_manifest, write_bodies};
use crate::scan::{merge_scans, scan_json, scan_named, scan_verdict, sorry_findings};
use honest_core::{Refusal, Verdict};
use receipt_ledger::Ledger;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Two-number companions printed beside the verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Companions {
    /// Theorems whose footprint sat inside the allowlist.
    pub theorems_inside: usize,
    /// Theorems named.
    pub theorems_named: usize,
    /// Kernels that accepted.
    pub kernels_accepted: usize,
    /// Kernels required.
    pub kernels_required: usize,
    /// Rebuild exports that matched.
    pub rebuild_matched: usize,
    /// Rebuild exports compared.
    pub rebuild_compared: usize,
    /// Hazard-scan sorry findings on the solution module.
    pub solution_sorry_findings: usize,
    /// Hazard-scan sorry findings on the challenge module.
    pub challenge_sorry_findings: usize,
    /// Whether scan coverage was complete.
    pub coverage_complete: bool,
    /// Native axioms printed beside the three, when admitted.
    pub native_printed: Vec<String>,
    /// Environment axiom count.
    pub env_axiom_count: usize,
}

/// An issued certificate: attested bodies, MAV2 manifest, ledger, verdict.
#[derive(Clone, Debug)]
pub struct Certificate {
    /// Corpus id.
    pub fixture_id: String,
    /// Job text.
    pub job_text: String,
    /// Attested bodies, keyed by artifact path.
    pub bodies: BTreeMap<String, Vec<u8>>,
    /// MAV2 manifest text.
    pub manifest: String,
    /// Folded verdict stored at issue. Verify re-derives; it does not trust this.
    pub stored_verdict: Verdict,
    /// Companions stored at issue.
    pub companions: Companions,
    /// Ledger root hex.
    pub ledger_root: String,
    /// Ledger text.
    pub ledger_text: String,
    /// Stage verdicts in order, excluding the final fold receipt.
    pub stage_verdicts: Vec<(&'static str, Verdict)>,
}

/// Why issue failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IssueError {
    /// Unknown fixture.
    UnknownFixture(String),
    /// Job refused.
    Job(String),
    /// I/O or ledger.
    Internal(String),
}

impl core::fmt::Display for IssueError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnknownFixture(id) => write!(f, "unknown fixture {id}"),
            Self::Job(e) => write!(f, "job: {e}"),
            Self::Internal(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for IssueError {}

/// Issue the Clean fixture certificate.
pub fn issue() -> Result<Certificate, IssueError> {
    issue_named("Clean")
}

/// Issue a named fixture certificate.
pub fn issue_named(id: &str) -> Result<Certificate, IssueError> {
    let fix = fixture(id).ok_or_else(|| IssueError::UnknownFixture(id.to_string()))?;
    let job = parse_job(&fix.job).map_err(|e| IssueError::Job(e.to_string()))?;

    let mut bodies = BTreeMap::new();
    bodies.insert("job.pvr1".into(), fix.job.as_bytes().to_vec());
    bodies.insert(
        "pin.txt".into(),
        render_pin(&job.pin, fix.running, "ingest").into_bytes(),
    );
    bodies.insert("solution.lean".into(), fix.solution.as_bytes().to_vec());
    if let Some((name, src)) = fix.challenge {
        let _ = name;
        bodies.insert("challenge.lean".into(), src.as_bytes().to_vec());
    }
    bodies.insert("audit.txt".into(), fix.audit.as_bytes().to_vec());

    let solution_scan = scan_named("solution.lean", fix.solution);
    let challenge_scan = fix
        .challenge
        .map(|(_name, src)| scan_named("challenge.lean", src));
    let solution_sorry = sorry_findings(&solution_scan);
    let challenge_sorry = challenge_scan.as_ref().map(sorry_findings).unwrap_or(0);
    let merged = merge_scans(solution_scan, challenge_scan);
    let coverage_complete = merged.coverage_complete();
    bodies.insert("scan.json".into(), scan_json(&merged).into_bytes());

    let export = mock_export("solution.lean", fix.solution.as_bytes());
    let rebuild = mock_export("solution.lean", fix.solution.as_bytes());
    bodies.insert("export.ndjson".into(), export.clone());
    bodies.insert("rebuild.ndjson".into(), rebuild.clone());

    if let Some((name, exit)) = fix.kernel {
        bodies.insert("kernel.txt".into(), render_kernel(name, exit).into_bytes());
    }

    let derived = derive_stages(&job, &bodies, fix.running)?;
    if let Some(scan_stage) = derived
        .stages
        .iter()
        .find(|s| s.action_kind == "hazard-scan")
    {
        bodies.insert("scan.json".into(), scan_stage.body.clone());
    }
    let ledger = build_ledger(&derived.stages).map_err(IssueError::Internal)?;
    let ledger_text = render_ledger(&ledger);
    bodies.insert("ledger.txt".into(), ledger_text.as_bytes().to_vec());

    let manifest = render_manifest(&bodies);
    let root = temp_root(&format!("issue-{id}"))?;
    write_bodies(&root, &bodies).map_err(|e| IssueError::Internal(e.to_string()))?;
    std::fs::write(root.join("manifest.mav"), manifest.as_bytes())
        .map_err(|e| IssueError::Internal(e.to_string()))?;

    Ok(Certificate {
        fixture_id: fix.id.to_string(),
        job_text: fix.job,
        bodies,
        manifest,
        stored_verdict: derived.verdict,
        companions: Companions {
            theorems_inside: derived.theorems_inside,
            theorems_named: derived.theorems_named,
            kernels_accepted: derived.kernels_accepted,
            kernels_required: derived.kernels_required,
            rebuild_matched: derived.rebuild_matched,
            rebuild_compared: derived.rebuild_compared,
            solution_sorry_findings: solution_sorry,
            challenge_sorry_findings: challenge_sorry,
            coverage_complete,
            native_printed: derived.native_printed,
            env_axiom_count: derived.env_axiom_count,
        },
        ledger_root: digest_hex(&ledger.root()),
        ledger_text,
        stage_verdicts: derived
            .stages
            .iter()
            .map(|s| (s.action_kind, s.verdict))
            .collect(),
    })
}

pub(crate) struct Derived {
    pub stages: Vec<Stage>,
    pub verdict: Verdict,
    pub theorems_inside: usize,
    pub theorems_named: usize,
    pub kernels_accepted: usize,
    pub kernels_required: usize,
    pub rebuild_matched: usize,
    pub rebuild_compared: usize,
    pub native_printed: Vec<String>,
    pub env_axiom_count: usize,
}

pub(crate) fn derive_stages(
    job: &crate::job::Job,
    bodies: &BTreeMap<String, Vec<u8>>,
    _running_hint: &str,
) -> Result<Derived, IssueError> {
    let pin_body = bodies
        .get("pin.txt")
        .ok_or_else(|| IssueError::Internal("missing pin.txt".into()))?;
    let pin_text = String::from_utf8_lossy(pin_body);
    let pin_verdict = match crate::export::parse_pin(&pin_text) {
        Some((job_pin, running, _)) => {
            if job_pin != job.pin || running != job.pin {
                Verdict::refuse(Refusal::Inconsistent)
            } else {
                Verdict::Accept
            }
        }
        None => Verdict::Inconclusive,
    };

    let solution = bodies
        .get("solution.lean")
        .ok_or_else(|| IssueError::Internal("missing solution.lean".into()))?;
    let mut tree = Vec::new();
    tree.extend_from_slice(b"solution.lean ");
    tree.extend_from_slice(sha256_hex(solution).as_bytes());
    tree.extend_from_slice(b"\n");
    if let Some(ch) = bodies.get("challenge.lean") {
        tree.extend_from_slice(b"challenge.lean ");
        tree.extend_from_slice(sha256_hex(ch).as_bytes());
        tree.extend_from_slice(b"\n");
    }
    let source_verdict = Verdict::Accept;

    let solution_src = String::from_utf8_lossy(solution);
    let solution_scan = scan_named("solution.lean", &solution_src);
    let challenge_scan = bodies.get("challenge.lean").map(|b| {
        let src = String::from_utf8_lossy(b);
        scan_named("challenge.lean", &src)
    });
    let merged = merge_scans(solution_scan, challenge_scan);
    let hazard_verdict = scan_verdict(&merged);
    let scan_body = scan_json(&merged);

    let audit_bytes = bodies
        .get("audit.txt")
        .ok_or_else(|| IssueError::Internal("missing audit.txt".into()))?;
    let audit_text = String::from_utf8_lossy(audit_bytes);
    let (audit_verdict, score) = match parse_audit(&audit_text) {
        Ok(audit) => {
            let score = score_audit(&audit, &job.policy, &job.theorems);
            (score.verdict, Some((audit, score)))
        }
        Err(_) => (Verdict::Inconclusive, None),
    };

    let export_body = bodies
        .get("export.ndjson")
        .ok_or_else(|| IssueError::Internal("missing export.ndjson".into()))?;
    let expected_export = mock_export("solution.lean", solution);
    // Rebuild identity is the regenerated export of the solution source.
    // The stored export must match that regeneration.
    let export_verdict = if export_body == &expected_export {
        if job.export_sha256 != "-" && job.export_sha256 != sha256_hex(export_body) {
            Verdict::refuse(Refusal::Inconsistent)
        } else {
            Verdict::Accept
        }
    } else {
        Verdict::refuse(Refusal::Malformed)
    };

    let mut kernels_accepted = 0usize;
    let kernels_required = job.require_kernels.len();
    let mut kernel_verdict = Verdict::Accept;
    let mut kernel_body = b"PVR-KERNEL1\nname -\nexit -\n".to_vec();
    if kernels_required > 0 {
        match bodies.get("kernel.txt") {
            None => kernel_verdict = Verdict::CouldNotLook,
            Some(bytes) => {
                kernel_body = bytes.clone();
                let text = String::from_utf8_lossy(bytes);
                match parse_kernel(&text) {
                    None => kernel_verdict = Verdict::Inconclusive,
                    Some((name, exit)) => {
                        if !job.require_kernels.iter().any(|k| k == &name) {
                            kernel_verdict = Verdict::refuse(Refusal::Inconsistent);
                        } else if exit == 0 {
                            kernels_accepted = 1;
                            kernel_verdict = Verdict::Accept;
                        } else if exit == 2 {
                            kernel_verdict = Verdict::Inconclusive;
                        } else {
                            kernel_verdict = Verdict::refuse(Refusal::Evidence);
                        }
                    }
                }
            }
        }
    }

    let rebuild_body = mock_export("solution.lean", solution);
    let stored_rebuild = bodies.get("rebuild.ndjson");
    let rebuild_compared = 1usize;
    let rebuild_matched = if stored_rebuild == Some(&rebuild_body) && export_body == &rebuild_body {
        1
    } else {
        0
    };
    let rebuild_verdict = if rebuild_matched == 1 {
        Verdict::Accept
    } else {
        Verdict::refuse(Refusal::Inconsistent)
    };

    let mut stages = vec![
        Stage {
            action_kind: "pin-toolchain",
            body: pin_body.clone(),
            verdict: pin_verdict,
        },
        Stage {
            action_kind: "source-tree",
            body: tree,
            verdict: source_verdict,
        },
        Stage {
            action_kind: "hazard-scan",
            body: scan_body.into_bytes(),
            verdict: hazard_verdict,
        },
        Stage {
            action_kind: "axiom-audit",
            body: audit_bytes.clone(),
            verdict: audit_verdict,
        },
        Stage {
            action_kind: "export",
            body: export_body.clone(),
            verdict: export_verdict,
        },
    ];
    if kernels_required > 0 {
        stages.push(Stage {
            action_kind: "kernel-independent",
            body: kernel_body,
            verdict: kernel_verdict,
        });
    }
    stages.push(Stage {
        action_kind: "rebuild",
        body: rebuild_body,
        verdict: rebuild_verdict,
    });

    let folded = fold(&stages.iter().map(|s| s.verdict).collect::<Vec<_>>());
    let fold_body = format!("PVR-VERDICT1\nverdict {}\n", verdict_label(folded));
    stages.push(Stage {
        action_kind: "verdict",
        body: fold_body.into_bytes(),
        verdict: folded,
    });

    let (theorems_inside, theorems_named, native_printed, env_axiom_count) = match score {
        Some((audit, sc)) => (
            sc.inside,
            sc.named,
            sc.native_printed,
            audit.env_axioms.len(),
        ),
        None => (0, job.theorems.len(), Vec::new(), 0),
    };

    Ok(Derived {
        stages,
        verdict: folded,
        theorems_inside,
        theorems_named,
        kernels_accepted,
        kernels_required,
        rebuild_matched,
        rebuild_compared,
        native_printed,
        env_axiom_count,
    })
}

pub(crate) fn verdict_label(v: Verdict) -> &'static str {
    match v {
        Verdict::Accept => "Accept",
        Verdict::Refuse { .. } => "Refuse",
        Verdict::Inconclusive => "Inconclusive",
        Verdict::CouldNotLook => "CouldNotLook",
    }
}

pub(crate) fn temp_root(tag: &str) -> Result<PathBuf, IssueError> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let mut dir = std::env::temp_dir();
    dir.push(format!(
        "proof-receipt-{}-{}-{}",
        tag,
        std::process::id(),
        n
    ));
    std::fs::create_dir_all(&dir).map_err(|e| IssueError::Internal(e.to_string()))?;
    Ok(dir)
}

/// Re-export ledger type for callers that inspect the chain.
pub fn ledger_of(cert: &Certificate) -> Result<Ledger, String> {
    let job = parse_job(&cert.job_text).map_err(|e| e.to_string())?;
    let derived = derive_stages(&job, &cert.bodies, "").map_err(|e| e.to_string())?;
    build_ledger(&derived.stages)
}
