use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

pub fn run_omarchy_helpers(local_apps: &Path) -> bool {
    let _ = Command::new("omarchy-webapp-remove-all").output();
    let _ = Command::new("omarchy-tui-remove-all").output();
    let _ = Command::new("update-desktop-database")
        .arg(local_apps)
        .output();

    restart_omarchy_shell()
}

fn restart_omarchy_shell() -> bool {
    match Command::new("omarchy-restart-shell").output() {
        Ok(out) if out.status.success() => return true,
        Ok(_) => return false,
        Err(err) if err.kind() != ErrorKind::NotFound => return false,
        Err(_) => {}
    }

    Command::new("omarchy-restart-walker")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}
