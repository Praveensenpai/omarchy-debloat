<div align="center">

# omarchy-debloat

**Cleanly remove unwanted preinstalled apps, leftover launchers, and broken startup entries on Omarchy.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/omarchy-debloat/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=archlinux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/omarchy-debloat/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/omarchy-debloat?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Arch%20%2F%20Omarchy-FCC624?style=flat-square&logo=archlinux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.gif" alt="omarchy-debloat showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23a6e3a1" width="16" height="16" /> | **Safe Defaults** | Never touches your browser (`google-chrome`), Docker, Firefox, or Kitty. |
| <img src="https://api.iconify.design/lucide/check-circle.svg?color=%2389b4fa" width="16" height="16" /> | **Empty Means Nothing** | Selecting zero items skips cleanup, state changes, and shell restarts. |
| <img src="https://api.iconify.design/lucide/layers.svg?color=%23f9e2af" width="16" height="16" /> | **Two Tiers** | Separates common clutter (Default) from optional apps (`--aggressive`). |
| <img src="https://api.iconify.design/lucide/eye.svg?color=%23cba6f7" width="16" height="16" /> | **Preview First** | `--list` and `--dry-run` run without `sudo` or disk changes. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/omarchy-debloat/main/install.sh | bash
```

Update anytime:

```bash
omarchy-debloat update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/omarchy-debloat.git
cd omarchy-debloat && cargo build --release
install -Dm 755 target/release/omarchy-debloat ~/.local/bin/omarchy-debloat
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
omarchy-debloat                     # Pick items interactively
omarchy-debloat --dry-run           # Preview without making changes
omarchy-debloat --list              # List detected items and sizes
omarchy-debloat --all               # Remove default clutter
omarchy-debloat --all --aggressive  # Include optional apps
```

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
