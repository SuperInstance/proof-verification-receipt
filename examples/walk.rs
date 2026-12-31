//! Stranger re-walk: issue each fixture, verify, print two-number companions.

use proof_verification_receipt::{issue_named, request_faithfulness, verify};

fn main() {
    let ids = [
        "Clean",
        "Sorry",
        "Axiom",
        "Native",
        "NativeAllow",
        "Comment",
        "String",
        "Lex",
        "Challenge",
        "Decline",
        "Toolchain",
        "Megatheorem",
    ];
    for id in ids {
        let cert = issue_named(id).expect(id);
        let report = verify(&cert);
        println!("== {id} ==");
        println!("verdict: {:?}", report.verdict());
        println!("detail: {}", report.detail());
        if let Some(c) = report.companions() {
            println!(
                "theorems {}/{} kernels {}/{} rebuild {}/{} sorry-solution {} sorry-challenge {} coverage {} env-axioms {} native {:?}",
                c.theorems_inside,
                c.theorems_named,
                c.kernels_accepted,
                c.kernels_required,
                c.rebuild_matched,
                c.rebuild_compared,
                c.solution_sorry_findings,
                c.challenge_sorry_findings,
                c.coverage_complete,
                c.env_axiom_count,
                c.native_printed
            );
        }
        if let Some(bad) = report.first_bad() {
            println!("first-bad: {bad}");
        }
        if let Some(led) = report.ledger_outcome() {
            println!("ledger: {led}");
        }
    }

    let mut tamper = issue_named("Clean").unwrap();
    tamper.bodies.get_mut("export.ndjson").unwrap()[0] ^= 1;
    let report = verify(&tamper);
    println!("== TAMPER ==");
    println!("verdict: {:?}", report.verdict());
    println!("first-bad: {:?}", report.first_bad());

    let faith = request_faithfulness(&issue_named("Clean").unwrap());
    println!("== FAITHFUL ==");
    println!("verdict: {:?}", faith.verdict());
}
