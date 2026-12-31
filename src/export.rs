//! Mock proof export. Rebuild regenerates these bytes from the source.

use crate::hex::sha256_hex;

/// Canonical uncompressed mock export for one module.
pub fn mock_export(module: &str, source: &[u8]) -> Vec<u8> {
    let mut out = String::from("PVR-EXPORT1\n");
    out.push_str(&format!("module {module}\n"));
    out.push_str(&format!("source-sha256 {}\n", sha256_hex(source)));
    out.push_str(&format!("bytes {}\n", source.len()));
    out.into_bytes()
}

/// Pin body: job pin beside the running toolchain recorded for this issue.
pub fn render_pin(job_pin: &str, running: &str, mode: &str) -> String {
    format!("PVR-PIN1\njob-pin {job_pin}\nrunning {running}\nmode {mode}\n")
}

/// Parse a pin body.
pub fn parse_pin(text: &str) -> Option<(String, String, String)> {
    let mut job_pin = None;
    let mut running = None;
    let mut mode = None;
    let mut lines = text.lines();
    if lines.next() != Some("PVR-PIN1") {
        return None;
    }
    for line in lines {
        if let Some(rest) = line.strip_prefix("job-pin ") {
            job_pin = Some(rest.to_string());
        } else if let Some(rest) = line.strip_prefix("running ") {
            running = Some(rest.to_string());
        } else if let Some(rest) = line.strip_prefix("mode ") {
            mode = Some(rest.to_string());
        }
    }
    Some((job_pin?, running?, mode?))
}

/// Kernel ingest body.
pub fn render_kernel(name: &str, exit: i32) -> String {
    format!("PVR-KERNEL1\nname {name}\nexit {exit}\n")
}

/// Parse a kernel ingest body.
pub fn parse_kernel(text: &str) -> Option<(String, i32)> {
    let mut name = None;
    let mut exit = None;
    let mut lines = text.lines();
    if lines.next() != Some("PVR-KERNEL1") {
        return None;
    }
    for line in lines {
        if let Some(rest) = line.strip_prefix("name ") {
            name = Some(rest.to_string());
        } else if let Some(rest) = line.strip_prefix("exit ") {
            exit = rest.parse().ok();
        }
    }
    Some((name?, exit?))
}
