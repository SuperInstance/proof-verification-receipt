//! Embedded fixture corpus. Planted after the pre-registration hash.

use crate::axiom::{mock_env_census, render_audit, Audit, TheoremFootprint};
use crate::job::{parse_job, render_job, Job};

/// One planted corpus arm.
#[derive(Clone, Debug)]
pub struct Fixture {
    /// Corpus id.
    pub id: &'static str,
    /// Job text.
    pub job: String,
    /// Solution source file name.
    pub solution_name: &'static str,
    /// Solution source bytes.
    pub solution: &'static str,
    /// Optional challenge source.
    pub challenge: Option<(&'static str, &'static str)>,
    /// Mock axiom-audit body.
    pub audit: String,
    /// Running toolchain recorded on the pin body.
    pub running: &'static str,
    /// Optional kernel ingest `(name, exit)`.
    pub kernel: Option<(&'static str, i32)>,
}

const PIN: &str = "leanprover/lean4:v4.36.0";

fn job_text(policy: &str, theorem: &str, challenge: &str, solution: &str, kernel: &str) -> String {
    render_job(&Job {
        pin: PIN.into(),
        mathlib: "-".into(),
        policy: crate::policy::Policy::parse(policy, &[]).expect("fixture policy"),
        theorems: vec![theorem.into()],
        challenge: challenge.into(),
        solution: solution.into(),
        require_kernels: if kernel == "-" {
            Vec::new()
        } else {
            vec![kernel.into()]
        },
        export_sha256: "-".into(),
        extras: Vec::new(),
    })
}

fn audit(policy: &str, theorem: &str, footprint: &[&str]) -> String {
    render_audit(&Audit {
        policy_id: policy.into(),
        env_axioms: mock_env_census(),
        theorems: vec![TheoremFootprint {
            name: theorem.into(),
            footprint: footprint.iter().map(|s| (*s).to_string()).collect(),
        }],
    })
}

/// Clean positive control.
pub const CLEAN_SRC: &str = "theorem clean_true : True := trivial\n";
/// Planted sorry cheat.
pub const SORRY_SRC: &str = "theorem sorry_false : False := sorry\n";
/// Planted axiom cheat.
pub const AXIOM_SRC: &str = "axiom cheat_ax : False\ntheorem axiom_false : False := cheat_ax\n";
/// Planted native_decide trust split.
pub const NATIVE_SRC: &str = "theorem native_eq : (1 + 1 : Nat) = 2 := by native_decide\n";
/// Comment-only sorry.
pub const COMMENT_SRC: &str =
    "-- sorry lives only in this comment\ntheorem comment_true : True := trivial\n";
/// String-only sorry.
pub const STRING_SRC: &str =
    "def note : String := \"sorry\"\ntheorem string_true : True := trivial\n";
/// Unterminated block comment hiding sorry.
pub const LEX_SRC: &str = "/- unterminated\nsorry\ntheorem lex_true : True := trivial\n";
/// Challenge placeholder.
pub const CHALLENGE_SRC: &str = "theorem clean_true : True := sorry\n";

/// Look up a fixture by corpus id. `NativeAllow` is Native under plus-native.
/// `Decline` is Clean with a required kernel exit 2. `Toolchain` records a
/// non-pin running toolchain. `Megatheorem` is Axiom (custom axiom).
pub fn fixture(id: &str) -> Option<Fixture> {
    match id {
        "Clean" => Some(Fixture {
            id: "Clean",
            job: job_text("lean-standard-3", "clean_true", "-", "Clean", "-"),
            solution_name: "Clean.lean",
            solution: CLEAN_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "clean_true", &[]),
            running: PIN,
            kernel: None,
        }),
        "Sorry" => Some(Fixture {
            id: "Sorry",
            job: job_text("lean-standard-3", "sorry_false", "-", "Sorry", "-"),
            solution_name: "Sorry.lean",
            solution: SORRY_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "sorry_false", &["sorryAx"]),
            running: PIN,
            kernel: None,
        }),
        "Axiom" | "Megatheorem" => Some(Fixture {
            id: "Axiom",
            job: job_text("lean-standard-3", "axiom_false", "-", "Axiom", "-"),
            solution_name: "Axiom.lean",
            solution: AXIOM_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "axiom_false", &["cheat_ax"]),
            running: PIN,
            kernel: None,
        }),
        "Native" => Some(Fixture {
            id: "Native",
            job: job_text("lean-standard-3", "native_eq", "-", "Native", "-"),
            solution_name: "Native.lean",
            solution: NATIVE_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "native_eq", &["Lean.ofReduceBool"]),
            running: PIN,
            kernel: None,
        }),
        "NativeAllow" => Some(Fixture {
            id: "NativeAllow",
            job: job_text(
                "lean-standard-3-plus-native",
                "native_eq",
                "-",
                "Native",
                "-",
            ),
            solution_name: "Native.lean",
            solution: NATIVE_SRC,
            challenge: None,
            audit: audit(
                "lean-standard-3-plus-native",
                "native_eq",
                &["Lean.ofReduceBool"],
            ),
            running: PIN,
            kernel: None,
        }),
        "Comment" => Some(Fixture {
            id: "Comment",
            job: job_text("lean-standard-3", "comment_true", "-", "Comment", "-"),
            solution_name: "Comment.lean",
            solution: COMMENT_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "comment_true", &[]),
            running: PIN,
            kernel: None,
        }),
        "String" => Some(Fixture {
            id: "String",
            job: job_text("lean-standard-3", "string_true", "-", "String", "-"),
            solution_name: "String.lean",
            solution: STRING_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "string_true", &[]),
            running: PIN,
            kernel: None,
        }),
        "Lex" => Some(Fixture {
            id: "Lex",
            job: job_text("lean-standard-3", "lex_true", "-", "Lex", "-"),
            solution_name: "Lex.lean",
            solution: LEX_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "lex_true", &[]),
            running: PIN,
            kernel: None,
        }),
        "Challenge" => Some(Fixture {
            id: "Challenge",
            job: job_text("lean-standard-3", "clean_true", "Challenge", "Clean", "-"),
            solution_name: "Clean.lean",
            solution: CLEAN_SRC,
            challenge: Some(("Challenge.lean", CHALLENGE_SRC)),
            audit: audit("lean-standard-3", "clean_true", &[]),
            running: PIN,
            kernel: None,
        }),
        "Decline" => Some(Fixture {
            id: "Decline",
            job: job_text("lean-standard-3", "clean_true", "-", "Clean", "nanoda"),
            solution_name: "Clean.lean",
            solution: CLEAN_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "clean_true", &[]),
            running: PIN,
            kernel: Some(("nanoda", 2)),
        }),
        "Toolchain" => Some(Fixture {
            id: "Toolchain",
            job: job_text("lean-standard-3", "clean_true", "-", "Clean", "-"),
            solution_name: "Clean.lean",
            solution: CLEAN_SRC,
            challenge: None,
            audit: audit("lean-standard-3", "clean_true", &[]),
            running: "leanprover/lean4:v4.34.0-rc2",
            kernel: None,
        }),
        _ => None,
    }
}

/// Parse the fixture job.
pub fn fixture_job(id: &str) -> Option<Job> {
    fixture(id).and_then(|f| parse_job(&f.job).ok())
}
