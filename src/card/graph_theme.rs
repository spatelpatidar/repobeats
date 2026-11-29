//! Themes of the contribution graph card.
//!
//! This is the graph's own list. The repository cards (activity, languages,
//! contributors, overview) keep a list of their own, [`super::CardTheme`], and
//! `/themes?card=graph` serves this one.
//!
//! Until a repository card has its own copy of a theme, it also offers every
//! theme here that its own list lacks, so a theme added here shows up on all
//! cards at once and no card's code has to change. A theme with the same id in
//! both lists keeps the repository card's own colors. Once a card gets its own
//! list, turn the sharing off for it in [`super::CardKind::shares_graph_themes`].
//! Cards derive their panels, muted text and series colors from `background`,
//! `text`, `title` and `line`, so those four must be `#rgb` or `#rrggbb`
//! (`background` may also be `transparent`).
//!
//! To add a graph theme, add one entry to [`GRAPH_THEMES`]. The `theme`
//! parameter, its error message, the `/themes?card=graph` response and the
//! theme picker on the graph page all read that list. The first entry is the
//! default.
//!
//! Colors are CSS colors written as text: `#rrggbb`, `rgba(...)` or `transparent`.

use super::colors::{ColorScheme, Rgb};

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
    fn parse_is_forgiving_about_case_and_separators() {
        assert_eq!(
            GraphTheme::parse(" Tokyo_Night ").unwrap().id,
            "tokyo-night"
        );
        assert!(GraphTheme::parse("neon").is_none());
    }
}
