//! Themes of the overview card.
//!
//! The overview card has its own list, apart from the graph's
//! ([`crate::card::GRAPH_THEMES`]). `/themes?card=overview` serves this list
//! and `theme=` on `/overview` reads it, so adding, changing or removing a
//! theme here touches no other card.
//!
//! To add an overview theme, add one entry to [`OVERVIEW_THEMES`]. The first entry is the
//! default. Colors are CSS colors written as text: `#rrggbb`, `rgba(...)`,
//! `none` or `transparent`. The series and stripe colors are the same in
//! every theme.

use std::borrow::Cow;

use crate::card::render::{Palette, palette_colors};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct OverviewTheme {
    /// Value of the `theme` parameter.
    pub id: &'static str,
    /// Name shown in the theme picker.
    pub name: &'static str,
    /// Behind the whole card.
    pub background: &'static str,
    /// Fill of each tile.
    pub panel_fill: &'static str,
    pub panel_stroke: &'static str,
    pub panel_highlight: &'static str,
    /// Tile captions.
    pub secondary_text: &'static str,
    /// Values and the repository name.
    pub text: &'static str,
    pub accent: &'static str,
}

impl OverviewTheme {
    /// The seven swatch colors the theme picker shows, named as for the other
    /// repository cards.
    pub fn colors(&self) -> [(&'static str, String); 7] {
        palette_colors(&self.palette())
    }

    /// The theme the card uses when `theme` is not given: the first of the list.
    pub fn default_theme() -> &'static Self {
        &OVERVIEW_THEMES[0]
    }

    pub(crate) fn palette(&self) -> Palette {
        let color = |value: &'static str| Cow::Borrowed(value);
        Palette {
            background: color(self.background),
            panel_fill: color(self.panel_fill),
            panel_stroke: color(self.panel_stroke),
            panel_highlight: color(self.panel_highlight),
            secondary_text: color(self.secondary_text),
            text: color(self.text),
            accent: color(self.accent),
            ..Palette::brand()
        }
    }
}

