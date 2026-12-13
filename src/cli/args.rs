use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "omarchy-debloat",
    author = "Praveen Senpai <pvnt20@gmail.com>",
    version = env!("CARGO_PKG_VERSION"),
    about = "Minimal, fast Omarchy preinstalled packages, launchers & autostart purge utility"
)]
pub struct Args {
    /// Non-interactive mode: purge all detected Default packages and launchers
    #[arg(short, long)]
    pub all: bool,

    /// Include Optional/Aggressive targets (in --all, --dry-run, or --list)
    #[arg(short = 'A', long)]
    pub aggressive: bool,

    /// Automatic confirmation for non-interactive purge
    #[arg(short, long)]
    pub yes: bool,

    /// List currently installed target packages without modifying the system
    #[arg(short, long)]
    pub list: bool,

    /// Preview exact packages, launchers, autostart entries, and stubs without modifying anything
    #[arg(short = 'n', long)]
    pub dry_run: bool,

    /// Emit deterministic machine-readable JSON on stdout
    #[arg(long)]
    pub json: bool,

    /// Disable ANSI color output
    #[arg(long)]
    pub no_color: bool,
}
