use crate::domain::catalog::{TargetKind, Tier};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledPackage {
    pub name: String,
    pub description: String,
    pub tier: Tier,
    pub kind: TargetKind,
    pub has_pacman_pkg: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CleanupReport {
    pub desktop_removed: Vec<String>,
    pub desktop_hidden: Vec<String>,
    pub autostart_removed: Vec<String>,
    pub stubs_removed: Vec<String>,
    pub state_marked: bool,
    pub shell_restarted: bool,
}

impl CleanupReport {
    pub fn total_entries_cleaned(&self) -> usize {
        self.desktop_removed.len()
            + self.desktop_hidden.len()
            + self.autostart_removed.len()
            + self.stubs_removed.len()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurgeSummary {
    pub packages_removed: Vec<InstalledPackage>,
    pub packages_failed: Vec<String>,
    pub cleanup: CleanupReport,
    pub elapsed_ms: u128,
}

impl PurgeSummary {
    pub fn reclaimed_bytes(&self) -> u64 {
        self.packages_removed.iter().map(|p| p.size_bytes).sum()
    }
}

pub fn inject_no_display(content: &str) -> Option<String> {
    if content
        .lines()
        .any(|line| matches!(line.trim(), "NoDisplay=true" | "Hidden=true"))
    {
        return None;
    }

    let mut result = String::with_capacity(content.len() + 16);
    let mut inserted = false;

    for line in content.lines() {
        result.push_str(line);
        result.push('\n');
        if !inserted && line.trim() == "[Desktop Entry]" {
            result.push_str("NoDisplay=true\n");
            inserted = true;
        }
    }

    if !inserted {
        result.push_str("NoDisplay=true\n");
    }

    Some(result)
}

pub fn extract_exec_binary(content: &str) -> Option<String> {
    let raw = content
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("Exec="))?
        .trim();

    if raw.is_empty() {
        return None;
    }

    if let Some(rest) = raw.strip_prefix('"') {
        return rest
            .split('"')
            .next()
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
    }

    if let Some(rest) = raw.strip_prefix('\'') {
        return rest
            .split('\'')
            .next()
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
    }

    raw.split_whitespace().next().map(ToOwned::to_owned)
}

pub fn parse_pacman_qi_sizes(output: &str) -> HashMap<String, u64> {
    let mut sizes = HashMap::new();
    let mut current_name: Option<String> = None;

    for line in output.lines() {
        let Some((raw_key, raw_value)) = line.split_once(':') else {
            continue;
        };
        let key = raw_key.trim();
        let value = raw_value.trim();

        if key == "Name" {
            current_name = Some(value.to_string());
            continue;
        }
        if key != "Installed Size" {
            continue;
        }
        if let (Some(name), Some(bytes)) = (&current_name, parse_human_size(value)) {
            sizes.insert(name.clone(), bytes);
        }
    }

    sizes
}

fn parse_human_size(value: &str) -> Option<u64> {
    let mut parts = value.split_whitespace();
    let num: f64 = parts.next()?.parse().ok()?;
    let unit = parts.next()?;

    let multiplier: f64 = match unit {
        "B" => 1.0,
        "KiB" => 1024.0,
        "MiB" => 1024.0 * 1024.0,
        "GiB" => 1024.0 * 1024.0 * 1024.0,
        "KB" => 1000.0,
        "MB" => 1000.0 * 1000.0,
        "GB" => 1000.0 * 1000.0 * 1000.0,
        _ => return None,
    };

    Some((num * multiplier) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inject_no_display_inserts_once_after_header() {
        let input = "[Desktop Entry]\nName=Papers\nExec=papers\n";
        let updated = inject_no_display(input).expect("should inject");
        assert!(updated.contains("[Desktop Entry]\nNoDisplay=true\nName=Papers"));
        assert!(inject_no_display(&updated).is_none());
    }

    #[test]
    fn extract_exec_binary_handles_quotes_and_args() {
        assert_eq!(
            extract_exec_binary("Exec=/opt/1Password/1password --silent\n"),
            Some("/opt/1Password/1password".to_string())
        );
        assert_eq!(
            extract_exec_binary("Exec=\"/opt/My App/bin\" %U\n"),
            Some("/opt/My App/bin".to_string())
        );
        assert_eq!(extract_exec_binary("Name=NoExec\n"), None);
    }

    #[test]
    fn parse_pacman_qi_sizes_parses_multiple_packages() {
        let sample = "\
Name            : pi-coding-agent
Version         : 1.8.0-2
Installed Size  : 125.04 MiB

Name            : tobi-try
Version         : 1.10.1-3
Installed Size  : 78.58 KiB
";
        let sizes = parse_pacman_qi_sizes(sample);
        assert_eq!(sizes.get("pi-coding-agent").copied(), Some(131_113_943));
        assert_eq!(sizes.get("tobi-try").copied(), Some(80_465));
    }
}
