//! Themes of the contributors card.
//!
//! The contributors card has its own list, apart from the graph's
//! ([`crate::card::GRAPH_THEMES`]). `/themes?card=contributors` serves this list
//! and `--theme` on the contributors card reads it, so adding, changing or removing a
//! theme here touches no other card. The colors are the same as the activity and
//! overview cards use for these seven names.
//!
//! To add a contributors theme, add one entry to [`CONTRIBUTORS_THEMES`] and a
//! matching variant to [`crate::card::CardTheme`]. The first entry is the
//! default. Colors are CSS colors written as text: `#rrggbb`, `rgba(...)`,
//! `none` or `transparent`. The series and stripe colors are the same in
//! every theme.

use std::borrow::Cow;

use crate::card::{
    CardTheme,
    render::{Palette, palette_colors},
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ContributorsTheme {
    /// Value of the `theme` parameter.
    pub id: &'static str,
    /// Name shown in the theme picker.
    pub name: &'static str,
    /// Behind the whole card.
    pub background: &'static str,
    /// Fill of each panel.
    pub panel_fill: &'static str,
    pub panel_stroke: &'static str,
    pub panel_highlight: &'static str,
    /// Captions.
    pub secondary_text: &'static str,
    /// Up and down trend arrows.
    pub trend_up: &'static str,
    pub trend_down: &'static str,
    /// The top-contributor strip.
    pub contributor: &'static str,
    /// Titles and values.
    pub text: &'static str,
    pub accent: &'static str,
}

impl ContributorsTheme {
    /// The seven swatch colors the theme picker shows, named as for the other
    /// repository cards.
    pub fn colors(&self) -> [(&'static str, String); 7] {
        palette_colors(&self.palette())
    }

    /// The theme the card selected with `theme`, or the default one.
    pub fn of(theme: CardTheme) -> &'static Self {
        let id = theme.id();
        CONTRIBUTORS_THEMES
            .iter()
            .find(|candidate| candidate.id == id)
            .unwrap_or(&CONTRIBUTORS_THEMES[0])
    }

    pub(crate) fn palette(&self) -> Palette {
        let color = |value: &'static str| Cow::Borrowed(value);
        Palette {
            background: color(self.background),
            panel_fill: color(self.panel_fill),
            panel_stroke: color(self.panel_stroke),
            panel_highlight: color(self.panel_highlight),
            secondary_text: color(self.secondary_text),
            trend_up: color(self.trend_up),
            trend_down: color(self.trend_down),
            contributor: color(self.contributor),
            text: color(self.text),
            accent: color(self.accent),
            ..Palette::brand()
        }
    }
}

pub const CONTRIBUTORS_THEMES: &[ContributorsTheme] = &[
    ContributorsTheme {
        id: "light",
        name: "Light",
        background: "transparent",
        panel_fill: "none",
        panel_stroke: "rgba(0,0,0,0.15)",
        panel_highlight: "rgba(255,255,255,0.3)",
        secondary_text: "#777",
        trend_up: "#459631",
        trend_down: "#CF3E3E",
        contributor: "#487B41",
        text: "#24292f",
        accent: "#ec4899",
    },
    ContributorsTheme {
        id: "dark",
        name: "Dark",
        background: "#0d1117",
        panel_fill: "#161b22",
        panel_stroke: "#30363d",
        panel_highlight: "rgba(255,255,255,0.08)",
        secondary_text: "#8b949e",
        trend_up: "#56d364",
        trend_down: "#f85149",
        contributor: "#7ee787",
        text: "#e6edf3",
        accent: "#ec4899",
    },
    ContributorsTheme {
        id: "github-dimmed",
        name: "GitHub Dimmed",
        background: "#22272e",
        panel_fill: "#2d333b",
        panel_stroke: "#444c56",
        panel_highlight: "rgba(255,255,255,0.06)",
        secondary_text: "#768390",
        trend_up: "#57ab5a",
        trend_down: "#e5534b",
        contributor: "#6bc46d",
        text: "#adbac7",
        accent: "#e275ad",
    },
    ContributorsTheme {
        id: "dracula",
        name: "Dracula",
        background: "#282a36",
        panel_fill: "#21222c",
        panel_stroke: "#44475a",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#6272a4",
        trend_up: "#50fa7b",
        trend_down: "#ff5555",
        contributor: "#50fa7b",
        text: "#f8f8f2",
        accent: "#ff79c6",
    },
    ContributorsTheme {
        id: "nord",
        name: "Nord",
        background: "#2e3440",
        panel_fill: "#3b4252",
        panel_stroke: "#4c566a",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#9aa5b8",
        trend_up: "#a3be8c",
        trend_down: "#bf616a",
        contributor: "#a3be8c",
        text: "#eceff4",
        accent: "#88c0d0",
    },
    ContributorsTheme {
        id: "tokyo-night",
        name: "Tokyo Night",
        background: "#1a1b26",
        panel_fill: "#24283b",
        panel_stroke: "#414868",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#7982a9",
        trend_up: "#9ece6a",
        trend_down: "#f7768e",
        contributor: "#9ece6a",
        text: "#c0caf5",
        accent: "#bb9af7",
    },
    ContributorsTheme {
        id: "solarized-light",
        name: "Solarized Light",
        background: "#fdf6e3",
        panel_fill: "#eee8d5",
        panel_stroke: "#d6cfb9",
        panel_highlight: "rgba(255,255,255,0.4)",
        secondary_text: "#657b83",
        trend_up: "#859900",
        trend_down: "#dc322f",
        contributor: "#859900",
        text: "#586e75",
        accent: "#d33682",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_theme_has_an_entry() {
        assert_eq!(CONTRIBUTORS_THEMES.len(), CardTheme::ALL.len());
        for theme in CardTheme::ALL {
            assert_eq!(ContributorsTheme::of(theme).id, theme.id());
        }
    }

    /// The contributors draws the same colors as before it had its own list.
    #[test]
    fn colors_match_the_shared_palette() {
        for theme in CardTheme::ALL {
            let own = ContributorsTheme::of(theme).palette();
            let shared = Palette::for_theme(theme);
            assert_eq!(own.background, shared.background);
            assert_eq!(own.panel_fill, shared.panel_fill);
            assert_eq!(own.panel_stroke, shared.panel_stroke);
            assert_eq!(own.panel_highlight, shared.panel_highlight);
            assert_eq!(own.secondary_text, shared.secondary_text);
            assert_eq!(own.text, shared.text);
            assert_eq!(own.accent, shared.accent);
            assert_eq!(own.trend_up, shared.trend_up);
            assert_eq!(own.trend_down, shared.trend_down);
            assert_eq!(own.contributor, shared.contributor);
        }
    }
}
