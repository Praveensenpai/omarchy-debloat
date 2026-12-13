#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tier {
    Default,
    Optional,
}

impl Tier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Optional => "optional",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackageTarget {
    pub name: &'static str,
    pub description: &'static str,
    pub tier: Tier,
}

pub const DEFAULT_PACKAGES: &[(&str, &str)] = &[
    ("1password-beta", "1Password Beta password manager"),
    ("1password-cli", "1Password CLI"),
    ("aether", "Aether peer-to-peer newsreader"),
    ("cliamp", "Cliamp music player"),
    ("typora", "Typora Markdown editor"),
    ("spotify", "Spotify desktop music client"),
    ("libreoffice-fresh", "LibreOffice office suite"),
    ("xournalpp", "Xournal++ handwriting & PDF editor"),
    ("signal-desktop", "Signal private messenger"),
    ("pinta", "Pinta image editor"),
    ("obsidian", "Obsidian knowledge base"),
    ("obs-studio", "OBS Studio recorder & streaming"),
    ("kdenlive", "Kdenlive video editor"),
    ("lazydocker", "LazyDocker TUI"),
    ("localsend", "LocalSend file sharing client"),
    ("localsend-bin", "LocalSend binary package"),
    ("gnome-calculator", "GNOME Calculator"),
    ("system-config-printer", "Printer configuration tool"),
    ("cups", "Common Unix Printing System"),
    ("cups-filters", "CUPS printer filters"),
    ("cups-browsed", "CUPS network printer browser"),
    ("cups-pdf", "CUPS PDF printer driver"),
    ("cups-pk-helper", "CUPS PolicyKit helper"),
    ("moonlight-qt", "Moonlight game streaming client"),
    ("omacalc", "Omacalc calculator"),
    ("omacut", "Omacut video trimmer"),
    ("omawrite", "Omawrite Markdown writer"),
    ("fantasi", "Fantasi Omarchy preinstalled app"),
    ("flowtunes", "Flowtunes Omarchy music player"),
    ("gliff", "Gliff Omarchy preinstalled app"),
    ("hype", "Hype Omarchy preinstalled app"),
    ("monologue", "Monologue Omarchy dictation/notes app"),
    ("plain", "Plain Omarchy plain-text editor"),
    ("signed", "Signed Omarchy PDF/document signer"),
    ("superwhisper-bin", "Superwhisper dictation backend"),
    ("disktree-bin", "Disktree disk space treemap GUI"),
    ("tobi-try", "Try workspace directory switcher"),
    ("pi-coding-agent", "Pi terminal coding agent"),
    ("playwright-cli", "Playwright browser automation CLI"),
    ("herdr", "Herdr AI coding agent workspace manager"),
    ("omarchy-local-ai", "Omarchy local LLM recipe runner"),
    ("dotnet-runtime", ".NET Core runtime"),
    ("omarchy-themes-loops", "Live video background loops"),
    ("bolt", "Thunderbolt 3 device manager"),
    ("asdcontrol", "Apple USB-C display brightness control"),
];

pub const OPTIONAL_PACKAGES: &[(&str, &str)] = &[
    ("chromium", "Chromium web browser"),
    ("claude-code", "Claude Code CLI"),
    ("podman", "Podman container engine"),
    ("papers", "GNOME Papers document viewer"),
    ("folio", "Omarchy file manager"),
    ("omasnap", "Omarchy screenshot & annotation overlay"),
    ("omaview", "Omarchy image & media viewer"),
    ("foot", "Foot lightweight Wayland terminal"),
    ("fcitx5-chewing", "Fcitx5 Traditional Chinese Chewing IME"),
    ("fcitx5-chinese-addons", "Fcitx5 Chinese IME addons"),
    ("fcitx5-hangul", "Fcitx5 Korean Hangul IME"),
    ("fcitx5-table-extra", "Fcitx5 extra table IMEs"),
    ("maplemono-nf-cn-basic", "Maple Mono NF CN font"),
    ("noto-fonts-cjk-vf", "Noto CJK variable fonts"),
];

pub const DESKTOP_ENTRIES_TO_REMOVE: &[&str] = &[
    "typora.desktop",
    "localsend.desktop",
    "moonlight-qt.desktop",
    "omacalc.desktop",
    "omacut.desktop",
    "omawrite.desktop",
    "Game Vibes.desktop",
    "Herdr.desktop",
    "Activity Monitor.desktop",
];

pub const DESKTOP_ENTRIES_TO_HIDE: &[&str] = &[
    "org.freedesktop.IBus.Setup.desktop",
    "gnome-color-panel.desktop",
    "org.gnome.ColorProfileViewer.desktop",
    "org.gnome.Evince.desktop",
    "org.gnome.Papers.desktop",
    "assistant.desktop",
    "designer.desktop",
    "linguist.desktop",
    "qdbusviewer.desktop",
    "org.kde.heaptrack.desktop",
];

pub const AUTOSTART_KNOWN_ORPHANS: &[(&str, &[&str])] =
    &[("1password.desktop", &["1password-beta", "1password"])];

pub const NPX_STUBS_TO_REMOVE: &[&str] = &["codex", "copilot", "opencode", "playwright-cli", "pi"];

pub fn all_package_targets() -> Vec<PackageTarget> {
    let mut targets = Vec::with_capacity(DEFAULT_PACKAGES.len() + OPTIONAL_PACKAGES.len());
    for &(name, description) in DEFAULT_PACKAGES {
        targets.push(PackageTarget {
            name,
            description,
            tier: Tier::Default,
        });
    }
    for &(name, description) in OPTIONAL_PACKAGES {
        targets.push(PackageTarget {
            name,
            description,
            tier: Tier::Optional,
        });
    }
    targets
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_has_no_duplicates_and_excludes_google_chrome() {
        let mut seen = HashSet::new();
        for target in all_package_targets() {
            assert_ne!(target.name, "google-chrome");
            assert!(
                seen.insert(target.name),
                "duplicate package in catalog: {}",
                target.name
            );
        }
    }
}
