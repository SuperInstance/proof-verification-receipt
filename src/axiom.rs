//! Axiom-audit body: environment census beside per-theorem footprints.
//!
//! Presence of `sorryAx` in the environment is a fact about `Init`. The
//! cheat is a named theorem whose footprint names `sorryAx` or any axiom
//! outside the declared allowlist.

use crate::policy::Policy;
use honest_core::{Refusal, Verdict};

/// Parsed axiom-audit body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audit {
    /// Policy id printed on the body.
    pub policy_id: String,
    /// Environment census. Not the theorem footprint.
    pub env_axioms: Vec<String>,
    /// Per-theorem footprints, in body order.
    pub theorems: Vec<TheoremFootprint>,
}

/// One named theorem and the axioms it depends on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TheoremFootprint {
    /// Theorem name.
    pub name: String,
    /// Axiom names. Empty is allowed.
    pub footprint: Vec<String>,
}

/// Why an audit body could not be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditParse {
    /// The body is not `PVR-AXIOM1`.
    BadMagic,
    /// A line was malformed.
    Malformed(String),
}

/// Result of scoring an audit against a job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditScore {
    /// Stage verdict.
    pub verdict: Verdict,
    /// Theorems whose footprint sat inside the allowlist.
    pub inside: usize,
    /// Theorems named on the job.
    pub named: usize,
    /// Axioms that caused a Refuse, if any.
    pub offenders: Vec<String>,
    /// Native axioms printed beside the three, when the policy admits them.
    pub native_printed: Vec<String>,
    /// Human-readable detail.
    pub detail: String,
}

/// Parse a `PVR-AXIOM1` body.
pub fn parse_audit(text: &str) -> Result<Audit, AuditParse> {
    let mut lines = text.lines();
    match lines.next() {
        Some("PVR-AXIOM1") => {}
        _ => return Err(AuditParse::BadMagic),
    }
    let mut policy_id = None;
    let mut env_axioms = Vec::new();
    let mut theorems = Vec::new();
    let mut pending: Option<String> = None;

    for raw in lines {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("policy ") {
            policy_id = Some(rest.trim().to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("env-axiom ") {
            env_axioms.push(rest.trim().to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("theorem ") {
            if pending.is_some() {
                return Err(AuditParse::Malformed(line.to_string()));
            }
            pending = Some(rest.trim().to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("footprint") {
            let name = pending
                .take()
                .ok_or_else(|| AuditParse::Malformed(line.to_string()))?;
            let rest = rest.trim();
            let footprint = if rest.is_empty() || rest == "-" {
                Vec::new()
            } else {
                rest.split_whitespace().map(str::to_string).collect()
            };
            theorems.push(TheoremFootprint { name, footprint });
            continue;
        }
        return Err(AuditParse::Malformed(line.to_string()));
    }
    if pending.is_some() {
        return Err(AuditParse::Malformed("theorem without footprint".into()));
    }
    let policy_id = policy_id.ok_or_else(|| AuditParse::Malformed("missing policy".into()))?;
    Ok(Audit {
        policy_id,
        env_axioms,
        theorems,
    })
}

/// Score named theorems against the declared policy.
///
/// The environment census is recorded and is not consulted for the verdict.
pub fn score_audit(audit: &Audit, policy: &Policy, named: &[String]) -> AuditScore {
    if audit.policy_id != policy.id() {
        return AuditScore {
            verdict: Verdict::refuse(Refusal::Inconsistent),
            inside: 0,
            named: named.len(),
            offenders: Vec::new(),
            native_printed: Vec::new(),
            detail: format!(
                "audit policy {} disagrees with job policy {}",
                audit.policy_id,
                policy.id()
            ),
        };
    }

    let mut inside = 0usize;
    let mut offenders = Vec::new();
    let mut native_printed = Vec::new();
    let mut missing = Vec::new();

    for name in named {
        let found = audit.theorems.iter().find(|t| t.name == *name);
        let Some(thm) = found else {
            missing.push(name.clone());
            continue;
        };
        let mut ok = true;
        for ax in &thm.footprint {
            if !policy.admits(ax) {
                ok = false;
                if !offenders.iter().any(|o| o == ax) {
                    offenders.push(ax.clone());
                }
            }
        }
        if ok {
            inside += 1;
        }
        for n in policy.native_printed(&thm.footprint) {
            if !native_printed.iter().any(|p| p == n) {
                native_printed.push(n.to_string());
            }
        }
    }

    if !missing.is_empty() {
        return AuditScore {
            verdict: Verdict::Inconclusive,
            inside,
            named: named.len(),
            offenders,
            native_printed,
            detail: format!("audit missing named theorems: {}", missing.join(", ")),
        };
    }

    if !offenders.is_empty() {
        return AuditScore {
            verdict: Verdict::refuse(Refusal::Evidence),
            inside,
            named: named.len(),
            offenders: offenders.clone(),
            native_printed,
            detail: format!(
                "named theorem depends on axiom outside the allowlist: {}",
                offenders.join(", ")
            ),
        };
    }

    AuditScore {
        verdict: Verdict::Accept,
        inside,
        named: named.len(),
        offenders,
        native_printed,
        detail: format!(
            "footprint inside allowlist: {inside}/{} theorems named; env-axioms {}",
            named.len(),
            audit.env_axioms.len()
        ),
    }
}

/// Render a canonical audit body.
pub fn render_audit(audit: &Audit) -> String {
    let mut out = String::from("PVR-AXIOM1\n");
    out.push_str(&format!("policy {}\n", audit.policy_id));
    let mut env = audit.env_axioms.clone();
    env.sort();
    env.dedup();
    for ax in env {
        out.push_str(&format!("env-axiom {ax}\n"));
    }
    for thm in &audit.theorems {
        out.push_str(&format!("theorem {}\n", thm.name));
        if thm.footprint.is_empty() {
            out.push_str("footprint -\n");
        } else {
            out.push_str(&format!("footprint {}\n", thm.footprint.join(" ")));
        }
    }
    out
}

/// Default environment census used by the mock corpus. Includes `sorryAx`.
pub fn mock_env_census() -> Vec<String> {
    vec![
        "Classical.choice".into(),
        "Lean.ofReduceBool".into(),
        "Lean.ofReduceNat".into(),
        "Lean.trustCompiler".into(),
        "Quot.sound".into(),
        "propext".into(),
        "sorryAx".into(),
    ]
}
