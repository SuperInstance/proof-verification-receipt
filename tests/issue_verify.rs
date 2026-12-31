//! issue()/verify() re-derived. Stored verdict is not trusted.

use proof_verification_receipt::{issue, verify};

#[test]
fn issue_then_verify_clean() {
    let cert = issue().expect("issue");
    let report = verify(&cert);
    assert!(report.accepted(), "{}", report.detail());
    assert_eq!(
        report
            .ledger_outcome()
            .map(|s| s.starts_with("OK-UNANCHORED")),
        Some(true)
    );
}

#[test]
fn stored_verdict_mismatch_is_refused() {
    let mut cert = issue().unwrap();
    cert.stored_verdict = proof_verification_receipt::Verdict::Inconclusive;
    let report = verify(&cert);
    assert!(!report.accepted());
}

#[test]
fn two_number_companions_on_clean() {
    let cert = issue().unwrap();
    let report = verify(&cert);
    let c = report.companions().unwrap();
    assert_eq!((c.theorems_inside, c.theorems_named), (1, 1));
    assert_eq!((c.rebuild_matched, c.rebuild_compared), (1, 1));
}
