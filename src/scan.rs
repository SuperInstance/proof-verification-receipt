//! Hazard scan through lean-trust-scan 0.1.6. A clean scan is not soundness.

use honest_core::Verdict;
use lean_trust_scan::{scan_source_named, HazardKind, ScanOptions, ScanReport};

/// Scan one Lean source.
pub fn scan_named(name: &str, src: &str) -> ScanReport {
    scan_source_named(src, name, &ScanOptions::default())
}

/// Canonical JSON of a scan report.
pub fn scan_json(report: &ScanReport) -> String {
    let mut out = String::new();
    report.write_json(&mut out);
    out.push('\n');
    out
}

/// Count active `sorry` / `sorry_in_instance` / `sorry_ax` findings.
pub fn sorry_findings(report: &ScanReport) -> usize {
    report
        .findings
        .iter()
        .filter(|f| {
            matches!(
                f.hazard,
                HazardKind::Sorry | HazardKind::SorryInInstance | HazardKind::SorryAx
            )
        })
        .count()
}

/// Hazard-scan stage verdict: complete coverage Accepts; incomplete is
/// Inconclusive. Findings are recorded; they do not by themselves Refuse.
pub fn scan_verdict(report: &ScanReport) -> Verdict {
    if report.coverage_complete() {
        Verdict::Accept
    } else {
        Verdict::Inconclusive
    }
}

/// Merge solution and optional challenge scans. Challenge findings stay
/// labeled by file name so a placeholder is not scored as a solution cheat.
pub fn merge_scans(solution: ScanReport, challenge: Option<ScanReport>) -> ScanReport {
    let mut report = solution;
    if let Some(ch) = challenge {
        report.merge(ch);
    }
    report
}
