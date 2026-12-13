mod cli;
mod domain;
mod error;
mod infra;
mod tui;

use clap::Parser;
use cli::Args;
use colored::Colorize;
use domain::catalog::Tier;
use domain::plan::{InstalledPackage, PurgeSummary};
use error::AppError;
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

fn main() {
    if let Err(err) = run() {
        eprintln!("{} {}", "✗".red().bold(), err);
        std::process::exit(err.exit_code());
    }
}

fn run() -> Result<(), AppError> {
    let start = Instant::now();
    let args = Args::parse();
    configure_colors(args.no_color, args.json);

    let show_tty = std::io::stderr().is_terminal() && !args.json;
    if !args.json {
        print_header(env!("CARGO_PKG_VERSION"));
    }

    let spinner = create_spinner("Scanning pacman database...", show_tty);
    let installed_result = query_installed_set();
    spinner.finish_and_clear();
    let mut installed_set = installed_result?;
    let packages = scan_targets(&installed_set);

    if args.list {
        return handle_list_mode(&args, &packages);
    }

    if !args.json {
        print_scan_counts(&packages);
    }

    let selected = choose_targets(&args, &packages)?;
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

    select_packages_interactive(packages)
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
    if !selected.is_empty() {
        ensure_sudo()?;
    }

    let show_tty = std::io::stderr().is_terminal() && !args.json;
    let (removed, failed) = remove_selected_packages(selected, installed_set, show_tty, args.json);

    let paths = UserPaths::from_env();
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

fn remove_selected_packages(
    selected: &[InstalledPackage],
    installed_set: &mut HashSet<String>,
    show_tty: bool,
    json_mode: bool,
) -> (Vec<InstalledPackage>, Vec<String>) {
    if selected.is_empty() {
        return (Vec::new(), Vec::new());
    }

    if !json_mode {
        println!(
            "\n{} {}",
            "Removing packages".bold(),
            format!("[{}]", selected.len()).dimmed()
        );
    }

    let pb = create_progress_bar(selected.len() as u64, show_tty);
    let mut removed = Vec::new();
    let mut failed = Vec::new();

    for pkg in selected {
        pb.set_message(pkg.name.clone());
        let step_start = Instant::now();
        if remove_package(&pkg.name) {
            installed_set.remove(&pkg.name);
            let dur = format_duration_ms(step_start.elapsed().as_millis());
            if !json_mode {
                pb.println(format!(
                    "  {} {:<24} {:>9}  {}",
                    "✓".green().bold(),
                    pkg.name.bold(),
                    format_bytes(pkg.size_bytes).dimmed(),
                    dur.dimmed()
                ));
            }
            removed.push(pkg.clone());
        } else {
            if !json_mode {
                pb.println(format!(
                    "  {} {:<24} {}",
                    "✗".red().bold(),
                    pkg.name.bold(),
                    "failed".red()
                ));
            }
            failed.push(pkg.name.clone());
        }
        pb.inc(1);
    }

    pb.finish_and_clear();
    (removed, failed)
}
