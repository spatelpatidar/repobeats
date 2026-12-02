//! Themes of the contribution graph card.
//!
//! This is the graph's own list. The repository cards (activity, languages,
//! contributors, overview) keep a list of their own, [`crate::card::CardTheme`], and
//! `/themes?card=graph` serves this one.
//!
//! Until a repository card has its own copy of a theme, it also offers every
//! theme here that its own list lacks, so a theme added here shows up on all
//! cards at once and no card's code has to change. A theme with the same id in
//! both lists keeps the repository card's own colors. Once a card gets its own
//! list, turn the sharing off for it in [`crate::card::CardKind::shares_graph_themes`].
//! Cards derive their panels, muted text and series colors from `background`,
//! `text`, `title` and `line`, so those four must be `#rgb` or `#rrggbb`
//! (`background` may also be `transparent`).
//!
//! The list also holds the themes of
//! [github-readme-activity-graph](https://github.com/Ashutosh00710/github-readme-activity-graph)
//! (MIT), so a theme name that works there works here.
//!
//! To add a graph theme, add one entry to [`GRAPH_THEMES`]. The `theme`
//! parameter, its error message, the `/themes?card=graph` response and the
//! theme picker on the graph page all read that list. The first entry is the
//! default.
//!
//! Colors are CSS colors written as text: `#rrggbb`, `rgba(...)` or `transparent`.

use crate::card::colors::{ColorScheme, Rgb};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct GraphTheme {
    /// Value of the `theme` parameter. Lowercase, words joined by `-`.
    pub id: &'static str,
    /// Name shown in the theme picker.
    pub name: &'static str,
    pub background: &'static str,
    pub border: &'static str,
    /// Axis labels, grid lines and the summary row.
    pub text: &'static str,
    pub title: &'static str,
    pub line: &'static str,
    pub point: &'static str,
    pub area: &'static str,
}

