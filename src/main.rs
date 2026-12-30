mod cli;
mod domain;
mod error;
mod infra;
mod tui;

use clap::Parser;
use cli::Args;
use colored::Colorize;
use domain::catalog::{TargetKind, Tier, AGENT_TARGETS};
use domain::plan::{InstalledPackage, PurgeSummary};
use error::AppError;
use infra::agent::{remove_agent_target, scan_agent_targets};
use infra::desktop::{apply_or_preview_cleanup, UserPaths};
use infra::omarchy::run_omarchy_helpers;
use infra::pacman::{ensure_sudo, query_installed_set, remove_package, scan_targets};
use std::collections::HashSet;
use std::io::IsTerminal;
use std::time::Instant;
use tui::json::{print_json_list, print_json_summary};
use tui::progress::{create_progress_bar, create_spinner};
use tui::render::{
    print_cleanup_report, print_header, print_package_list, print_scan_counts, print_summary,
    select_packages_interactive,
};
use tui::theme::{configure_colors, format_bytes, format_duration_ms};

const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/omarchy-debloat",
    "omarchy-debloat",
    env!("CARGO_PKG_VERSION"),
    "OMARCHY_DEBLOAT_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "omarchy-debloat-x86_64-unknown-linux-gnu.tar.gz",
));

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "update") {
        let yes = args.iter().skip(2).any(|a| a == "-y" || a == "--yes");
        if let Err(err) = koushin::run_update_cli(&UPDATE, yes) {
            eprintln!("{} {}", "✗".red().bold(), err);
            std::process::exit(1);
        }
        return;
    }
    let update_rx = koushin::spawn_background_check(&UPDATE);
    let res = run();
    koushin::report_if_ready(&UPDATE, update_rx);
    if let Err(err) = res {
        eprintln!("{} {}", "✗".red().bold(), err);
        std::process::exit(err.exit_code());
    }
}

fn run() -> Result<(), AppError> {
    let start = Instant::now();
    let args = Args::parse();
    let color = configure_colors(args.no_color, args.json);

    let show_tty = std::io::stderr().is_terminal() && !args.json;
    if !args.json {
        print_header(env!("CARGO_PKG_VERSION"));
    }

    let paths = UserPaths::from_env();
    let spinner = create_spinner("Scanning packages & agent launchers...", show_tty);
    let installed_result = query_installed_set();
    spinner.finish_and_clear();
    let mut installed_set = installed_result?;

    let mut targets = scan_targets(&installed_set);
    targets.extend(scan_agent_targets(&paths, &installed_set));

    if args.list {
        return handle_list_mode(&args, &targets);
    }

    if !args.json {
        print_scan_counts(&targets);
    }

    let selected = choose_targets(&args, &targets, color)?;
    if args.dry_run {
        return handle_dry_run(&args, selected, &installed_set, start);
    }

    execute_purge(&args, &selected, &mut installed_set, start)
}

fn handle_list_mode(args: &Args, packages: &[InstalledPackage]) -> Result<(), AppError> {
    let filtered: Vec<InstalledPackage> = packages
        .iter()
        .filter(|p| args.aggressive || p.tier == Tier::Default)
        .cloned()
        .collect();

    if args.json {
        print_json_list(&filtered);
        return Ok(());
    }

    print_scan_counts(packages);
    print_package_list(packages, args.aggressive);
    Ok(())
}

fn choose_targets(
    args: &Args,
    packages: &[InstalledPackage],
    color: bool,
) -> Result<Vec<InstalledPackage>, AppError> {
    if args.all || args.yes || args.dry_run {
        return Ok(packages
            .iter()
            .filter(|p| args.aggressive || p.tier == Tier::Default)
            .cloned()
            .collect());
    }

    if packages.is_empty() || !std::io::stdout().is_terminal() {
        return Ok(Vec::new());
    }

    select_packages_interactive(packages, color)
}

