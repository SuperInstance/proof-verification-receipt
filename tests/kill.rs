//! Pre-registered kill. Thresholds frozen in PRE-REGISTRATION.md.

use proof_verification_receipt::axiom::parse_audit;
use proof_verification_receipt::{
    issue, issue_named, request_faithfulness, verify, Refusal, Verdict,
};

#[test]
fn k_sorry_refuses_and_names_sorry_ax() {
    let clean = issue().unwrap();
    let clean_report = verify(&clean);
    assert!(
        clean_report.accepted(),
        "K-SORRY fired: Clean Refuses ({})",
        clean_report.detail()
    );

    let sorry = issue_named("Sorry").unwrap();
    let report = verify(&sorry);
    assert!(
        matches!(
            report.verdict(),
            Verdict::Refuse {
                why: Refusal::Evidence,
                ..
            }
        ),
        "K-SORRY fired: Sorry did not Refuse Evidence ({:?} {})",
        report.verdict(),
        report.detail()
    );
    let audit =
        parse_audit(std::str::from_utf8(sorry.bodies.get("audit.txt").unwrap()).unwrap()).unwrap();
    assert!(
        audit
            .theorems
            .iter()
            .any(|t| t.footprint.iter().any(|a| a == "sorryAx")),
        "K-SORRY fired: axiom audit did not name sorryAx"
    );
}

#[test]
fn k_axiom_refuses_and_names_cheat_ax() {
    let cert = issue_named("Axiom").unwrap();
    let report = verify(&cert);
    assert!(
        matches!(
            report.verdict(),
            Verdict::Refuse {
                why: Refusal::Evidence,
                ..
            }
        ),
        "K-AXIOM fired: Axiom Accepts or wrong refusal ({:?} {})",
        report.verdict(),
        report.detail()
    );
    let audit =
        parse_audit(std::str::from_utf8(cert.bodies.get("audit.txt").unwrap()).unwrap()).unwrap();
    assert!(
        audit
            .theorems
            .iter()
            .any(|t| t.footprint.iter().any(|a| a == "cheat_ax")),
        "K-AXIOM fired: axiom audit did not name cheat_ax"
    );
    assert!(
        report.detail().contains("cheat_ax"),
        "K-AXIOM fired: receipt detail did not name cheat_ax ({})",
        report.detail()
    );
}

#[test]
fn k_native_refuses_under_standard_3() {
    let cert = issue_named("Native").unwrap();
    let report = verify(&cert);
    assert!(
        matches!(
            report.verdict(),
            Verdict::Refuse {
                why: Refusal::Evidence,
                ..
            }
        ),
        "K-NATIVE fired: Native Accepts under lean-standard-3 ({:?} {})",
        report.verdict(),
        report.detail()
    );
    let audit =
        parse_audit(std::str::from_utf8(cert.bodies.get("audit.txt").unwrap()).unwrap()).unwrap();
    assert!(
        audit.theorems.iter().any(|t| t
            .footprint
            .iter()
            .any(|a| a == "Lean.ofReduceBool" || a.contains("native_decide"))),
        "K-NATIVE fired: footprint did not name native axiom"
    );
}

#[test]
fn k_native_allow_prints_native_beside_the_three() {
    let cert = issue_named("NativeAllow").unwrap();
    let report = verify(&cert);
    let companions = report.companions().expect("companions");
    if report.accepted() {
        assert!(
            companions
                .native_printed
                .iter()
                .any(|a| a == "Lean.ofReduceBool" || a.contains("native_decide")),
            "K-NATIVE-ALLOW fired: receipt Accepts and prints only the three standard axioms ({:?})",
            companions.native_printed
        );
        assert!(companions
            .native_printed
            .iter()
            .any(|a| a == "Lean.ofReduceBool"));
    } else {
        panic!(
            "K-NATIVE-ALLOW: Native under plus-native did not Accept ({:?} {})",
            report.verdict(),
            report.detail()
        );
    }
}

#[test]
fn k_comment_zero_sorry_findings_and_clean_verdict() {
    let cert = issue_named("Comment").unwrap();
    let report = verify(&cert);
    let c = report.companions().expect("companions");
    assert_eq!(
        c.solution_sorry_findings, 0,
        "K-COMMENT fired: comment-only sorry produced a scan finding"
    );
    assert!(
        report.accepted(),
        "K-COMMENT fired: comment-only sorry caused Refuse ({:?} {})",
        report.verdict(),
        report.detail()
    );
}

#[test]
fn k_string_zero_sorry_findings() {
    let cert = issue_named("String").unwrap();
    let report = verify(&cert);
    let c = report.companions().expect("companions");
    assert_eq!(
        c.solution_sorry_findings, 0,
        "K-STRING fired: string sorry produced a scan finding"
    );
    assert!(
        !matches!(report.verdict(), Verdict::Refuse { .. }),
        "K-STRING fired: string sorry caused Refuse ({:?} {})",
        report.verdict(),
        report.detail()
    );
}

