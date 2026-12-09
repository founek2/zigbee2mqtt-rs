//! Process and OS figures for `bridge/health` / `bridge/info`, read from `/proc` (Linux; other
//! systems report nothing).

/// `key: value kB` lines of `/proc/meminfo` / `/proc/self/status`, in kB.
fn kb_field(text: &str, key: &str) -> Option<f64> {
    text.lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))
        .and_then(|v| v.split_whitespace().next()?.parse().ok())
}

/// `(total, available)` memory in kB.
pub fn system_memory_kb() -> Option<(f64, f64)> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    Some((
        kb_field(&text, "MemTotal")?,
        kb_field(&text, "MemAvailable")?,
    ))
}

/// Total memory in MB (`bridge/info` `os.memory_mb`).
pub fn total_memory_mb() -> u64 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "rounded MB"
    )]
    system_memory_kb().map_or(0, |(total, _)| (total / 1024.0).round() as u64)
}

/// CPU model and count like zigbee2mqtt's `bridge/info` `os.cpus` (`<model> (x<n>)`).
pub fn cpus() -> String {
    let Ok(text) = std::fs::read_to_string("/proc/cpuinfo") else {
        return String::new();
    };
    let value = |key: &str| {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            (k.trim() == key).then(|| v.trim().to_string())
        })
    };
    let count = text.lines().filter(|l| l.starts_with("processor")).count();
    let model = value("model name")
        .or_else(|| value("Model"))
        .or_else(|| value("Hardware"))
        .unwrap_or_default();
    format!("{model} (x{count})")
}

/// The 1, 5 and 15 minute load averages (zeros when unknown).
pub fn load_average() -> Vec<f64> {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .map(|t| {
            t.split_whitespace()
                .take(3)
                .filter_map(|v| v.parse().ok())
                .collect()
        })
        .unwrap_or_else(|| vec![0.0, 0.0, 0.0])
}

/// Resident memory of this process in kB.
pub fn process_rss_kb() -> Option<f64> {
    kb_field(&std::fs::read_to_string("/proc/self/status").ok()?, "VmRSS")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proc_fields() {
        let text = "MemTotal:        8000000 kB\nMemAvailable:    2000000 kB\n";
        assert_eq!(kb_field(text, "MemTotal"), Some(8_000_000.0));
        assert_eq!(kb_field(text, "MemAvailable"), Some(2_000_000.0));
        assert_eq!(kb_field(text, "Missing"), None);
    }
}
