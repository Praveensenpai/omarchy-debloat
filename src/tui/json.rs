use crate::domain::plan::{CleanupReport, InstalledPackage, PurgeSummary};

pub fn print_json_list(packages: &[InstalledPackage]) {
    let mut out = String::from("{\"packages\":[");
    append_packages_json(&mut out, packages);
    let total_bytes: u64 = packages.iter().map(|p| p.size_bytes).sum();
    out.push_str(&format!("],\"total_size_bytes\":{total_bytes}}}"));
    println!("{out}");
}

pub fn print_json_summary(summary: &PurgeSummary, dry_run: bool) {
    let mut out = String::from("{");
    out.push_str(&format!("\"dry_run\":{dry_run},"));
    out.push_str("\"packages_removed\":[");
    append_packages_json(&mut out, &summary.packages_removed);
    out.push_str("],\"packages_failed\":[");
    append_strings_json(&mut out, &summary.packages_failed);
    out.push_str("],\"reclaimed_bytes\":");
    out.push_str(&summary.reclaimed_bytes().to_string());
    out.push_str(",\"cleanup\":");
    append_cleanup_json(&mut out, &summary.cleanup);
    out.push_str(&format!(",\"elapsed_ms\":{}}}", summary.elapsed_ms));
    println!("{out}");
}

fn append_packages_json(out: &mut String, packages: &[InstalledPackage]) {
    for (idx, pkg) in packages.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"name\":\"{}\",\"description\":\"{}\",\"tier\":\"{}\",\"kind\":\"{}\",\"size_bytes\":{}}}",
            escape_json(&pkg.name),
            escape_json(&pkg.description),
            pkg.tier.label(),
            pkg.kind.label(),
            pkg.size_bytes
        ));
    }
}

fn append_cleanup_json(out: &mut String, cleanup: &CleanupReport) {
    out.push_str("{\"desktop_removed\":[");
    append_strings_json(out, &cleanup.desktop_removed);
    out.push_str("],\"desktop_hidden\":[");
    append_strings_json(out, &cleanup.desktop_hidden);
    out.push_str("],\"autostart_removed\":[");
    append_strings_json(out, &cleanup.autostart_removed);
    out.push_str("],\"stubs_removed\":[");
    append_strings_json(out, &cleanup.stubs_removed);
    out.push_str(&format!(
        "],\"state_marked\":{},\"shell_restarted\":{}}}",
        cleanup.state_marked, cleanup.shell_restarted
    ));
}

fn append_strings_json(out: &mut String, items: &[String]) {
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&escape_json(item));
        out.push('"');
    }
}

fn escape_json(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c => escaped.push(c),
        }
    }
    escaped
}