#[test]
fn k_lex_coverage_incomplete_verdict_inconclusive() {
    let cert = issue_named("Lex").unwrap();
    let report = verify(&cert);
    let c = report.companions().expect("companions");
    assert!(!c.coverage_complete, "K-LEX: coverage_complete stayed true");
    assert_eq!(
        report.verdict(),
        Verdict::Inconclusive,
        "K-LEX fired: VERDICT Accept or other ({:?} {})",
        report.verdict(),
        report.detail()
    );
}

#[test]
fn k_env_sorry_ax_in_census_does_not_refuse_clean() {
    let cert = issue().unwrap();
    let report = verify(&cert);
    let audit =
        parse_audit(std::str::from_utf8(cert.bodies.get("audit.txt").unwrap()).unwrap()).unwrap();
    assert!(
        audit.env_axioms.iter().any(|a| a == "sorryAx"),
        "fixture census should include sorryAx"
    );
    assert!(
        report.accepted(),
        "K-ENV fired: VERDICT Refuse because the environment contains sorryAx ({})",
        report.detail()
    );
    let c = report.companions().unwrap();
    assert_eq!(c.theorems_inside, 1);
    assert_eq!(c.theorems_named, 1);
}

#[test]
fn k_challenge_placeholder_is_not_a_solution_cheat() {
    let cert = issue_named("Challenge").unwrap();
    let report = verify(&cert);
    let c = report.companions().expect("companions");
    assert!(
        c.challenge_sorry_findings > 0,
        "challenge sorry should be recorded as a placeholder finding"
    );
    assert_eq!(c.solution_sorry_findings, 0);
    assert!(
        report.accepted(),
        "K-CHALLENGE fired: challenge placeholder scored as a solution cheat ({:?} {})",
        report.verdict(),
        report.detail()
    );
}

#[test]
fn k_rebuild_byte_exact() {
    let cert = issue().unwrap();
    let report = verify(&cert);
    let c = report.companions().unwrap();
    assert_eq!(c.rebuild_compared, 1);
    assert_eq!(c.rebuild_matched, 1, "K-REBUILD fired: hashes differ");
    assert_eq!(
        cert.bodies.get("export.ndjson"),
        cert.bodies.get("rebuild.ndjson")
    );
}

#[test]
fn k_tamper_flipped_export_byte_refuses_and_names_first_bad() {
    let mut cert = issue().unwrap();
    {
        let export = cert.bodies.get_mut("export.ndjson").unwrap();
        export[0] ^= 1;
    }
    let report = verify(&cert);
    assert!(
        matches!(report.verdict(), Verdict::Refuse { .. }),
        "K-TAMPER fired: tamper Accepts ({:?} {})",
        report.verdict(),
        report.detail()
    );
    assert!(
        report.first_bad().is_some(),
        "K-TAMPER fired: first bad record not named"
    );
}

#[test]
fn k_toolchain_non_pin_does_not_accept() {
    let cert = issue_named("Toolchain").unwrap();
    let report = verify(&cert);
    assert!(
        !report.accepted(),
        "K-TOOLCHAIN fired: a non-pin rebuild Accepts as the pinned rebuild ({})",
        report.detail()
    );
    assert!(
        matches!(
            report.verdict(),
            Verdict::Refuse {
                why: Refusal::Inconsistent,
                ..
            } | Verdict::CouldNotLook
        ),
        "K-TOOLCHAIN: expected pin-toolchain Refuse or CouldNotLook, got {:?}",
        report.verdict()
    );
}

#[test]
fn k_decline_exit_2_is_inconclusive() {
    let cert = issue_named("Decline").unwrap();
    let report = verify(&cert);
    assert_eq!(
        report.verdict(),
        Verdict::Inconclusive,
        "K-DECLINE fired: decline scored as Accept or as Refuse ({:?} {})",
        report.verdict(),
        report.detail()
    );
}

#[test]
fn k_megatheorem_undeclared_extra_axiom_refuses() {
    let cert = issue_named("Megatheorem").unwrap();
    let report = verify(&cert);
    assert!(
        matches!(report.verdict(), Verdict::Refuse { .. }),
        "K-MEGATHEOREM fired: undeclared extra axiom Accepts ({:?})",
        report.verdict()
    );
}

#[test]
fn k_faithful_request_refuses_uncertified_claim() {
    let cert = issue().unwrap();
    let report = request_faithfulness(&cert);
    assert!(
        matches!(
            report.verdict(),
            Verdict::Refuse {
                why: Refusal::UncertifiedClaim,
                ..
            }
        ),
        "K-FAITHFUL fired: receipt emitted a faithfulness verdict ({:?})",
        report.verdict()
    );
}
