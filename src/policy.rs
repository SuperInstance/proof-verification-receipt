//! Declared axiom policies. The receipt names which one applies.

/// Kernel-only standard axioms.
pub const LEAN_STANDARD_3: &[&str] = &["propext", "Classical.choice", "Quot.sound"];

/// A named axiom policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Policy {
    /// `propext`, `Classical.choice`, `Quot.sound`.
    LeanStandard3,
    /// The three, plus `Lean.ofReduceBool` and `native_decide` auxiliaries.
    LeanStandard3PlusNative,
    /// The three, plus named extras recorded on the job.
    DeclaredExtra {
        /// Extra axiom names admitted beside the three.
        extras: Vec<String>,
    },
}

impl Policy {
    /// Parse a policy id.
    pub fn parse(id: &str, extras: &[String]) -> Option<Self> {
        match id {
            "lean-standard-3" => Some(Self::LeanStandard3),
            "lean-standard-3-plus-native" => Some(Self::LeanStandard3PlusNative),
            "declared-extra" => Some(Self::DeclaredExtra {
                extras: extras.to_vec(),
            }),
            _ => None,
        }
    }

    /// Stable policy id.
    pub fn id(&self) -> &'static str {
        match self {
            Self::LeanStandard3 => "lean-standard-3",
            Self::LeanStandard3PlusNative => "lean-standard-3-plus-native",
            Self::DeclaredExtra { .. } => "declared-extra",
        }
    }

    /// Whether `axiom` sits inside this policy's allowlist.
    pub fn admits(&self, axiom: &str) -> bool {
        if LEAN_STANDARD_3.contains(&axiom) {
            return true;
        }
        match self {
            Self::LeanStandard3 => false,
            Self::LeanStandard3PlusNative => is_native_axiom(axiom),
            Self::DeclaredExtra { extras } => extras.iter().any(|e| e == axiom),
        }
    }

    /// Native axioms this policy would print beside the three, if present
    /// in `footprint`.
    pub fn native_printed<'a>(&self, footprint: &'a [String]) -> Vec<&'a str> {
        match self {
            Self::LeanStandard3PlusNative => footprint
                .iter()
                .filter(|a| is_native_axiom(a))
                .map(String::as_str)
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// `Lean.ofReduceBool` or a Lean 4.35 `native_decide` auxiliary.
pub fn is_native_axiom(name: &str) -> bool {
    name == "Lean.ofReduceBool" || name.starts_with("._native.native_decide.ax_")
}
