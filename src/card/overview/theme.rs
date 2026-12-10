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
        id: "github-light",
        name: "GitHub Light",
        background: "#ffffff",
        panel_fill: "#f6f8fa",
        panel_stroke: "#d0d7de",
        panel_highlight: "rgba(255,255,255,0.6)",
        secondary_text: "#59636e",
        text: "#1f2328",
        accent: "#0969da",
    },
    OverviewTheme {
        id: "gruvbox",
        name: "Gruvbox",
        background: "#282828",
        panel_fill: "#32302f",
        panel_stroke: "#504945",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#b3a38c",
        text: "#ebdbb2",
        accent: "#fabd2f",
    },
    OverviewTheme {
        id: "gruvbox-light",
        name: "Gruvbox Light",
        background: "#fbf1c7",
        panel_fill: "#f2e5bc",
        panel_stroke: "#d5c4a1",
        panel_highlight: "rgba(255,255,255,0.4)",
        secondary_text: "#665c54",
        text: "#3c3836",
        accent: "#af3a03",
    },
    OverviewTheme {
        id: "monokai",
        name: "Monokai",
        background: "#272822",
        panel_fill: "#1e1f1c",
        panel_stroke: "#49483e",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#a8a48c",
        text: "#f8f8f2",
        accent: "#ff4d88",
    },
    OverviewTheme {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        background: "#1e1e2e",
        panel_fill: "#313244",
        panel_stroke: "#45475a",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#a6adc8",
        text: "#cdd6f4",
        accent: "#cba6f7",
    },
    OverviewTheme {
        id: "catppuccin-latte",
        name: "Catppuccin Latte",
        background: "#eff1f5",
        panel_fill: "#e6e9ef",
        panel_stroke: "#ccd0da",
        panel_highlight: "rgba(255,255,255,0.5)",
        secondary_text: "#5c5f77",
        text: "#444760",
        accent: "#8333ea",
    },
    OverviewTheme {
        id: "rose-pine",
        name: "Rosé Pine",
        background: "#191724",
        panel_fill: "#1f1d2e",
        panel_stroke: "#403d52",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#908caa",
        text: "#e0def4",
        accent: "#ebbcba",
    },
    OverviewTheme {
        id: "one-dark",
        name: "One Dark",
        background: "#282c34",
        panel_fill: "#21252b",
        panel_stroke: "#3e4451",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#8f96a3",
        text: "#b4bbc8",
        accent: "#61afef",
    },
    OverviewTheme {
        id: "night-owl",
        name: "Night Owl",
        background: "#011627",
        panel_fill: "#0b2942",
        panel_stroke: "#1d3b53",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#8aa4ba",
        text: "#d6deeb",
        accent: "#82aaff",
    },
    OverviewTheme {
        id: "synthwave-84",
        name: "Synthwave '84",
        background: "#262335",
        panel_fill: "#2a2139",
        panel_stroke: "#495495",
        panel_highlight: "rgba(255,255,255,0.06)",
        secondary_text: "#a7a9d6",
        text: "#f4f1ff",
        accent: "#ff7edb",
    },
    OverviewTheme {
        id: "midnight-ocean",
        name: "Midnight Ocean",
        background: "#0a1929",
        panel_fill: "#0f2740",
        panel_stroke: "#1e4468",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#8fb0cc",
        text: "#e3f2fd",
        accent: "#4dd0e1",
    },
    OverviewTheme {
        id: "ember",
        name: "Ember",
        background: "#1a1210",
        panel_fill: "#261a16",
        panel_stroke: "#4a2f27",
        panel_highlight: "rgba(255,255,255,0.05)",
        secondary_text: "#c0a396",
        text: "#fbe9e0",
        accent: "#ff8a4c",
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