pub const GRAPH_THEMES: &[GraphTheme] = &[
    GraphTheme {
        id: "light",
        name: "Light",
        background: "transparent",
        border: "rgba(0,0,0,0.15)",
        text: "#24292f",
        title: "#ec4899",
        line: "#406CC4",
        point: "#ec4899",
        area: "#406CC4",
    },
    GraphTheme {
        id: "dark",
        name: "Dark",
        background: "#0d1117",
        border: "#30363d",
        text: "#e6edf3",
        title: "#ec4899",
        line: "#406CC4",
        point: "#ec4899",
        area: "#406CC4",
    },
    GraphTheme {
        id: "github-dimmed",
        name: "GitHub Dimmed",
        background: "#22272e",
        border: "#444c56",
        text: "#adbac7",
        title: "#e275ad",
        line: "#406CC4",
        point: "#e275ad",
        area: "#406CC4",
    },
    GraphTheme {
        id: "dracula",
        name: "Dracula",
        background: "#282a36",
        border: "#44475a",
        text: "#f8f8f2",
        title: "#ff79c6",
        line: "#406CC4",
        point: "#ff79c6",
        area: "#406CC4",
    },
    GraphTheme {
        id: "nord",
        name: "Nord",
        background: "#2e3440",
        border: "#4c566a",
        text: "#eceff4",
        title: "#88c0d0",
        line: "#406CC4",
        point: "#88c0d0",
        area: "#406CC4",
    },
    GraphTheme {
        id: "tokyo-night",
        name: "Tokyo Night",
        background: "#1a1b26",
        border: "#414868",
        text: "#c0caf5",
        title: "#bb9af7",
        line: "#406CC4",
        point: "#bb9af7",
        area: "#406CC4",
    },
    GraphTheme {
        id: "solarized-light",
        name: "Solarized Light",
        background: "#fdf6e3",
        border: "#d6cfb9",
        text: "#586e75",
        title: "#d33682",
        line: "#406CC4",
        point: "#d33682",
        area: "#406CC4",
    },
    // From github-readme-activity-graph (MIT, see THIRD_PARTY_NOTICES.md). The ones
    // it shares by name with the themes above (dracula, nord, tokyo-night) are not
    // repeated, so those keep the colors they always had.
    GraphTheme {
        id: "github",
        name: "GitHub",
        background: "#293036",
        border: "#ffffff",
        text: "#ffffff",
        title: "#ffffff",
        line: "#9ecbff",
        point: "#f97583",
        area: "#9ecbff",
    },
    GraphTheme {
        id: "github-light",
        name: "GitHub Light",
        background: "#ffffff",
        border: "#ffffff",
        text: "#000000",
        title: "#000000",
        line: "#9be9a8",
        point: "#40c463",
        area: "#9be9a8",
    },
    GraphTheme {
        id: "github-compact",
        name: "GitHub Compact",
        background: "transparent",
        border: "#8b949e",
        text: "#8b949e",
        title: "#8b949e",
        line: "#26a641",
        point: "#8b949e",
        area: "#26a641",
    },
    GraphTheme {
        id: "github-dark",
        name: "GitHub Dark",
        background: "#0d1117",
        border: "#ffffff",
        text: "#58a6ff",
        title: "#58a6ff",
        line: "#1f6feb",
        point: "#58a6ff",
        area: "#1f6feb",
    },
    GraphTheme {
        id: "github-dark-dimmed",
        name: "GitHub Dark Dimmed",
        background: "#24292f",
        border: "#444c56",
        text: "#adbac7",
        title: "#539bf5",
        line: "#adbac7",
        point: "#539bf5",
        area: "#adbac7",
    },
    GraphTheme {
        id: "gruvbox",
        name: "Gruvbox",
        background: "#504945",
        border: "#ffffff",
        text: "#d4be98",
        title: "#d4be98",
        line: "#d8a657",
        point: "#e78a4e",
        area: "#d8a657",
    },
    GraphTheme {
        id: "gotham",
        name: "Gotham",
        background: "#0c1014",
        border: "#2aa889",
        text: "#2aa889",
        title: "#2aa889",
        line: "#599cab",
        point: "#99d1ce",
        area: "#2aa889",
    },
    GraphTheme {
        id: "rogue",
        name: "Rogue",
        background: "#172030",
        border: "#ffffff",
        text: "#a3b09a",
        title: "#a3b09a",
        line: "#b18bb1",
        point: "#c6797e",
        area: "#b18bb1",
    },
    GraphTheme {
        id: "xcode",
        name: "Xcode",
        background: "#202124",
        border: "#ffffff",
        text: "#fcfcfa",
        title: "#fcfcfa",
        line: "#c4e3ff",
        point: "#ff8070",
        area: "#c4e3ff",
    },
    GraphTheme {
        id: "radical",
        name: "Radical",
        background: "#141321",
        border: "#ffffff",
        text: "#a9fef7",
        title: "#a9fef7",
        line: "#fe428e",
        point: "#f8d847",
        area: "#fe428e",
    },
    GraphTheme {
        id: "coral",
        name: "Coral",
        background: "#9a3838",
        border: "#ffffff",
        text: "#f9fae9",
        title: "#f9fae9",
        line: "#f4e23d",
        point: "#f4e7e7",
        area: "#f4e23d",
    },
    GraphTheme {
        id: "react",
        name: "React",
        background: "#282c34",
        border: "#ffffff",
        text: "#ffffff",
        title: "#ffffff",
        line: "#61dafb",
        point: "#61dafb",
        area: "#61dafb",
    },
    GraphTheme {
        id: "react-dark",
        name: "React Dark",
        background: "#0d1117",
        border: "#ffffff",
        text: "#5bcdec",
        title: "#5bcdec",
        line: "#5bcdec",
        point: "#ffffff",
        area: "#5bcdec",
    },
    GraphTheme {
        id: "lucent",
        name: "Lucent",
        background: "#cccccc",
        border: "#000000",
        text: "#000000",
        title: "#000000",
        line: "#ffd369",
        point: "#faf3e0",
        area: "#ffd369",
    },
    GraphTheme {
        id: "chartreuse-dark",
        name: "Chartreuse Dark",
        background: "#000000",
        border: "#000000",
        text: "#7ffe00",
        title: "#7ffe00",
        line: "#00adfe",
        point: "#7ffe00",
        area: "#00adfe",
    },
    GraphTheme {
        id: "minimal",
        name: "Minimal",
        background: "#ffffff",
        border: "#ffffff",
        text: "#000000",
        title: "#000000",
        line: "#d3e6fa",
        point: "#3f99ed",
        area: "#d3e6fa",
    },
    GraphTheme {
        id: "material-palenight",
        name: "Material Palenight",
        background: "#292d3e",
        border: "#ffffff",
        text: "#a6accd",
        title: "#a6accd",
        line: "#c792ea",
        point: "#89ddff",
        area: "#c792ea",
    },
    GraphTheme {
        id: "green",
        name: "Green",
        background: "#dad7cd",
        border: "#ffffff",
        text: "#3a5a40",
        title: "#3a5a40",
        line: "#588157",
        point: "#344e41",
        area: "#588157",
    },
    GraphTheme {
        id: "noctis-minimus",
        name: "Noctis Minimus",
        background: "#1b2932",
        border: "#ffffff",
        text: "#d3b692",
        title: "#d3b692",
        line: "#72b7c0",
        point: "#c5cdd3",
        area: "#72b7c0",
    },
    GraphTheme {
        id: "one-dark",
        name: "One Dark",
        background: "#282c34",
        border: "#ffffff",
        text: "#abb2bf",
        title: "#abb2bf",
        line: "#e5c17c",
        point: "#e06c75",
        area: "#e5c17c",
    },
    GraphTheme {
        id: "monokai",
        name: "Monokai",
        background: "#2d2a2e",
        border: "#ffffff",
        text: "#fcfcfa",
        title: "#fcfcfa",
        line: "#ff6188",
        point: "#ffd866",
        area: "#ff6188",
    },
    GraphTheme {
        id: "elegant",
        name: "Elegant",
        background: "#161e2d",
        border: "#161e2d",
        text: "#d8d5d5",
        title: "#d8d5d5",
        line: "#fb8500",
        point: "#42002b",
        area: "#006699",
    },
    GraphTheme {
        id: "aqua",
        name: "Aqua",
        background: "#52b69a",
        border: "#161e2d",
        text: "#187177",
        title: "#187177",
        line: "#226d64",
        point: "#156f69",
        area: "#226d64",
    },
    GraphTheme {
        id: "synthwave-84",
        name: "Synthwave 84",
        background: "#2c223b",
        border: "#251e30",
        text: "#ff3ca2",
        title: "#ff3ca2",
        line: "#f7f645",
        point: "#22e5f4",
        area: "#3a2442",
    },
    GraphTheme {
        id: "merko",
        name: "Merko",
        background: "#0a0f0b",
        border: "#ffffff",
        text: "#f6f8fa",
        title: "#f6f8fa",
        line: "#abd200",
        point: "#f6f8fa",
        area: "#abd200",
    },
    GraphTheme {
        id: "vue",
        name: "Vue",
        background: "#2c3e50",
        border: "#ffffff",
        text: "#41b883",
        title: "#41b883",
        line: "#41b883",
        point: "#f6f8fa",
        area: "#41b883",
    },
    GraphTheme {
        id: "tokyo-day",
        name: "Tokyo Day",
        background: "#e5e8d8",
        border: "#ffffff",
        text: "#8f5a02",
        title: "#8f5a02",
        line: "#8f5a02",
        point: "#562e49",
        area: "#8f5a02",
    },
    GraphTheme {
        id: "high-contrast",
        name: "High Contrast",
        background: "#000000",
        border: "#ffffff",
        text: "#e7e7e7",
        title: "#e7e7e7",
        line: "#e7e7e7",
        point: "#e7e7e7",
        area: "#e7e7e7",
    },
    GraphTheme {
        id: "cobalt",
        name: "Cobalt",
        background: "#193549",
        border: "#ffffff",
        text: "#d19a66",
        title: "#d19a66",
        line: "#d19a66",
        point: "#e7e7e7",
        area: "#d19a66",
    },
    GraphTheme {
        id: "material",
        name: "Material",
        background: "#263238",
        border: "#ffffff",
        text: "#80cbc4",
        title: "#80cbc4",
        line: "#80cbc4",
        point: "#ffab91",
        area: "#80cbc4",
    },
    GraphTheme {
        id: "nightowl",
        name: "Nightowl",
        background: "#011627",
        border: "#ffffff",
        text: "#c792ea",
        title: "#c792ea",
        line: "#c792ea",
        point: "#ffeb95",
        area: "#c792ea",
    },
    GraphTheme {
        id: "modern-lilac",
        name: "Modern Lilac",
        background: "#0a0e12",
        border: "#1c1e26",
        text: "#5d417a",
        title: "#5d417a",
        line: "#5d417a",
        point: "#fab795",
        area: "#5d417a",
    },
    GraphTheme {
        id: "arctic",
        name: "Arctic",
        background: "#03203c",
        border: "#ffffff",
        text: "#5da3fa",
        title: "#5da3fa",
        line: "#5da3fa",
        point: "#2827cc",
        area: "#51e1ed",
    },
    GraphTheme {
        id: "espresso",
        name: "Espresso",
        background: "#2b1d14",
        border: "#ffffff",
        text: "#e8c39e",
        title: "#e8c39e",
        line: "#c68958",
        point: "#e8c39e",
        area: "#c68958",
    },
];

