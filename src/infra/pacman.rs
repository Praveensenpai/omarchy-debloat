use crate::domain::catalog::{all_package_targets, TargetKind};
use crate::domain::plan::{parse_pacman_qi_sizes, InstalledPackage};
use crate::error::AppError;
use std::collections::{HashMap, HashSet};
use std::process::Command;

pub fn query_installed_set() -> Result<HashSet<String>, AppError> {
    let out = Command::new("pacman").arg("-Qq").output()?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(AppError::CommandFailed(format!(
            "pacman -Qq failed: {stderr}"
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect())
}

pub fn scan_targets(installed_set: &HashSet<String>) -> Vec<InstalledPackage> {
    let targets = all_package_targets();
    let matched: Vec<_> = targets
        .into_iter()
        .filter(|target| installed_set.contains(target.name))
        .collect();

    if matched.is_empty() {
        return Vec::new();
    }

    let names: Vec<&str> = matched.iter().map(|t| t.name).collect();
    let sizes = query_package_sizes(&names);

    matched
        .into_iter()
        .map(|target| InstalledPackage {
            name: target.name.to_string(),
            description: target.description.to_string(),
            tier: target.tier,
            kind: TargetKind::Package,
            has_pacman_pkg: true,
            size_bytes: sizes.get(target.name).copied().unwrap_or(0),
        })
        .collect()
}

pub fn query_package_sizes(names: &[&str]) -> HashMap<String, u64> {
    if names.is_empty() {
        return HashMap::new();
    }
    let Ok(out) = Command::new("pacman")
        .env("LC_ALL", "C")
        .arg("-Qi")
        .args(names)
        .output()
    else {
        return HashMap::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    parse_pacman_qi_sizes(&text)
}

pub fn ensure_sudo() -> Result<(), AppError> {
    let ok = Command::new("sudo")
        .arg("-v")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if ok {
        Ok(())
    } else {
        Err(AppError::SudoFailed)
    }
}

pub fn remove_package(pkg: &str) -> bool {
    let rns_ok = Command::new("sudo")
        .args(["pacman", "-Rns", "--noconfirm", pkg])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false);

    if rns_ok {
        return true;
    }

    Command::new("sudo")
        .args(["pacman", "-R", "--noconfirm", pkg])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}
