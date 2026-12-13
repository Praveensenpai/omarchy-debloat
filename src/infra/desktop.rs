use crate::domain::catalog::{
    AUTOSTART_KNOWN_ORPHANS, DESKTOP_ENTRIES_TO_HIDE, DESKTOP_ENTRIES_TO_REMOVE,
    DESKTOP_ORPHANS_WHEN_PKG_ABSENT, NPX_STUBS_TO_REMOVE,
};
use crate::domain::plan::{extract_exec_binary, inject_no_display, CleanupReport};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct UserPaths {
    pub home: PathBuf,
    pub local_apps: PathBuf,
    pub sys_apps: PathBuf,
    pub autostart: PathBuf,
    pub local_bin: PathBuf,
    pub omarchy_state: PathBuf,
    pub agent_dispatchers: PathBuf,
}

impl UserPaths {
    pub fn from_env() -> Self {
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string()));
        let omarchy_state = home.join(".local/state/omarchy");
        let agent_dispatchers = omarchy_state.join("agent-accounts/bin");
        Self {
            local_apps: home.join(".local/share/applications"),
            sys_apps: PathBuf::from("/usr/share/applications"),
            autostart: home.join(".config/autostart"),
            local_bin: home.join(".local/bin"),
            omarchy_state,
            agent_dispatchers,
            home,
        }
    }
}

pub fn apply_or_preview_cleanup(
    paths: &UserPaths,
    installed_pkgs: &HashSet<String>,
    dry_run: bool,
) -> CleanupReport {
    let mut report = CleanupReport::default();
    if !dry_run {
        let _ = fs::create_dir_all(&paths.local_apps);
    }

    clean_local_desktop_entries(paths, installed_pkgs, dry_run, &mut report);
    hide_system_desktop_entries(paths, dry_run, &mut report);
    clean_autostart_entries(paths, installed_pkgs, dry_run, &mut report);
    clean_npx_stubs(paths, dry_run, &mut report);
    mark_preinstalls_removed(paths, dry_run, &mut report);
    report
}

fn clean_local_desktop_entries(
    paths: &UserPaths,
    installed_pkgs: &HashSet<String>,
    dry_run: bool,
    report: &mut CleanupReport,
) {
    for entry in DESKTOP_ENTRIES_TO_REMOVE {
        let target = paths.local_apps.join(entry);
        if !target.exists() {
            continue;
        }
        if dry_run || fs::remove_file(&target).is_ok() {
            report.desktop_removed.push((*entry).to_string());
        }
    }

    for &(entry, pkg) in DESKTOP_ORPHANS_WHEN_PKG_ABSENT {
        if installed_pkgs.contains(pkg) {
            continue;
        }
        let target = paths.local_apps.join(entry);
        if target.exists() && (dry_run || fs::remove_file(&target).is_ok()) {
            report.desktop_removed.push(entry.to_string());
        }
    }
}

fn hide_system_desktop_entries(paths: &UserPaths, dry_run: bool, report: &mut CleanupReport) {
    for entry in DESKTOP_ENTRIES_TO_HIDE {
        let sys_file = paths.sys_apps.join(entry);
        if !sys_file.exists() {
            continue;
        }
        let local_file = paths.local_apps.join(entry);
        if is_already_hidden(&local_file) {
            continue;
        }
        let Ok(content) = fs::read_to_string(&sys_file) else {
            continue;
        };
        let Some(updated) = inject_no_display(&content) else {
            continue;
        };
        if dry_run || fs::write(&local_file, updated).is_ok() {
            report.desktop_hidden.push((*entry).to_string());
        }
    }
}

fn is_already_hidden(path: &Path) -> bool {
    let Ok(existing) = fs::read_to_string(path) else {
        return false;
    };
    existing
        .lines()
        .any(|line| matches!(line.trim(), "NoDisplay=true" | "Hidden=true"))
}

fn clean_autostart_entries(
    paths: &UserPaths,
    installed_pkgs: &HashSet<String>,
    dry_run: bool,
    report: &mut CleanupReport,
) {
    let Ok(entries) = fs::read_dir(&paths.autostart) else {
        return;
    };

    let mut names: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("desktop"))
        .collect();
    names.sort();

    for path in names {
        let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !is_orphaned_autostart(file_name, &path, installed_pkgs) {
            continue;
        }
        if dry_run || fs::remove_file(&path).is_ok() {
            report.autostart_removed.push(file_name.to_string());
        }
    }
}

