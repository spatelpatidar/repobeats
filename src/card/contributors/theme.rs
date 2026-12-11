//! Themes of the contributors card.
//!
//! The contributors card has its own list, apart from the graph's
//! ([`crate::card::GRAPH_THEMES`]). `/themes?card=contributors` serves this list
//! and `--theme` on the contributors card reads it, so adding, changing or removing a
//! theme here touches no other card.
//!
//! To add a contributors theme, add one entry to [`CONTRIBUTORS_THEMES`]. The first entry is the
//! default. Colors are CSS colors written as text: `#rrggbb`, `rgba(...)`,
//! `none` or `transparent`. The series and stripe colors are the same in
//! every theme.

use std::borrow::Cow;

use crate::card::render::{Palette, palette_colors};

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

    /// The theme the card uses when `theme` is not given: the first of the list.
    pub fn default_theme() -> &'static Self {
        &CONTRIBUTORS_THEMES[0]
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
    ContributorsTheme {
        id: "aurora",
        name: "Aurora",
        background: "#070d1f",
        panel_fill: "#0f1b3a",
        panel_stroke: "#1f6f8b",
        panel_highlight: "rgba(0,229,255,0.08)",
        secondary_text: "#8fb3d9",
        trend_up: "#3dffa0",
        trend_down: "#ff6b8b",
        contributor: "#00e5ff",
        text: "#f2fbff",
        accent: "#00e5ff",
    },
    ContributorsTheme {
        id: "neon-nights",
        name: "Neon Nights",
        background: "#0b0120",
        panel_fill: "#1a0838",
        panel_stroke: "#7a1fd1",
        panel_highlight: "rgba(255,43,214,0.10)",
        secondary_text: "#c4a6f0",
        trend_up: "#2bffb0",
        trend_down: "#ff5c7c",
        contributor: "#ff3de0",
        text: "#fff4ff",
        accent: "#ff3de0",
    },
    ContributorsTheme {
        id: "sunset",
        name: "Sunset",
        background: "#1c0b1f",
        panel_fill: "#2f1236",
        panel_stroke: "#c2410c",
        panel_highlight: "rgba(255,179,71,0.10)",
        secondary_text: "#f0b9a0",
        trend_up: "#8dff9e",
        trend_down: "#ff6b6b",
        contributor: "#ff8a3d",
        text: "#fff6ee",
        accent: "#ffb02e",
    },
    ContributorsTheme {
        id: "emerald",
        name: "Emerald",
        background: "#03130d",
        panel_fill: "#082a1d",
        panel_stroke: "#0f9d6a",
        panel_highlight: "rgba(46,232,154,0.09)",
        secondary_text: "#8fd4b8",
        trend_up: "#6dff6d",
        trend_down: "#ff7a7a",
        contributor: "#2ee89a",
        text: "#effff8",
        accent: "#2ee89a",
    },
    ContributorsTheme {
        id: "ultraviolet",
        name: "Ultraviolet",
        background: "#10062a",
        panel_fill: "#1d0f4a",
        panel_stroke: "#6d4aff",
        panel_highlight: "rgba(167,139,250,0.12)",
        secondary_text: "#bba9f5",
        trend_up: "#5dffc4",
        trend_down: "#ff7096",
        contributor: "#b794ff",
        text: "#f6f2ff",
        accent: "#b794ff",
    },
    ContributorsTheme {
        id: "cyber-lime",
        name: "Cyber Lime",
        background: "#050505",
        panel_fill: "#121212",
        panel_stroke: "#4d5f00",
        panel_highlight: "rgba(198,255,26,0.07)",
        secondary_text: "#a8b08a",
        trend_up: "#c6ff1a",
        trend_down: "#ff5252",
        contributor: "#c6ff1a",
        text: "#fbfff0",
        accent: "#c6ff1a",
    },
    ContributorsTheme {
        id: "crimson",
        name: "Crimson",
        background: "#140508",
        panel_fill: "#260b12",
        panel_stroke: "#b3122f",
        panel_highlight: "rgba(255,59,92,0.09)",
        secondary_text: "#e0a3ae",
        trend_up: "#5dff9d",
        trend_down: "#ff8a9d",
        contributor: "#ff4d6d",
        text: "#fff3f5",
        accent: "#ff4d6d",
    },
    ContributorsTheme {
        id: "gold-rush",
        name: "Gold Rush",
        background: "#0b0903",
        panel_fill: "#1b1606",
        panel_stroke: "#a67c00",
        panel_highlight: "rgba(255,200,61,0.09)",
        secondary_text: "#d4c28a",
        trend_up: "#a6f06a",
        trend_down: "#ff7a59",
        contributor: "#ffc83d",
        text: "#fffbea",
        accent: "#ffc83d",
    },
    ContributorsTheme {
        id: "bubblegum",
        name: "Bubblegum",
        background: "#ffe9f4",
        panel_fill: "#ffffff",
        panel_stroke: "#ff9acb",
        panel_highlight: "rgba(255,255,255,0.7)",
        secondary_text: "#7a3560",
        trend_up: "#00734d",
        trend_down: "#c9162c",
        contributor: "#c4006e",
        text: "#3a0a28",
        accent: "#c4006e",
    },
    ContributorsTheme {
        id: "mint-fresh",
        name: "Mint Fresh",
        background: "#dcfbee",
        panel_fill: "#ffffff",
        panel_stroke: "#5fd9a8",
        panel_highlight: "rgba(255,255,255,0.7)",
        secondary_text: "#2d6b57",
        trend_up: "#00693f",
        trend_down: "#c0262d",
        contributor: "#007a5a",
        text: "#052e22",
        accent: "#007a5a",
    },
    ContributorsTheme {
        id: "sky-pop",
        name: "Sky Pop",
        background: "#dff0ff",
        panel_fill: "#ffffff",
        panel_stroke: "#6db7ff",
        panel_highlight: "rgba(255,255,255,0.7)",
        secondary_text: "#3c5f86",
        trend_up: "#00693f",
        trend_down: "#c0262d",
        contributor: "#0057e6",
        text: "#07213f",
        accent: "#0057e6",
    },
    ContributorsTheme {
        id: "citrus",
        name: "Citrus",
        background: "#fff4d6",
        panel_fill: "#ffffff",
        panel_stroke: "#ffb627",
        panel_highlight: "rgba(255,255,255,0.7)",
        secondary_text: "#7a5a12",
        trend_up: "#2c6e00",
        trend_down: "#c0262d",
        contributor: "#b84a00",
        text: "#2b1c00",
        accent: "#b84a00",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_the_default_comes_first() {
        assert_eq!(CONTRIBUTORS_THEMES[0].id, "light");
        assert_eq!(ContributorsTheme::default_theme().id, "light");
        let mut ids: Vec<_> = CONTRIBUTORS_THEMES.iter().map(|theme| theme.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CONTRIBUTORS_THEMES.len());
    }

    /// A theme draws exactly the colors written in its entry.
    #[test]
    fn a_theme_draws_its_own_colors() {
        for theme in CONTRIBUTORS_THEMES {
            let palette = theme.palette();
            assert_eq!(palette.background, theme.background);
            assert_eq!(palette.panel_fill, theme.panel_fill);
            assert_eq!(palette.panel_stroke, theme.panel_stroke);
            assert_eq!(palette.panel_highlight, theme.panel_highlight);
            assert_eq!(palette.secondary_text, theme.secondary_text);
            assert_eq!(palette.trend_up, theme.trend_up);
            assert_eq!(palette.trend_down, theme.trend_down);
            assert_eq!(palette.contributor, theme.contributor);
            assert_eq!(palette.text, theme.text);
            assert_eq!(palette.accent, theme.accent);
        }
    }

    #[test]
    fn the_swatches_have_the_seven_names_of_the_params_page() {
        for theme in CONTRIBUTORS_THEMES {
            let names: Vec<_> = theme.colors().iter().map(|(name, _)| *name).collect();
            assert_eq!(
                names,
                [
                    "bg_color",
                    "border_color",
                    "title_color",
                    "color",
                    "line",
                    "point",
                    "area_color"
                ]
            );
        }
    }
}
