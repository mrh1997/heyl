//! This computer's name, for the label a new session publishes.
//!
//! Std only, and no `unsafe`: `gethostname(2)` would need either, so each OS is
//! read where it already exposes the name. A miss is not an error — the name
//! only decorates a label — and reads as [`UNKNOWN`].

/// What a machine whose name cannot be read is called.
pub const UNKNOWN: &str = "unknown";

/// The machine's short name: `laptop`, not `laptop.example.com`.
#[must_use]
pub fn machine_name() -> String {
    read()
        .as_deref()
        .map(str::trim)
        .and_then(|name| name.split('.').next())
        .filter(|name| !name.is_empty())
        .map_or_else(|| UNKNOWN.to_owned(), str::to_owned)
}

/// Windows sets `COMPUTERNAME` for every process.
#[cfg(windows)]
fn read() -> Option<String> {
    std::env::var("COMPUTERNAME").ok()
}

/// Linux publishes it under `/proc`; elsewhere (macOS, the BSDs) `uname -n`,
/// which POSIX guarantees.
#[cfg(not(windows))]
fn read() -> Option<String> {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .or_else(|| {
            let output = std::process::Command::new("uname")
                .arg("-n")
                .stderr(std::process::Stdio::null())
                .output()
                .ok()?;
            output
                .status
                .success()
                .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_has_a_short_name() {
        let name = machine_name();
        assert!(!name.is_empty());
        assert!(!name.contains('.'), "{name}");
        assert_eq!(name, name.trim());
    }
}