fn is_orphaned_autostart(file_name: &str, path: &Path, installed_pkgs: &HashSet<String>) -> bool {
    for &(known_file, pkgs) in AUTOSTART_KNOWN_ORPHANS {
        if file_name == known_file && !pkgs.iter().any(|p| installed_pkgs.contains(*p)) {
            return true;
        }
    }

    let Ok(content) = fs::read_to_string(path) else {
        return false;
    };
    if content.lines().any(|line| line.trim() == "Hidden=true") {
        return false;
    }

    let Some(exec_bin) = extract_exec_binary(&content) else {
        return false;
    };
    exec_bin.starts_with('/') && !Path::new(&exec_bin).exists()
}

fn clean_npx_stubs(paths: &UserPaths, dry_run: bool, report: &mut CleanupReport) {
    for stub in NPX_STUBS_TO_REMOVE {
        let target = paths.local_bin.join(stub);
        if !target.exists() {
            continue;
        }
        if dry_run || fs::remove_file(&target).is_ok() {
            report.stubs_removed.push((*stub).to_string());
        }
    }
}

fn mark_preinstalls_removed(paths: &UserPaths, dry_run: bool, report: &mut CleanupReport) {
    let marker = paths.omarchy_state.join("preinstalls-removed");
    if marker.exists() {
        return;
    }
    if dry_run {
        report.state_marked = true;
        return;
    }
    if fs::create_dir_all(&paths.omarchy_state).is_ok() && fs::write(&marker, b"").is_ok() {
        report.state_marked = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_user_paths() -> (PathBuf, UserPaths) {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock ok")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("omarchy-debloat-test-{nanos}"));
        let paths = UserPaths {
            home: root.clone(),
            local_apps: root.join("local_apps"),
            sys_apps: root.join("sys_apps"),
            autostart: root.join("autostart"),
            local_bin: root.join("local_bin"),
            omarchy_state: root.join("state"),
            agent_dispatchers: root.join("state/agent-accounts/bin"),
        };
        fs::create_dir_all(&paths.local_apps).expect("mkdir");
        fs::create_dir_all(&paths.sys_apps).expect("mkdir");
        fs::create_dir_all(&paths.autostart).expect("mkdir");
        fs::create_dir_all(&paths.local_bin).expect("mkdir");
        (root, paths)
    }

    #[test]
    fn cleanup_handles_desktop_autostart_stubs_and_dry_run() {
        let (root, paths) = temp_user_paths();
        fs::write(
            paths.local_apps.join("Game Vibes.desktop"),
            "[Desktop Entry]\n",
        )
        .expect("write");
        fs::write(paths.local_apps.join("foot.desktop"), "[Desktop Entry]\n").expect("write");
        fs::write(
            paths.local_apps.join("Alacritty.desktop"),
            "[Desktop Entry]\n",
        )
        .expect("write");
        fs::write(
            paths.sys_apps.join("org.gnome.Papers.desktop"),
            "[Desktop Entry]\nName=Document Viewer\n",
        )
        .expect("write");
        fs::write(
            paths.autostart.join("1password.desktop"),
            "[Desktop Entry]\nExec=/opt/1Password/1password --silent\n",
        )
        .expect("write");
        fs::write(paths.local_bin.join("codex"), "#!/bin/sh\n").expect("write");

        let mut pkgs = HashSet::new();
        pkgs.insert("alacritty".to_string());
        let preview = apply_or_preview_cleanup(&paths, &pkgs, true);
        assert_eq!(
            preview.desktop_removed,
            vec!["Game Vibes.desktop", "foot.desktop"]
        );
        assert_eq!(preview.desktop_hidden, vec!["org.gnome.Papers.desktop"]);
        assert_eq!(preview.autostart_removed, vec!["1password.desktop"]);
        assert_eq!(preview.stubs_removed, vec!["codex"]);
        assert!(preview.state_marked);
        assert!(paths.local_apps.join("Game Vibes.desktop").exists());
        assert!(paths.local_apps.join("Alacritty.desktop").exists());

        let applied = apply_or_preview_cleanup(&paths, &pkgs, false);
        assert_eq!(applied, preview);
        assert!(!paths.local_apps.join("Game Vibes.desktop").exists());
        assert!(!paths.local_apps.join("foot.desktop").exists());
        assert!(paths.local_apps.join("Alacritty.desktop").exists());
        assert!(!paths.autostart.join("1password.desktop").exists());
        assert!(!paths.local_bin.join("codex").exists());
        assert!(paths.omarchy_state.join("preinstalls-removed").exists());

        let _ = fs::remove_dir_all(root);
    }
}
