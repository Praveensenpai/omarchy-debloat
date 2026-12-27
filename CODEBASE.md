# CODEBASE.md: omarchy-debloat Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/cli/args.rs` (Role: cli, Lines: 38)
- **Responsibility**: Core cli logic in src/cli/args.rs
- **Imports**: use clap :: Parser 
- **Types & Enums**:
  ```rust
  pub struct Args
  ```

### `src/cli.rs` (Role: cli, Lines: 3)
- **Responsibility**: Core cli logic in src/cli.rs
- **Imports**: pub use args :: Args 

### `src/domain/catalog.rs` (Role: domain, Lines: 217)
- **Responsibility**: Core domain logic in src/domain/catalog.rs
- **Types & Enums**:
  ```rust
  pub enum Tier
  pub enum TargetKind
  pub struct PackageTarget
  pub struct AgentTargetSpec
  ```
- **Public Functions & Signatures**:
  ```rust
  fn label (self) -> & 'static str
  fn label (self) -> & 'static str
  fn all_package_targets () -> Vec < PackageTarget >
  ```

### `src/domain/plan.rs` (Role: domain, Lines: 188)
- **Responsibility**: Core domain logic in src/domain/plan.rs
- **Imports**: use crate :: domain :: catalog :: { TargetKind , Tier } , use std :: collections :: HashMap 
- **Types & Enums**:
  ```rust
  pub struct InstalledPackage
  pub struct CleanupReport
  pub struct PurgeSummary
  ```
- **Public Functions & Signatures**:
  ```rust
  fn total_entries_cleaned (& self) -> usize
  fn reclaimed_bytes (& self) -> u64
  fn inject_no_display (content : & str) -> Option < String >
  fn extract_exec_binary (content : & str) -> Option < String >
  fn parse_pacman_qi_sizes (output : & str) -> HashMap < String , u64 >
  ```

### `src/domain.rs` (Role: domain, Lines: 2)
- **Responsibility**: Core domain logic in src/domain.rs

### `src/error.rs` (Role: general, Lines: 38)
- **Responsibility**: Core general logic in src/error.rs
- **Imports**: use std :: fmt , use std :: io 
- **Types & Enums**:
  ```rust
  pub enum AppError
  ```
- **Public Functions & Signatures**:
  ```rust
  fn exit_code (& self) -> i32
  ```

### `src/infra/agent.rs` (Role: infra, Lines: 159)
- **Responsibility**: Core infra logic in src/infra/agent.rs
- **Imports**: use crate :: domain :: catalog :: { AgentTargetSpec , TargetKind , Tier , AGENT_TARGETS } , use crate :: domain :: plan :: InstalledPackage , use crate :: infra :: desktop :: UserPaths , use crate :: infra :: pacman :: { query_package_sizes , remove_package } , use std :: collections :: HashSet , use std :: fs , use std :: path :: { Path , PathBuf } , use std :: process :: Command 
- **Public Functions & Signatures**:
  ```rust
  fn scan_agent_targets (paths : & UserPaths , installed_pkgs : & HashSet < String > ,) -> Vec < InstalledPackage >
  fn remove_agent_target (paths : & UserPaths , id : & str , installed_pkgs : & mut HashSet < String > ,) -> bool
  ```

