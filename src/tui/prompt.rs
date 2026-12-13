use dialoguer::console::{style, Style, Term};
use dialoguer::theme::Theme;
use std::fmt;

pub struct MinimalTheme {
    pub color: bool,
}

impl MinimalTheme {
    fn styled(&self, s: &str, style_fn: impl FnOnce(Style) -> Style) -> String {
        if !self.color {
            return s.to_string();
        }
        style_fn(Style::new().for_stderr()).apply_to(s).to_string()
    }
}

impl Theme for MinimalTheme {
    fn format_prompt(&self, f: &mut dyn fmt::Write, prompt: &str) -> fmt::Result {
        if prompt.is_empty() {
            return Ok(());
        }
        let mark = self.styled("?", |st| st.cyan().bold());
        let title = self.styled(prompt, |st| st.bold());
        let hint = self.styled("(Space toggle · Enter confirm · Esc cancel)", |st| {
            st.dim()
        });
        write!(f, "{mark} {title} {hint}")
    }

    fn format_multi_select_prompt(&self, f: &mut dyn fmt::Write, prompt: &str) -> fmt::Result {
        self.format_prompt(f, prompt)
    }

    fn format_multi_select_prompt_selection(
        &self,
        f: &mut dyn fmt::Write,
        _prompt: &str,
        selections: &[&str],
    ) -> fmt::Result {
        if selections.is_empty() {
            let dot = self.styled("·", |st| st.dim());
            let msg = self.styled("No targets selected", |st| st.dim());
            return write!(f, "{dot} {msg}");
        }
        let check = self.styled("✓", |st| st.green().bold());
        let count = selections.len();
        let label = format!("Selected {count} target(s)");
        write!(f, "{check} {}", self.styled(&label, |st| st.bold()))
    }

    fn format_multi_select_prompt_item(
        &self,
        f: &mut dyn fmt::Write,
        text: &str,
        checked: bool,
        active: bool,
    ) -> fmt::Result {
        let cursor = if active {
            self.styled("❯", |st| st.cyan().bold())
        } else {
            " ".to_string()
        };

        let checkbox = if checked {
            self.styled("[✓]", |st| st.green().bold())
        } else {
            self.styled("[ ]", |st| st.dim())
        };

        let body = if active {
            self.styled(text, |st| st.cyan().bold())
        } else if checked {
            text.to_string()
        } else if self.color {
            style(text).for_stderr().dim().to_string()
        } else {
            text.to_string()
        };

        write!(f, "{cursor} {checkbox} {body}")
    }
}

pub fn terminal_dimensions() -> (usize, usize) {
    let (rows, cols) = Term::stderr().size();
    (rows as usize, cols as usize)
}

pub fn format_row(name: &str, meta: &str, desc: &str, max_width: usize) -> String {
    let prefix = format!("{name:<21} {meta:>9}  ");
    let prefix_len = prefix.chars().count();
    let avail = max_width.saturating_sub(prefix_len + 8);
    if avail < 8 {
        return format!("{name:<21} {meta:>9}");
    }
    let clipped = truncate_chars(desc, avail);
    format!("{prefix}{clipped}")
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    if max_chars <= 1 {
        return "…".to_string();
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_long_rows_to_fit_terminal_width() {
        let row = format_row(
            "omarchy-themes-loops",
            "39.8 MiB",
            "Live video background loops for themes",
            50,
        );
        assert!(row.chars().count() <= 42);
        assert!(row.ends_with('…'));
    }
}
