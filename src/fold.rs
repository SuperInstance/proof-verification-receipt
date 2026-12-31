//! Fold rule: Refuse dominates Inconclusive dominates CouldNotLook dominates Accept.

use honest_core::Verdict;

/// Fold stage verdicts. Refuse wins, then Inconclusive, then CouldNotLook.
pub fn fold(stages: &[Verdict]) -> Verdict {
    let mut saw_inconclusive = false;
    let mut saw_could_not_look = false;
    for v in stages {
        match v {
            Verdict::Refuse { .. } => return *v,
            Verdict::Inconclusive => saw_inconclusive = true,
            Verdict::CouldNotLook => saw_could_not_look = true,
            Verdict::Accept => {}
        }
    }
    if saw_inconclusive {
        Verdict::Inconclusive
    } else if saw_could_not_look {
        Verdict::CouldNotLook
    } else {
        Verdict::Accept
    }
}

/// Rank used in tests: higher dominates.
pub fn rank(v: Verdict) -> u8 {
    match v {
        Verdict::Accept => 0,
        Verdict::CouldNotLook => 1,
        Verdict::Inconclusive => 2,
        Verdict::Refuse { .. } => 3,
    }
}