### `src/infra/desktop.rs` (Role: infra, Lines: 268)
- **Responsibility**: Core infra logic in src/infra/desktop.rs
- **Imports**: use crate :: domain :: catalog :: { AUTOSTART_KNOWN_ORPHANS , DESKTOP_ENTRIES_TO_HIDE , DESKTOP_ENTRIES_TO_REMOVE , DESKTOP_ORPHANS_WHEN_PKG_ABSENT , NPX_STUBS_TO_REMOVE , } , use crate :: domain :: plan :: { extract_exec_binary , inject_no_display , CleanupReport } , use std :: collections :: HashSet , use std :: fs , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub struct UserPaths
  ```
- **Public Functions & Signatures**:
  ```rust
  fn from_env () -> Self
  fn apply_or_preview_cleanup (paths : & UserPaths , installed_pkgs : & HashSet < String > , dry_run : bool ,) -> CleanupReport
  ```

### `src/infra/omarchy.rs` (Role: infra, Lines: 27)
- **Responsibility**: Core infra logic in src/infra/omarchy.rs
- **Imports**: use std :: io :: ErrorKind , use std :: path :: Path , use std :: process :: Command 
- **Public Functions & Signatures**:
  ```rust
  fn run_omarchy_helpers (local_apps : & Path) -> bool
  ```

### `src/infra/pacman.rs` (Role: infra, Lines: 96)
- **Responsibility**: Core infra logic in src/infra/pacman.rs
- **Imports**: use crate :: domain :: catalog :: { all_package_targets , TargetKind } , use crate :: domain :: plan :: { parse_pacman_qi_sizes , InstalledPackage } , use crate :: error :: AppError , use std :: collections :: { HashMap , HashSet } , use std :: process :: Command 
- **Public Functions & Signatures**:
  ```rust
  fn query_installed_set () -> Result < HashSet < String > , AppError >
  fn scan_targets (installed_set : & HashSet < String >) -> Vec < InstalledPackage >
  fn query_package_sizes (names : & [& str]) -> HashMap < String , u64 >
  fn ensure_sudo () -> Result < () , AppError >
  fn remove_package (pkg : & str) -> bool
  ```

### `src/infra.rs` (Role: infra, Lines: 4)
- **Responsibility**: Core infra logic in src/infra.rs

### `src/main.rs` (Role: general, Lines: 266)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use clap :: Parser , use cli :: Args , use colored :: Colorize , use domain :: catalog :: { TargetKind , Tier , AGENT_TARGETS } , use domain :: plan :: { InstalledPackage , PurgeSummary } , use error :: AppError , use infra :: agent :: { remove_agent_target , scan_agent_targets } , use infra :: desktop :: { apply_or_preview_cleanup , UserPaths } , use infra :: omarchy :: run_omarchy_helpers , use infra :: pacman :: { ensure_sudo , query_installed_set , remove_package , scan_targets } , use std :: collections :: HashSet , use std :: io :: IsTerminal , use std :: time :: Instant , use tui :: json :: { print_json_list , print_json_summary } , use tui :: progress :: { create_progress_bar , create_spinner } , use tui :: render :: { print_cleanup_report , print_header , print_package_list , print_scan_counts , print_summary , select_packages_interactive , } , use tui :: theme :: { configure_colors , format_bytes , format_duration_ms } 

### `src/tui/json.rs` (Role: tui, Lines: 81)
- **Responsibility**: Core tui logic in src/tui/json.rs
- **Imports**: use crate :: domain :: plan :: { CleanupReport , InstalledPackage , PurgeSummary } 
- **Public Functions & Signatures**:
  ```rust
  fn print_json_list (packages : & [InstalledPackage])
  fn print_json_summary (summary : & PurgeSummary , dry_run : bool)
  ```

### `src/tui/progress.rs` (Role: tui, Lines: 35)
- **Responsibility**: Core tui logic in src/tui/progress.rs
- **Imports**: use indicatif :: { ProgressBar , ProgressDrawTarget , ProgressStyle } , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn create_spinner (msg : & str , interactive : bool) -> ProgressBar
  fn create_progress_bar (total : u64 , interactive : bool) -> ProgressBar
  ```

### `src/tui/prompt.rs` (Role: tui, Lines: 129)
- **Responsibility**: Core tui logic in src/tui/prompt.rs
- **Imports**: use dialoguer :: console :: { style , Style , Term } , use dialoguer :: theme :: Theme , use std :: fmt 
- **Types & Enums**:
  ```rust
  pub struct MinimalTheme
  ```
- **Public Functions & Signatures**:
  ```rust
  fn terminal_dimensions () -> (usize , usize)
  fn format_row (name : & str , meta : & str , desc : & str , max_width : usize) -> String
  ```

### `src/tui/render.rs` (Role: tui, Lines: 193)
- **Responsibility**: Core tui logic in src/tui/render.rs
- **Imports**: use crate :: domain :: catalog :: { TargetKind , Tier } , use crate :: domain :: plan :: { CleanupReport , InstalledPackage , PurgeSummary } , use crate :: error :: AppError , use crate :: tui :: prompt :: { format_row , terminal_dimensions , MinimalTheme } , use crate :: tui :: theme :: { format_bytes , format_duration_ms } , use colored :: Colorize , use dialoguer :: MultiSelect 
- **Public Functions & Signatures**:
  ```rust
  fn print_header (version : & str)
  fn print_scan_counts (packages : & [InstalledPackage])
  fn print_package_list (packages : & [InstalledPackage] , show_optional : bool)
  fn select_packages_interactive (packages : & [InstalledPackage] , color : bool ,) -> Result < Vec < InstalledPackage > , AppError >
  fn print_cleanup_report (cleanup : & CleanupReport , dry_run : bool)
  fn print_summary (summary : & PurgeSummary , dry_run : bool)
  ```

### `src/tui/theme.rs` (Role: tui, Lines: 52)
- **Responsibility**: Core tui logic in src/tui/theme.rs
- **Imports**: use std :: io :: IsTerminal 
- **Public Functions & Signatures**:
  ```rust
  fn configure_colors (no_color : bool , json_mode : bool) -> bool
  fn format_bytes (bytes : u64) -> String
  fn format_duration_ms (ms : u128) -> String
  ```

### `src/tui.rs` (Role: tui, Lines: 5)
- **Responsibility**: Core tui logic in src/tui.rs

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
