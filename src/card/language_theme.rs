//! Themes of the languages card.
//!
//! The languages card has its own list, apart from the graph's
//! ([`super::GRAPH_THEMES`]) and from the cards that still share
//! [`super::CardTheme`]. `/themes?card=languages` serves this list and
//! `theme=` on `/languages` reads it, so adding, changing or removing a theme
//! here touches no other card.
//!
//! To add a language theme, add one entry to [`LANGUAGE_THEMES`]. The first
//! entry is the default. Colors are CSS colors written as text: `#rrggbb`,
//! `rgba(...)`, `transparent` or, for `panel`, `none`.

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct LanguageTheme {
    /// Value of the `theme` parameter. Lowercase, words joined by `-`.
    pub id: &'static str,
    /// Name shown in the theme picker.
    pub name: &'static str,
    /// Behind the whole card.
    pub background: &'static str,
    /// Fill of the panels on the card.
    pub panel: &'static str,
    /// Thin inner line on a panel's edge.
    pub highlight: &'static str,
    pub border: &'static str,
    /// Language names.
    pub text: &'static str,
    /// Percentages, the repository name and the empty bar track.
    pub muted: &'static str,
    /// The card title.
    pub title: &'static str,
}

pub const LANGUAGE_THEMES: &[LanguageTheme] = &[
    LanguageTheme {
        id: "light",
        name: "Light",
        background: "transparent",
        panel: "none",
        highlight: "rgba(255,255,255,0.3)",
        border: "rgba(0,0,0,0.15)",
        text: "#24292f",
        muted: "#777",
        title: "#ec4899",
    },
    LanguageTheme {
        id: "dark",
        name: "Dark",
        background: "#0d1117",
        panel: "#161b22",
        highlight: "rgba(255,255,255,0.08)",
        border: "#30363d",
        text: "#e6edf3",
        muted: "#8b949e",
        title: "#ec4899",
    },
    LanguageTheme {
        id: "github-dimmed",
        name: "GitHub Dimmed",
        background: "#22272e",
        panel: "#2d333b",
        highlight: "rgba(255,255,255,0.06)",
        border: "#444c56",
        text: "#adbac7",
        muted: "#768390",
        title: "#e275ad",
    },
    LanguageTheme {
        id: "dracula",
        name: "Dracula",
        background: "#282a36",
        panel: "#21222c",
        highlight: "rgba(255,255,255,0.05)",
        border: "#44475a",
        text: "#f8f8f2",
        muted: "#6272a4",
        title: "#ff79c6",
    },
    LanguageTheme {
        id: "nord",
        name: "Nord",
        background: "#2e3440",
        panel: "#3b4252",
        highlight: "rgba(255,255,255,0.05)",
        border: "#4c566a",
        text: "#eceff4",
        muted: "#9aa5b8",
        title: "#88c0d0",
    },
    LanguageTheme {
        id: "tokyo-night",
        name: "Tokyo Night",
        background: "#1a1b26",
        panel: "#24283b",
        highlight: "rgba(255,255,255,0.05)",
        border: "#414868",
        text: "#c0caf5",
        muted: "#7982a9",
        title: "#bb9af7",
    },
    LanguageTheme {
        id: "solarized-light",
        name: "Solarized Light",
        background: "#fdf6e3",
        panel: "#eee8d5",
        highlight: "rgba(255,255,255,0.4)",
        border: "#d6cfb9",
        text: "#586e75",
        muted: "#657b83",
        title: "#d33682",
    },
];

impl LanguageTheme {
    /// The first theme in [`LANGUAGE_THEMES`].
    pub const DEFAULT: Self = LANGUAGE_THEMES[0];

    /// Finds a theme by id. Case-insensitive, and `_` or a space count as `-`.
    pub fn parse(value: &str) -> Option<Self> {
        let wanted = value.trim().to_ascii_lowercase().replace(['_', ' '], "-");
        LANGUAGE_THEMES
            .iter()
            .find(|theme| theme.id == wanted)
            .copied()
    }

    /// `light, dark, ...`, for error messages.
    pub fn id_list() -> String {
        LANGUAGE_THEMES
            .iter()
            .map(|theme| theme.id)
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The colors as `(parameter name, color)` pairs, named like the graph's
    /// color parameters so every theme picker draws its swatch the same way:
    /// the background and border, the title as the line and point, the
    /// language names as the text.
    pub fn colors(&self) -> [(&'static str, &'static str); 7] {
        [
            ("bg_color", self.background),
            ("border_color", self.border),
            ("title_color", self.title),
            ("color", self.text),
            ("line", self.title),
            ("point", self.title),
            ("area_color", self.muted),
        ]
    }
}

impl Default for LanguageTheme {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_parse_back() {
        for (index, theme) in LANGUAGE_THEMES.iter().enumerate() {
            assert_eq!(LanguageTheme::parse(theme.id), Some(*theme));
            assert!(
                LANGUAGE_THEMES[..index]
                    .iter()
                    .all(|other| other.id != theme.id),
                "duplicate id {}",
                theme.id
            );
            assert!(
                theme
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{} is not a kebab-case id",
                theme.id
            );
        }
    }

    #[test]
    fn parse_is_forgiving_about_case_and_separators() {
        assert_eq!(
            LanguageTheme::parse(" Tokyo_Night ").unwrap().id,
            "tokyo-night"
        );
        assert!(LanguageTheme::parse("neon").is_none());
    }
}