impl GraphTheme {
    /// The first theme in [`GRAPH_THEMES`].
    pub const DEFAULT: Self = GRAPH_THEMES[0];

    /// Finds a theme by id. Case-insensitive, and `_` or a space count as `-`.
    pub fn parse(value: &str) -> Option<Self> {
        let wanted = value.trim().to_ascii_lowercase().replace(['_', ' '], "-");
        GRAPH_THEMES
            .iter()
            .find(|theme| theme.id == wanted)
            .copied()
    }

    /// `light, dark, ...`, for error messages.
    pub fn id_list() -> String {
        GRAPH_THEMES
            .iter()
            .map(|theme| theme.id)
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The theme as a color list for the repository cards: background, text,
    /// `title` as the main color and `line` as the second. `None` when one of
    /// those is not a hex color, and the card then keeps its default theme.
    pub fn scheme(&self) -> Option<ColorScheme> {
        Some(ColorScheme {
            background: Rgb::parse(self.background),
            primary: Rgb::parse(self.title)?,
            secondary: Rgb::parse(self.line)?,
            text: Rgb::parse(self.text)?,
            tertiary: None,
        })
    }

    /// The colors as `(parameter name, color)` pairs, named like the graph's
    /// color parameters, for the params page.
    pub fn colors(&self) -> [(&'static str, &'static str); 7] {
        [
            ("bg_color", self.background),
            ("border_color", self.border),
            ("title_color", self.title),
            ("color", self.text),
            ("line", self.line),
            ("point", self.point),
            ("area_color", self.area),
        ]
    }
}

impl Default for GraphTheme {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_parse_back() {
        for (index, theme) in GRAPH_THEMES.iter().enumerate() {
            assert_eq!(GraphTheme::parse(theme.id), Some(*theme));
            assert!(
                GRAPH_THEMES[..index]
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
    fn every_theme_can_be_used_by_the_repository_cards() {
        for theme in GRAPH_THEMES {
            assert!(theme.scheme().is_some(), "{} needs hex colors", theme.id);
        }
    }

    #[test]
    fn the_github_readme_activity_graph_themes_are_there() {
        assert!(GRAPH_THEMES.len() >= 40);
        for id in [
            "github-dark",
            "radical",
            "gruvbox",
            "synthwave-84",
            "espresso",
            "tokyo-day",
        ] {
            assert!(GraphTheme::parse(id).is_some(), "{id}");
        }
        // The first entry stays the default, and the older themes keep their colors.
        assert_eq!(GRAPH_THEMES[0].id, "light");
        assert_eq!(GraphTheme::parse("dracula").unwrap().background, "#282a36");
        assert_eq!(
            GraphTheme::parse("github-compact").unwrap().background,
            "transparent"
        );
    }

    #[test]
    fn parse_is_forgiving_about_case_and_separators() {
        assert_eq!(
            GraphTheme::parse(" Tokyo_Night ").unwrap().id,
            "tokyo-night"
        );
        assert!(GraphTheme::parse("neon").is_none());
    }
}
