# omarchy-debloat — Omarchy 4.x Preinstall & Clutter Purger

> **Fast interactive and automated Omarchy preinstalled packages, desktop launchers, autostart entries, and NPX stub purger written in Rust.**

[![Latest Release](https://img.shields.io/github/v/release/Praveensenpai/omarchy-debloat?style=for-the-badge&color=cba6f7)](https://github.com/Praveensenpai/omarchy-debloat/releases)
[![Rust 2021](https://img.shields.io/badge/Rust-2021%20Edition-DEA584?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Arch%20%2F%20Omarchy-FCC624?style=for-the-badge&logo=archlinux&logoColor=black)](https://github.com/Praveensenpai/omarchy-debloat)
[![License](https://img.shields.io/badge/License-MIT-89b4fa?style=for-the-badge)](LICENSE)

> [!TIP]
> **Safe Defaults · Browser Preserved · Zero-Prompt Inspection**
> `google-chrome` is excluded from all purge tiers, empty selections make zero modifications (skipping cleanup, state updates, and shell restarts), and `--list` / `--dry-run` run without `sudo`.

```text
omarchy-debloat v0.2.1
────────────────────────────────────────────────────────
! Found 4 default, 3 optional targets (364.8 MiB)

? Select targets (Space toggle · Enter confirm · Esc cancel)
❯ [✓] pi-coding-agent       125.0 MiB  Pi terminal coding agent
  [✓] omarchy-themes-loops   39.8 MiB  Live video background loops
  [ ] claude-code            agent     [agent] Claude Code launcher, binary & dispatcher
  [ ] codex                  agent     [agent] Codex launcher, mise install & dispatcher

Removing targets [2]
  ✓ pi-coding-agent        125.0 MiB  2.40s
  ✓ omarchy-themes-loops    39.8 MiB  610ms

System cleanup
  ✓ Launchers    1 removed, 6 hidden
  ✓ Autostart    1 orphaned removed
  ✓ NPX stubs    1 removed
  ✓ Omarchy      preinstalls marked, shell restarted

Purged 2 package(s) and 9 entry(s) in 3.12s
  Reclaimed: 164.8 MiB
```

---

## Key Features

- **Single-Shot Pacman Inspection**: Queries `pacman -Qq` and `pacman -Qi` in two batch calls instead of spawning per-package subprocesses.
- **Two-Tier Package Catalog**: Separates universal Omarchy bloat (`Default`) from opinionated/core tools (`Optional` via `--aggressive`).
- **Minimal `uv`/`bun`-Style CLI**: Clean single-line completion logs, determinate `indicatif` progress bar, disk-space reclaimed summary, `NO_COLOR`/`--no-color`, and `--json`.
- **Launchers & Autostart Cleanup**: Removes leftover `.desktop` files (`Game Vibes.desktop`, `Herdr.desktop`, `omacalc.desktop`, etc.), hides system clutter (`org.gnome.Papers.desktop`, Qt tools, `org.kde.heaptrack.desktop`), and purges broken or orphaned `~/.config/autostart/*.desktop` entries (`1password.desktop`).
- **Omarchy 4.x Native Sync**: Cleans NPX stubs (`codex`, `copilot`, `opencode`, `playwright-cli`, `pi`), writes `~/.local/state/omarchy/preinstalls-removed`, and triggers `omarchy-restart-shell` (with fallback to `omarchy-restart-walker`).

---

## Quick Start

### One-Liner Magic (Recommended)

```bash
TAG=$(curl -fsSL https://api.github.com/repos/Praveensenpai/omarchy-debloat/releases/latest | grep '"tag_name"' | sed 's/.*"tag_name": *"\(.*\)".*/\1/') && curl -fsSL "https://raw.githubusercontent.com/Praveensenpai/omarchy-debloat/${TAG}/install.sh" | bash
```

### Building From Source

```bash
git clone https://github.com/Praveensenpai/omarchy-debloat.git
cd omarchy-debloat
cargo build --release
install -Dm 755 target/release/omarchy-debloat ~/.local/bin/omarchy-debloat
```

---

## CLI Usage

```bash
# Interactive TUI (Default items pre-checked, Optional items unchecked)
omarchy-debloat

# Preview exact removals without sudo or disk writes
omarchy-debloat --dry-run
omarchy-debloat --dry-run --aggressive

# List installed targets with sizes (supports --json)
omarchy-debloat --list
omarchy-debloat --list --aggressive --json

# Non-interactive purge of Default targets only
omarchy-debloat --all

# Non-interactive purge of Default + Optional targets
omarchy-debloat --all --aggressive
```

---

## Target Scope

| Tier | Mode | Covered Targets |
| --- | --- | --- |
| **Default** | Pre-checked / `--all` | Omarchy 3.x & 4.x bloat (`1password-beta`, `1password-cli`, `aether`, `cliamp`, `typora`, `spotify`, `libreoffice-fresh`, `xournalpp`, `signal-desktop`, `pinta`, `obsidian`, `obs-studio`, `kdenlive`, `lazydocker`, `localsend`, `gnome-calculator`, `cups*`, `moonlight-qt`, `omacalc`, `omacut`, `omawrite`, `fantasi`, `flowtunes`, `gliff`, `hype`, `monologue`, `plain`, `signed`, `superwhisper-bin`, `disktree-bin`, `tobi-try`, `pi-coding-agent`, `playwright-cli`, `herdr`, `omarchy-local-ai`, `dotnet-runtime`, `omarchy-themes-loops`, `bolt`, `asdcontrol`) |
| **Optional** | Unchecked / `--aggressive` | `chromium`, `claude-code` (pkg + launcher/binary/dispatcher), `codex` (`openai-codex` + launcher/mise/dispatcher), `podman`, `papers`, `folio`, `omasnap`, `omaview`, `foot`, `alacritty`, `fcitx5-chewing`, `fcitx5-chinese-addons`, `fcitx5-hangul`, `fcitx5-table-extra`, `maplemono-nf-cn-basic`, `noto-fonts-cjk-vf` |
| **Preserved** | Never touched | `google-chrome`, `docker`, `firefox`, `brave-origin-bin`, `kitty`, `omarchy-agent-agy.desktop` |

---

## License

Distributed under the [MIT License](LICENSE).
© Praveen Senpai ([@Praveensenpai](https://github.com/Praveensenpai))
