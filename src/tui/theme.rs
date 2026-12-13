use std::io::IsTerminal;

pub fn configure_colors(no_color: bool, json_mode: bool) -> bool {
    let disabled = no_color
        || json_mode
        || std::env::var_os("NO_COLOR").is_some()
        || matches!(std::env::var("TERM").as_deref(), Ok("dumb"))
        || !std::io::stdout().is_terminal();

    let enabled = !disabled;
    colored::control::set_override(enabled);
    enabled
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;

    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_duration_ms(ms: u128) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else {
        format!("{:.2}s", (ms as f64) / 1000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_and_durations_cleanly() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024 * 15), "15.0 KiB");
        assert_eq!(format_bytes(1024 * 1024 * 125), "125.0 MiB");
        assert_eq!(format_duration_ms(420), "420ms");
        assert_eq!(format_duration_ms(2450), "2.45s");
    }
}