pub const OVERVIEW_THEMES: &[OverviewTheme] = &[
    OverviewTheme {
        id: "light",
        name: "Light",
        background: "transparent",
        panel_fill: "none",
        panel_stroke: "rgba(0,0,0,0.15)",
        panel_highlight: "rgba(255,255,255,0.3)",
        secondary_text: "#777",
        text: "#24292f",
        accent: "#ec4899",
    },
    OverviewTheme {
        id: "dark",
        name: "Dark",
        background: "#0d1117",
        panel_fill: "#161b22",
        panel_stroke: "#30363d",
        panel_highlight: "rgba(255,255,255,0.08)",
        secondary_text: "#8b949e",
        text: "#e6edf3",
        accent: "#ec4899",
    },
    OverviewTheme {
        id: "github-dimmed",
        name: "GitHub Dimmed",
        background: "#22272e",
        panel_fill: "#2d333b",
        panel_stroke: "#444c56",
        panel_highlight: "rgba(255,255,255,0.06)",
        secondary_text: "#768390",
        text: "#adbac7",
        accent: "#e275ad",
    },
    OverviewTheme {
        id: "dracula",
        name: "Dracula",
        background: "#282a36",
        panel_fill: "#21222c",
        panel_stroke: "#44475a",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#6272a4",
        text: "#f8f8f2",
        accent: "#ff79c6",
    },
    OverviewTheme {
        id: "nord",
        name: "Nord",
        background: "#2e3440",
        panel_fill: "#3b4252",
        panel_stroke: "#4c566a",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#9aa5b8",
        text: "#eceff4",
        accent: "#88c0d0",
    },
    OverviewTheme {
        id: "tokyo-night",
        name: "Tokyo Night",
        background: "#1a1b26",
        panel_fill: "#24283b",
        panel_stroke: "#414868",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#7982a9",
        text: "#c0caf5",
        accent: "#bb9af7",
    },
    OverviewTheme {
        id: "solarized-light",
        name: "Solarized Light",
        background: "#fdf6e3",
        panel_fill: "#eee8d5",
        panel_stroke: "#d6cfb9",
        panel_highlight: "rgba(255,255,255,0.4)",
        secondary_text: "#657b83",
        text: "#586e75",
        accent: "#d33682",
    },
    OverviewTheme {
        id: "aurora",
        name: "Aurora",
        background: "#070d1f",
        panel_fill: "#0f1b3a",
        panel_stroke: "#1f6f8b",
        panel_highlight: "rgba(0,229,255,0.08)",
        secondary_text: "#8fb3d9",
        text: "#f2fbff",
        accent: "#00e5ff",
    },
    OverviewTheme {
        id: "neon-nights",
        name: "Neon Nights",
        background: "#0b0120",
        panel_fill: "#1a0838",
        panel_stroke: "#7a1fd1",
        panel_highlight: "rgba(255,43,214,0.10)",
        secondary_text: "#c4a6f0",
        text: "#fff4ff",
        accent: "#ff3de0",
    },
    OverviewTheme {
        id: "sunset",
        name: "Sunset",
        background: "#1c0b1f",
        panel_fill: "#2f1236",
        panel_stroke: "#c2410c",
        panel_highlight: "rgba(255,179,71,0.10)",
        secondary_text: "#f0b9a0",
        text: "#fff6ee",
        accent: "#ffb02e",
    },
    OverviewTheme {
        id: "emerald",
        name: "Emerald",
        background: "#03130d",
        panel_fill: "#082a1d",
        panel_stroke: "#0f9d6a",
        panel_highlight: "rgba(46,232,154,0.09)",
        secondary_text: "#8fd4b8",
        text: "#effff8",
        accent: "#2ee89a",
    },
    OverviewTheme {
        id: "ultraviolet",
        name: "Ultraviolet",
        background: "#10062a",
        panel_fill: "#1d0f4a",
        panel_stroke: "#6d4aff",
        panel_highlight: "rgba(167,139,250,0.12)",
        secondary_text: "#bba9f5",
        text: "#f6f2ff",
        accent: "#b794ff",
    },
    OverviewTheme {
        id: "cyber-lime",
        name: "Cyber Lime",
        background: "#050505",
        panel_fill: "#121212",
        panel_stroke: "#4d5f00",
        panel_highlight: "rgba(198,255,26,0.07)",
        secondary_text: "#a8b08a",
        text: "#fbfff0",
        accent: "#c6ff1a",
    },
    OverviewTheme {
        id: "crimson",
        name: "Crimson",
        background: "#140508",
        panel_fill: "#260b12",
        panel_stroke: "#b3122f",
        panel_highlight: "rgba(255,59,92,0.09)",
        secondary_text: "#e0a3ae",
        text: "#fff3f5",
        accent: "#ff4d6d",
    },
    OverviewTheme {
        id: "gold-rush",
        name: "Gold Rush",
        background: "#0b0903",
        panel_fill: "#1b1606",
        panel_stroke: "#a67c00",
        panel_highlight: "rgba(255,200,61,0.09)",
        secondary_text: "#d4c28a",
        text: "#fffbea",
        accent: "#ffc83d",
    },
    OverviewTheme {
        id: "bubblegum",
        name: "Bubblegum",
        background: "#ffe9f4",
        panel_fill: "#ffffff",
        panel_stroke: "#ff9acb",
        panel_highlight: "rgba(255,255,255,0.7)",
        secondary_text: "#7a3560",
        text: "#3a0a28",
        accent: "#c4006e",
    },
    OverviewTheme {
        id: "mint-fresh",
        name: "Mint Fresh",
        background: "#dcfbee",
        panel_fill: "#ffffff",
        panel_stroke: "#5fd9a8",
        panel_highlight: "rgba(255,255,255,0.7)",
        secondary_text: "#2d6b57",
        text: "#052e22",
        accent: "#007a5a",
    },
    OverviewTheme {
        id: "sky-pop",
        name: "Sky Pop",
        background: "#dff0ff",
        panel_fill: "#ffffff",
        panel_stroke: "#6db7ff",
        panel_highlight: "rgba(255,255,255,0.7)",
        secondary_text: "#3c5f86",
        text: "#07213f",
        accent: "#0057e6",
    },
    OverviewTheme {
        id: "citrus",
        name: "Citrus",
        background: "#fff4d6",
        panel_fill: "#ffffff",
        panel_stroke: "#ffb627",
        panel_highlight: "rgba(255,255,255,0.7)",
        secondary_text: "#7a5a12",
        text: "#2b1c00",
        accent: "#b84a00",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_the_default_comes_first() {
        assert_eq!(OVERVIEW_THEMES[0].id, "light");
        assert_eq!(OverviewTheme::default_theme().id, "light");
        let mut ids: Vec<_> = OVERVIEW_THEMES.iter().map(|theme| theme.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), OVERVIEW_THEMES.len());
    }

    /// A theme draws exactly the colors written in its entry.
    #[test]
    fn a_theme_draws_its_own_colors() {
        for theme in OVERVIEW_THEMES {
            let palette = theme.palette();
            assert_eq!(palette.background, theme.background);
            assert_eq!(palette.panel_fill, theme.panel_fill);
            assert_eq!(palette.panel_stroke, theme.panel_stroke);
            assert_eq!(palette.panel_highlight, theme.panel_highlight);
            assert_eq!(palette.secondary_text, theme.secondary_text);
            assert_eq!(palette.text, theme.text);
            assert_eq!(palette.accent, theme.accent);
        }
    }

    #[test]
    fn the_swatches_have_the_seven_names_of_the_params_page() {
        for theme in OVERVIEW_THEMES {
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
