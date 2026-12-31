//! Receipt chain over attested stage bodies.

use crate::hex::digest_hex;
use honest_core::Verdict;
use receipt_ledger::{payload_sha256, Hlc, Ledger, Receipt};

/// Actor label on every stage receipt.
pub const ACTOR: &str = "proof-receipt";

/// Deterministic logical clock origin.
pub const CLOCK_MS: u64 = 1_767_225_600_000;

/// One stage receipt plus the body it hashed.
#[derive(Clone, Debug)]
pub struct Stage {
    /// `action_kind`.
    pub action_kind: &'static str,
    /// Attested body bytes.
    pub body: Vec<u8>,
    /// Stage verdict.
    pub verdict: Verdict,
}

/// Build a ledger from stages.
pub fn build_ledger(stages: &[Stage]) -> Result<Ledger, String> {
    let mut ledger = Ledger::new();
    for (i, stage) in stages.iter().enumerate() {
        let ts = Hlc::new(CLOCK_MS, i as u16)
            .ok_or_else(|| "hlc overflow".to_string())?
            .0;
        let receipt = Receipt::new(
            ACTOR,
            stage.action_kind,
            payload_sha256(&stage.body),
            stage.verdict,
            ts,
            None,
        );
        ledger
            .push(receipt)
            .map_err(|e| format!("ledger push: {e}"))?;
    }
    Ok(ledger)
}

/// Human-readable ledger text a stranger can re-walk.
pub fn render_ledger(ledger: &Ledger) -> String {
    let mut out = ledger.to_text();
    out.push_str(&format!("root {}\n", digest_hex(&ledger.root())));
    out.push_str(&format!("records {}\n", ledger.len()));
    out
}

/// Re-hash a body against a stored payload digest.
pub fn body_matches(body: &[u8], digest: &honest_core::Digest) -> bool {
    payload_sha256(body) == *digest
}
