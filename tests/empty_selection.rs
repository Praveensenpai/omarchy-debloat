use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

struct TestEnv {
    root: PathBuf,
    home: PathBuf,
    bin: PathBuf,
    desktop: PathBuf,
    autostart: PathBuf,
    state_marker: PathBuf,
    calls_log: PathBuf,
}

impl TestEnv {
    fn new(label: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("omarchy-debloat-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let home = root.join("home");
        let bin = root.join("bin");
        let apps = home.join(".local/share/applications");
        let autostart_dir = home.join(".config/autostart");
        let state_dir = home.join(".local/state/omarchy");
        fs::create_dir_all(&bin).expect("create bin");
        fs::create_dir_all(&apps).expect("create apps");
        fs::create_dir_all(&autostart_dir).expect("create autostart");
        fs::create_dir_all(&state_dir).expect("create state");

        let desktop = apps.join("Game Vibes.desktop");
        fs::write(
            &desktop,
            "[Desktop Entry]\nName=Game Vibes\nExec=/bin/false\n",
        )
        .expect("write desktop");
        let autostart = autostart_dir.join("1password.desktop");
        fs::write(
            &autostart,
            "[Desktop Entry]\nName=1Password\nExec=/nonexistent/1password\n",
        )
        .expect("write autostart");
        let state_marker = state_dir.join("preinstalls-removed");
        let calls_log = root.join("calls.log");

        write_exec(&bin.join("pacman"), "#!/usr/bin/env bash\nexit 0\n");
        write_exec(
            &bin.join("sudo"),
            "#!/usr/bin/env bash\necho sudo >> \"$FAKE_CALL_LOG\"\nexit 1\n",
        );
        write_exec(
            &bin.join("omarchy-restart-shell"),
            "#!/usr/bin/env bash\necho shell >> \"$FAKE_CALL_LOG\"\nexit 0\n",
        );

        Self {
            root,
            home,
            bin,
            desktop,
            autostart,
            state_marker,
            calls_log,
        }
    }

    fn run(&self, extra_args: &[&str]) -> std::process::Output {
        let base_path = std::env::var("PATH").unwrap_or_default();
        let path = format!("{}:{base_path}", self.bin.display());
        Command::new(env!("CARGO_BIN_EXE_omarchy-debloat"))
            .args(extra_args)
            .env("HOME", &self.home)
            .env("XDG_DATA_HOME", self.home.join(".local/share"))
            .env("XDG_CONFIG_HOME", self.home.join(".config"))
            .env("XDG_STATE_HOME", self.home.join(".local/state"))
            .env("FAKE_CALL_LOG", &self.calls_log)
            .env("OMARCHY_DEBLOAT_NO_UPDATE_CHECK", "1")
            .env("PATH", path)
            .output()
            .expect("run omarchy-debloat")
    }

    fn assert_untouched(&self) {
        assert!(self.desktop.exists(), "desktop launcher was modified");
        assert!(self.autostart.exists(), "autostart entry was modified");
        assert!(!self.state_marker.exists(), "state marker was created");
        assert!(!self.calls_log.exists(), "sudo or shell restart was called");
    }
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn write_exec(path: &Path, body: &str) {
    fs::write(path, body).expect("write shim");
    let mut perms = fs::metadata(path).expect("metadata").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms).expect("chmod");
}

#[test]
fn empty_selection_plain_makes_zero_modifications() {
    let env = TestEnv::new("plain");
    let out = env.run(&[]);
    assert!(out.status.success(), "expected exit 0");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("No targets selected. Nothing modified."));
    env.assert_untouched();
}

#[test]
fn empty_selection_json_makes_zero_modifications() {
    let env = TestEnv::new("json");
    let out = env.run(&["--json"]);
    assert!(out.status.success(), "expected exit 0");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("\"packages_removed\":[]") || stdout.contains("\"packages_removed\": []")
    );
    assert!(
        stdout.contains("\"state_marked\":false") || stdout.contains("\"state_marked\": false")
    );
    assert!(
        stdout.contains("\"shell_restarted\":false")
            || stdout.contains("\"shell_restarted\": false")
    );
    env.assert_untouched();
}
