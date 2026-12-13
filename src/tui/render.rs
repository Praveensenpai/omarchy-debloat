use crate::domain::catalog::Tier;
use crate::domain::plan::{CleanupReport, InstalledPackage, PurgeSummary};
use crate::error::AppError;
use crate::tui::theme::{format_bytes, format_duration_ms};
use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, MultiSelect};

pub fn print_header(version: &str) {
    println!(
        "{} {}",
        "omarchy-debloat".bold(),
        format!("v{version}").cyan()
    );
    println!("{}", "─".repeat(56).bright_black());
}

pub fn print_scan_counts(packages: &[InstalledPackage]) {
    if packages.is_empty() {
        println!(
            "{} {}",
            "✓".green().bold(),
            "Zero preinstalled target packages detected.".green()
        );
        return;
    }

    let default_count = packages.iter().filter(|p| p.tier == Tier::Default).count();
    let optional_count = packages.iter().filter(|p| p.tier == Tier::Optional).count();
    let total_bytes: u64 = packages.iter().map(|p| p.size_bytes).sum();

    println!(
        "{} Found {} default, {} optional targets {}",
        "!".yellow().bold(),
        default_count.to_string().bold(),
        optional_count.to_string().bold(),
        format!("({})", format_bytes(total_bytes)).dimmed()
    );
}

pub fn print_package_list(packages: &[InstalledPackage], show_optional: bool) {
    let defaults: Vec<_> = packages
        .iter()
        .filter(|p| p.tier == Tier::Default)
        .collect();
    let optionals: Vec<_> = packages
        .iter()
        .filter(|p| p.tier == Tier::Optional)
        .collect();

    if !defaults.is_empty() {
        print_tier_group("Default", &defaults);
    }
    if show_optional && !optionals.is_empty() {
        print_tier_group("Optional (--aggressive)", &optionals);
    }
}

fn print_tier_group(title: &str, items: &[&InstalledPackage]) {
    println!("\n{}", title.bold().cyan());
    for pkg in items {
        println!(
            "  {:<24} {:>10}  {}",
            pkg.name.bold(),
            format_bytes(pkg.size_bytes).dimmed(),
            pkg.description.dimmed()
        );
    }
}

pub fn select_packages_interactive(
    packages: &[InstalledPackage],
) -> Result<Vec<InstalledPackage>, AppError> {
    let items: Vec<String> = packages
        .iter()
        .map(|pkg| {
            let tag = match pkg.tier {
                Tier::Default => "[default] ".cyan().to_string(),
                Tier::Optional => "[optional]".yellow().to_string(),
            };
            format!(
                "{tag} {:<22} {:>9}  {}",
                pkg.name.bold(),
                format_bytes(pkg.size_bytes).dimmed(),
                pkg.description.dimmed()
            )
        })
        .collect();

    let defaults: Vec<bool> = packages
        .iter()
        .map(|pkg| pkg.tier == Tier::Default)
        .collect();

    println!(
        "\n{} {}",
        "Select targets".bold(),
        "(Space: toggle, Enter: confirm, Esc: cancel)".dimmed()
    );

    let indices = MultiSelect::with_theme(&ColorfulTheme::default())
        .items(&items)
        .defaults(&defaults)
        .interact_opt()
        .map_err(|_| AppError::Cancelled)?
        .ok_or(AppError::Cancelled)?;

    Ok(indices.into_iter().map(|i| packages[i].clone()).collect())
}

pub fn print_cleanup_report(cleanup: &CleanupReport, dry_run: bool) {
    let heading = if dry_run {
        "System cleanup preview"
    } else {
        "System cleanup"
    };
    println!("\n{}", heading.bold());

    print_cleanup_line(
        "Launchers",
        &format!(
            "{} removed, {} hidden",
            cleanup.desktop_removed.len(),
            cleanup.desktop_hidden.len()
        ),
        cleanup.desktop_removed.is_empty() && cleanup.desktop_hidden.is_empty(),
    );
    print_cleanup_line(
        "Autostart",
        &format!("{} orphaned removed", cleanup.autostart_removed.len()),
        cleanup.autostart_removed.is_empty(),
    );
    print_cleanup_line(
        "NPX stubs",
        &format!("{} removed", cleanup.stubs_removed.len()),
        cleanup.stubs_removed.is_empty(),
    );
    let omarchy_msg = match (cleanup.state_marked, cleanup.shell_restarted) {
        (true, true) => "preinstalls marked, shell restarted",
        (true, false) => "preinstalls marked",
        (false, true) => "shell restarted",
        (false, false) => "up to date",
    };
    print_cleanup_line(
        "Omarchy",
        omarchy_msg,
        !cleanup.state_marked && !cleanup.shell_restarted,
    );
}

fn print_cleanup_line(label: &str, detail: &str, nothing_to_do: bool) {
    let icon = if nothing_to_do {
        "·".dimmed()
    } else {
        "✓".green().bold()
    };
    println!("  {icon} {:<11} {}", label.bold(), detail.dimmed());
}

pub fn print_summary(summary: &PurgeSummary, dry_run: bool) {
    let elapsed = format_duration_ms(summary.elapsed_ms);
    let reclaimed = format_bytes(summary.reclaimed_bytes());
    let verb = if dry_run { "Would purge" } else { "Purged" };

    println!(
        "\n{} {} {} {} and {} {} in {}",
        "✓".green().bold(),
        verb.bold(),
        summary.packages_removed.len().to_string().green().bold(),
        "package(s)".bold(),
        summary.cleanup.total_entries_cleaned().to_string().cyan(),
        "entry(s)".bold(),
        elapsed.dimmed()
    );
    if summary.reclaimed_bytes() > 0 {
        println!("  {} {}", "Reclaimed:".dimmed(), reclaimed.green().bold());
    }
    if !summary.packages_failed.is_empty() {
        println!(
            "  {} {}",
            "Failed:".red().bold(),
            summary.packages_failed.join(", ").red()
        );
    }
}
