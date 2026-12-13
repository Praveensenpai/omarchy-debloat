use crate::domain::catalog::{AgentTargetSpec, TargetKind, Tier, AGENT_TARGETS};
use crate::domain::plan::InstalledPackage;
use crate::infra::desktop::UserPaths;
use crate::infra::pacman::{query_package_sizes, remove_package};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn scan_agent_targets(
    paths: &UserPaths,
    installed_pkgs: &HashSet<String>,
) -> Vec<InstalledPackage> {
    let pacman_names: Vec<&str> = AGENT_TARGETS
        .iter()
        .filter(|spec| installed_pkgs.contains(spec.pacman_pkg))
        .map(|spec| spec.pacman_pkg)
        .collect();
    let pkg_sizes = query_package_sizes(&pacman_names);

    let mut found = Vec::new();
    for spec in AGENT_TARGETS {
        let has_pkg = installed_pkgs.contains(spec.pacman_pkg);
        if !has_pkg && !has_local_agent_artifacts(paths, spec) {
            continue;
        }
        let pkg_bytes = pkg_sizes.get(spec.pacman_pkg).copied().unwrap_or(0);
        let dir_bytes = dir_size(&paths.home.join(spec.data_dir_rel));
        found.push(InstalledPackage {
            name: spec.id.to_string(),
            description: spec.description.to_string(),
            tier: Tier::Optional,
            kind: TargetKind::Agent,
            has_pacman_pkg: has_pkg,
            size_bytes: pkg_bytes + dir_bytes,
        });
    }
    found
}

pub fn remove_agent_target(
    paths: &UserPaths,
    id: &str,
    installed_pkgs: &mut HashSet<String>,
) -> bool {
    let Some(spec) = AGENT_TARGETS.iter().find(|s| s.id == id) else {
        return false;
    };

    let mut ok = true;
    if installed_pkgs.contains(spec.pacman_pkg) {
        if remove_package(spec.pacman_pkg) {
            installed_pkgs.remove(spec.pacman_pkg);
        } else {
            ok = false;
        }
    }

    if let Some(mise_pkg) = spec.mise_pkg {
        let _ = Command::new("mise").args(["uninstall", mise_pkg]).output();
    }

    for path in local_artifact_paths(paths, spec) {
        if !remove_path_if_exists(&path) {
            ok = false;
        }
    }
    ok
}

fn has_local_agent_artifacts(paths: &UserPaths, spec: &AgentTargetSpec) -> bool {
    local_artifact_paths(paths, spec)
        .into_iter()
        .any(|p| p.symlink_metadata().is_ok())
}

fn local_artifact_paths(paths: &UserPaths, spec: &AgentTargetSpec) -> Vec<PathBuf> {
    vec![
        paths.local_apps.join(spec.desktop_file),
        paths.local_bin.join(spec.local_bin),
        paths.agent_dispatchers.join(spec.dispatcher_bin),
        paths.home.join(spec.data_dir_rel),
    ]
}

fn remove_path_if_exists(path: &Path) -> bool {
    let Ok(meta) = path.symlink_metadata() else {
        return true;
    };
    if meta.file_type().is_dir() {
        fs::remove_dir_all(path).is_ok()
    } else {
        fs::remove_file(path).is_ok()
    }
}

fn dir_size(root: &Path) -> u64 {
    let Ok(meta) = root.symlink_metadata() else {
        return 0;
    };
    if !meta.file_type().is_dir() {
        return meta.len();
    }
    let Ok(entries) = fs::read_dir(root) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| dir_size(&entry.path()))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn agent_scan_and_removal_cleans_launcher_binary_and_dispatcher() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock ok")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("omarchy-agent-test-{nanos}"));
        let paths = UserPaths {
            home: root.clone(),
            local_apps: root.join(".local/share/applications"),
            sys_apps: root.join("sys_apps"),
            autostart: root.join(".config/autostart"),
            local_bin: root.join(".local/bin"),
            omarchy_state: root.join(".local/state/omarchy"),
            agent_dispatchers: root.join(".local/state/omarchy/agent-accounts/bin"),
        };
        fs::create_dir_all(&paths.local_apps).expect("mkdir");
        fs::create_dir_all(&paths.local_bin).expect("mkdir");
        fs::create_dir_all(&paths.agent_dispatchers).expect("mkdir");
        fs::create_dir_all(root.join(".local/share/claude")).expect("mkdir");

        fs::write(
            paths.local_apps.join("omarchy-agent-claude.desktop"),
            "desktop",
        )
        .expect("write");
        fs::write(paths.local_bin.join("claude"), "bin").expect("write");
        fs::write(paths.agent_dispatchers.join("claude"), "dispatch").expect("write");
        fs::write(root.join(".local/share/claude/payload"), "123456").expect("write");

        let mut pkgs = HashSet::new();
        let found = scan_agent_targets(&paths, &pkgs);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "claude-code");
        assert_eq!(found[0].size_bytes, 6);

        assert!(remove_agent_target(&paths, "claude-code", &mut pkgs));
        assert!(scan_agent_targets(&paths, &pkgs).is_empty());

        let _ = fs::remove_dir_all(root);
    }
}