fn handle_dry_run(
    args: &Args,
    selected: Vec<InstalledPackage>,
    installed_set: &HashSet<String>,
    start: Instant,
) -> Result<(), AppError> {
    let mut simulated_set = installed_set.clone();
    for pkg in &selected {
        simulated_set.remove(&pkg.name);
        if pkg.kind == TargetKind::Agent {
            if let Some(spec) = AGENT_TARGETS.iter().find(|s| s.id == pkg.name) {
                simulated_set.remove(spec.pacman_pkg);
            }
        }
    }

    let paths = UserPaths::from_env();
    let cleanup = apply_or_preview_cleanup(&paths, &simulated_set, true);
    let summary = PurgeSummary {
        packages_removed: selected,
        packages_failed: Vec::new(),
        cleanup,
        elapsed_ms: start.elapsed().as_millis(),
    };

    if args.json {
        print_json_summary(&summary, true);
        return Ok(());
    }

    if !summary.packages_removed.is_empty() {
        print_package_list(&summary.packages_removed, true);
    }
    print_cleanup_report(&summary.cleanup, true);
    print_summary(&summary, true);
    Ok(())
}

fn execute_purge(
    args: &Args,
    selected: &[InstalledPackage],
    installed_set: &mut HashSet<String>,
    start: Instant,
) -> Result<(), AppError> {
    if selected.is_empty() {
        let summary = PurgeSummary {
            elapsed_ms: start.elapsed().as_millis(),
            ..PurgeSummary::default()
        };
        if args.json {
            print_json_summary(&summary, false);
        } else {
            println!("{} No targets selected. Nothing modified.", "·".dimmed());
        }
        return Ok(());
    }

    if selected.iter().any(|p| p.has_pacman_pkg) {
        ensure_sudo()?;
    }

    let paths = UserPaths::from_env();
    let (removed, failed) = remove_selected_targets(selected, &paths, installed_set, args);

    let mut cleanup = apply_or_preview_cleanup(&paths, installed_set, false);
    cleanup.shell_restarted = run_omarchy_helpers(&paths.local_apps);

    let summary = PurgeSummary {
        packages_removed: removed,
        packages_failed: failed,
        cleanup,
        elapsed_ms: start.elapsed().as_millis(),
    };

    if args.json {
        print_json_summary(&summary, false);
        return Ok(());
    }

    print_cleanup_report(&summary.cleanup, false);
    print_summary(&summary, false);
    Ok(())
}

fn remove_selected_targets(
    selected: &[InstalledPackage],
    paths: &UserPaths,
    installed_set: &mut HashSet<String>,
    args: &Args,
) -> (Vec<InstalledPackage>, Vec<String>) {
    if selected.is_empty() {
        return (Vec::new(), Vec::new());
    }

    if !args.json {
        println!(
            "\n{} {}",
            "Removing targets".bold(),
            format!("[{}]", selected.len()).dimmed()
        );
    }

    let show_tty = std::io::stderr().is_terminal() && !args.json;
    let pb = create_progress_bar(selected.len() as u64, show_tty);
    let mut removed = Vec::new();
    let mut failed = Vec::new();

    for pkg in selected {
        pb.set_message(pkg.name.clone());
        let step_start = Instant::now();
        let ok = remove_one_target(pkg, paths, installed_set);

        if !args.json {
            log_target_result(&pb, pkg, ok, step_start.elapsed().as_millis());
        }
        if ok {
            removed.push(pkg.clone());
        } else {
            failed.push(pkg.name.clone());
        }
        pb.inc(1);
    }

    pb.finish_and_clear();
    (removed, failed)
}

fn remove_one_target(
    pkg: &InstalledPackage,
    paths: &UserPaths,
    installed_set: &mut HashSet<String>,
) -> bool {
    match pkg.kind {
        TargetKind::Package => {
            let removed_pkg = remove_package(&pkg.name);
            if removed_pkg {
                installed_set.remove(&pkg.name);
            }
            removed_pkg
        }
        TargetKind::Agent => remove_agent_target(paths, &pkg.name, installed_set),
    }
}

fn log_target_result(
    pb: &indicatif::ProgressBar,
    pkg: &InstalledPackage,
    ok: bool,
    elapsed_ms: u128,
) {
    if ok {
        let size = if pkg.size_bytes > 0 {
            format_bytes(pkg.size_bytes)
        } else {
            pkg.kind.label().to_string()
        };
        let dur = format_duration_ms(elapsed_ms);
        pb.println(format!(
            "  {} {:<24} {:>9}  {}",
            "✓".green().bold(),
            pkg.name.bold(),
            size.dimmed(),
            dur.dimmed()
        ));
    } else {
        pb.println(format!(
            "  {} {:<24} {}",
            "✗".red().bold(),
            pkg.name.bold(),
            "failed".red()
        ));
    }
}
