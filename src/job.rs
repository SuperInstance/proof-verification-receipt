//! PVR1 job file. The pin line is mandatory.

use crate::policy::Policy;

/// A parsed job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    /// Lean toolchain pin, e.g. `leanprover/lean4:v4.36.0`.
    pub pin: String,
    /// Mathlib rev, or `-` when omitted.
    pub mathlib: String,
    /// Declared axiom policy.
    pub policy: Policy,
    /// Named theorems, in job order.
    pub theorems: Vec<String>,
    /// Challenge module, or `-`.
    pub challenge: String,
    /// Solution module.
    pub solution: String,
    /// Required independent kernels.
    pub require_kernels: Vec<String>,
    /// Claimed export sha256, or `-`.
    pub export_sha256: String,
    /// Extra axioms for `declared-extra`.
    pub extras: Vec<String>,
}

/// Why a job file was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobError {
    /// First line was not `PVR1`.
    BadMagic,
    /// The pin line was omitted.
    MissingPin,
    /// A required field was omitted.
    MissingField(&'static str),
    /// A policy id was unknown.
    UnknownPolicy(String),
    /// A line was malformed.
    Malformed(String),
}

impl core::fmt::Display for JobError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BadMagic => f.write_str("job file must start with PVR1"),
            Self::MissingPin => f.write_str("job file omits the toolchain pin"),
            Self::MissingField(name) => write!(f, "job file omits {name}"),
            Self::UnknownPolicy(id) => write!(f, "unknown axiom policy {id}"),
            Self::Malformed(line) => write!(f, "malformed job line: {line}"),
        }
    }
}

impl std::error::Error for JobError {}

/// Parse a PVR1 job file.
pub fn parse_job(text: &str) -> Result<Job, JobError> {
    let mut lines = text.lines().filter(|l| {
        let t = l.trim();
        !t.is_empty() && !t.starts_with('#')
    });
    match lines.next() {
        Some("PVR1") => {}
        _ => return Err(JobError::BadMagic),
    }

    let mut pin = None;
    let mut mathlib = String::from("-");
    let mut policy_id = None;
    let mut theorems = Vec::new();
    let mut challenge = String::from("-");
    let mut solution = None;
    let mut require_kernels = Vec::new();
    let mut export_sha256 = String::from("-");
    let mut extras = Vec::new();

    for line in lines {
        let mut parts = line.split_whitespace();
        let key = match parts.next() {
            Some(k) => k,
            None => continue,
        };
        let rest: Vec<&str> = parts.collect();
        match key {
            "pin" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                pin = Some(rest[0].to_string());
            }
            "mathlib" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                mathlib = rest[0].to_string();
            }
            "policy" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                policy_id = Some(rest[0].to_string());
            }
            "theorem" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                theorems.push(rest[0].to_string());
            }
            "challenge" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                challenge = rest[0].to_string();
            }
            "solution" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                solution = Some(rest[0].to_string());
            }
            "require-kernel" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                if rest[0] != "-" {
                    require_kernels.push(rest[0].to_string());
                }
            }
            "export-sha256" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                export_sha256 = rest[0].to_string();
            }
            "extra-axiom" => {
                if rest.len() != 1 {
                    return Err(JobError::Malformed(line.to_string()));
                }
                extras.push(rest[0].to_string());
            }
            _ => return Err(JobError::Malformed(line.to_string())),
        }
    }

    let pin = pin.ok_or(JobError::MissingPin)?;
    if pin.is_empty() || pin == "-" {
        return Err(JobError::MissingPin);
    }
    let policy_id = policy_id.ok_or(JobError::MissingField("policy"))?;
    let policy = Policy::parse(&policy_id, &extras).ok_or(JobError::UnknownPolicy(policy_id))?;
    if theorems.is_empty() {
        return Err(JobError::MissingField("theorem"));
    }
    let solution = solution.ok_or(JobError::MissingField("solution"))?;

    Ok(Job {
        pin,
        mathlib,
        policy,
        theorems,
        challenge,
        solution,
        require_kernels,
        export_sha256,
        extras,
    })
}

/// Render a job back to PVR1.
pub fn render_job(job: &Job) -> String {
    let mut out = String::from("PVR1\n");
    out.push_str(&format!("pin {}\n", job.pin));
    out.push_str(&format!("mathlib {}\n", job.mathlib));
    out.push_str(&format!("policy {}\n", job.policy.id()));
    for extra in &job.extras {
        out.push_str(&format!("extra-axiom {extra}\n"));
    }
    for thm in &job.theorems {
        out.push_str(&format!("theorem {thm}\n"));
    }
    out.push_str(&format!("challenge {}\n", job.challenge));
    out.push_str(&format!("solution {}\n", job.solution));
    if job.require_kernels.is_empty() {
        out.push_str("require-kernel -\n");
    } else {
        for k in &job.require_kernels {
            out.push_str(&format!("require-kernel {k}\n"));
        }
    }
    out.push_str(&format!("export-sha256 {}\n", job.export_sha256));
    out
}
