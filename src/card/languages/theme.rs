//! Themes of the languages card.
//!
//! The languages card has its own list, apart from the graph's
//! ([`crate::card::GRAPH_THEMES`]) and from the other cards'.
//! `/themes?card=languages` serves this list and
//! `theme=` on `/languages` reads it, so adding, changing or removing a theme
//! here touches no other card.
//!
//! The list is the theme list of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (MIT), so a theme name that works there works here. Ids are lowercase with
//! `-` where the original has `_` (`github_dark` is `github-dark`). A theme
//! with a gradient background is left out.
//!
//! To add a language theme, add one entry to [`LANGUAGE_THEMES`]. The first
//! entry is the default. Colors are CSS colors written as text: `#rrggbb`,
//! `rgba(...)` or `transparent`.

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct LanguageTheme {
    /// Value of the `theme` parameter. Lowercase, words joined by `-`.
    pub id: &'static str,
    /// Name shown in the theme picker.
    pub name: &'static str,
    /// The card title.
    pub title: &'static str,
    /// Language names and percentages.
    pub text: &'static str,
    /// Behind the whole card.
    pub background: &'static str,
    pub border: &'static str,
}

/// Names this card used before it took the github-readme-stats list. They
/// still work and point at the theme that replaced them.
const ALIASES: &[(&str, &str)] = &[
    ("light", "default"),
    ("github-dimmed", "github-dark-dimmed"),
    ("tokyo-night", "tokyonight"),
];

pub const LANGUAGE_THEMES: &[LanguageTheme] = &[
    LanguageTheme {
        id: "default",
        name: "Default",
        title: "#2f80ed",
        text: "#434d58",
        background: "#fffefe",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "default-repocard",
        name: "Default Repocard",
        title: "#2f80ed",
        text: "#434d58",
        background: "#fffefe",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "transparent",
        name: "Transparent",
        title: "#006aff",
        text: "#417e87",
        background: "transparent",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "shadow-red",
        name: "Shadow Red",
        title: "#9a0000",
        text: "#444444",
        background: "transparent",
        border: "#4f0000",
    },
    LanguageTheme {
        id: "shadow-green",
        name: "Shadow Green",
        title: "#007a00",
        text: "#444444",
        background: "transparent",
        border: "#003d00",
    },
    LanguageTheme {
        id: "shadow-blue",
        name: "Shadow Blue",
        title: "#00779a",
        text: "#444444",
        background: "transparent",
        border: "#004490",
    },
    LanguageTheme {
        id: "dark",
        name: "Dark",
        title: "#ffffff",
        text: "#9f9f9f",
        background: "#151515",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "radical",
        name: "Radical",
        title: "#fe428e",
        text: "#a9fef7",
        background: "#141321",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "merko",
        name: "Merko",
        title: "#abd200",
        text: "#68b587",
        background: "#0a0f0b",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "gruvbox",
        name: "Gruvbox",
        title: "#fabd2f",
        text: "#8ec07c",
        background: "#282828",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "gruvbox-light",
        name: "Gruvbox Light",
        title: "#b57614",
        text: "#427b58",
        background: "#fbf1c7",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "tokyonight",
        name: "Tokyonight",
        title: "#70a5fd",
        text: "#38bdae",
        background: "#1a1b27",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "onedark",
        name: "Onedark",
        title: "#e4bf7a",
        text: "#df6d74",
        background: "#282c34",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "cobalt",
        name: "Cobalt",
        title: "#e683d9",
        text: "#75eeb2",
        background: "#193549",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "synthwave",
        name: "Synthwave",
        title: "#e2e9ec",
        text: "#e5289e",
        background: "#2b213a",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "highcontrast",
        name: "Highcontrast",
        title: "#e7f216",
        text: "#ffffff",
        background: "#000000",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "dracula",
        name: "Dracula",
        title: "#ff6e96",
        text: "#f8f8f2",
        background: "#282a36",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "prussian",
        name: "Prussian",
        title: "#bddfff",
        text: "#6e93b5",
        background: "#172f45",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "monokai",
        name: "Monokai",
        title: "#eb1f6a",
        text: "#f1f1eb",
        background: "#272822",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "vue",
        name: "Vue",
        title: "#41b883",
        text: "#273849",
        background: "#fffefe",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "vue-dark",
        name: "Vue Dark",
        title: "#41b883",
        text: "#fffefe",
        background: "#273849",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "shades-of-purple",
        name: "Shades Of Purple",
        title: "#fad000",
        text: "#a599e9",
        background: "#2d2b55",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "nightowl",
        name: "Nightowl",
        title: "#c792ea",
        text: "#7fdbca",
        background: "#011627",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "buefy",
        name: "Buefy",
        title: "#7957d5",
        text: "#363636",
        background: "#ffffff",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "blue-green",
        name: "Blue Green",
        title: "#2f97c1",
        text: "#0cf574",
        background: "#040f0f",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "algolia",
        name: "Algolia",
        title: "#00aeff",
        text: "#ffffff",
        background: "#050f2c",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "great-gatsby",
        name: "Great Gatsby",
        title: "#ffa726",
        text: "#ffd95b",
        background: "#000000",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "darcula",
        name: "Darcula",
        title: "#ba5f17",
        text: "#bebebe",
        background: "#242424",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "bear",
        name: "Bear",
        title: "#e03c8a",
        text: "#bcb28d",
        background: "#1f2023",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "solarized-dark",
        name: "Solarized Dark",
        title: "#268bd2",
        text: "#859900",
        background: "#002b36",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "solarized-light",
        name: "Solarized Light",
        title: "#268bd2",
        text: "#859900",
        background: "#fdf6e3",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "chartreuse-dark",
        name: "Chartreuse Dark",
        title: "#7fff00",
        text: "#ffffff",
        background: "#000000",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "nord",
        name: "Nord",
        title: "#81a1c1",
        text: "#d8dee9",
        background: "#2e3440",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "gotham",
        name: "Gotham",
        title: "#2aa889",
        text: "#99d1ce",
        background: "#0c1014",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "material-palenight",
        name: "Material Palenight",
        title: "#c792ea",
        text: "#a6accd",
        background: "#292d3e",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "graywhite",
        name: "Graywhite",
        title: "#24292e",
        text: "#24292e",
        background: "#ffffff",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "vision-friendly-dark",
        name: "Vision Friendly Dark",
        title: "#ffb000",
        text: "#ffffff",
        background: "#000000",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "ayu-mirage",
        name: "Ayu Mirage",
        title: "#f4cd7c",
        text: "#c7c8c2",
        background: "#1f2430",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "midnight-purple",
        name: "Midnight Purple",
        title: "#9745f5",
        text: "#ffffff",
        background: "#000000",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "calm",
        name: "Calm",
        title: "#e07a5f",
        text: "#ebcfb2",
        background: "#373f51",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "flag-india",
        name: "Flag India",
        title: "#ff8f1c",
        text: "#509e2f",
        background: "#ffffff",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "omni",
        name: "Omni",
        title: "#ff79c6",
        text: "#e1e1e6",
        background: "#191622",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "react",
        name: "React",
        title: "#61dafb",
        text: "#ffffff",
        background: "#20232a",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "jolly",
        name: "Jolly",
        title: "#ff64da",
        text: "#ffffff",
        background: "#291b3e",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "maroongold",
        name: "Maroongold",
        title: "#f7ef8a",
        text: "#e0aa3e",
        background: "#260000",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "yeblu",
        name: "Yeblu",
        title: "#ffff00",
        text: "#ffffff",
        background: "#002046",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "blueberry",
        name: "Blueberry",
        title: "#82aaff",
        text: "#27e8a7",
        background: "#242938",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "slateorange",
        name: "Slateorange",
        title: "#faa627",
        text: "#ffffff",
        background: "#36393f",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "kacho-ga",
        name: "Kacho Ga",
        title: "#bf4a3f",
        text: "#d9c8a9",
        background: "#402b23",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "outrun",
        name: "Outrun",
        title: "#ffcc00",
        text: "#8080ff",
        background: "#141439",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "ocean-dark",
        name: "Ocean Dark",
        title: "#8957b2",
        text: "#92d534",
        background: "#151a28",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "city-lights",
        name: "City Lights",
        title: "#5d8cb3",
        text: "#718ca1",
        background: "#1d252c",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "github-dark",
        name: "Github Dark",
        title: "#58a6ff",
        text: "#c3d1d9",
        background: "#0d1117",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "github-dark-dimmed",
        name: "Github Dark Dimmed",
        title: "#539bf5",
        text: "#adbac7",
        background: "#24292f",
        border: "#373e47",
    },
    LanguageTheme {
        id: "discord-old-blurple",
        name: "Discord Old Blurple",
        title: "#7289da",
        text: "#ffffff",
        background: "#2c2f33",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "aura-dark",
        name: "Aura Dark",
        title: "#ff7372",
        text: "#dbdbdb",
        background: "#252334",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "panda",
        name: "Panda",
        title: "rgba(25,249,216,0.60)",
        text: "#ff75b5",
        background: "#31353a",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "noctis-minimus",
        name: "Noctis Minimus",
        title: "#d3b692",
        text: "#c5cdd3",
        background: "#1b2932",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "cobalt2",
        name: "Cobalt2",
        title: "#ffc600",
        text: "#0088ff",
        background: "#193549",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "swift",
        name: "Swift",
        title: "#000000",
        text: "#000000",
        background: "#f7f7f7",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "aura",
        name: "Aura",
        title: "#a277ff",
        text: "#61ffca",
        background: "#15141b",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "apprentice",
        name: "Apprentice",
        title: "#ffffff",
        text: "#bcbcbc",
        background: "#262626",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "moltack",
        name: "Moltack",
        title: "#86092c",
        text: "#574038",
        background: "#f5e1c0",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "codestackr",
        name: "Codestackr",
        title: "#ff652f",
        text: "#ffffff",
        background: "#09131b",
        border: "#0c1a25",
    },
    LanguageTheme {
        id: "rose-pine",
        name: "Rose Pine",
        title: "#9ccfd8",
        text: "#e0def4",
        background: "#191724",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "catppuccin-latte",
        name: "Catppuccin Latte",
        title: "#137980",
        text: "#4c4f69",
        background: "#eff1f5",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        title: "#94e2d5",
        text: "#cdd6f4",
        background: "#1e1e2e",
        border: "#e4e2e2",
    },
    LanguageTheme {
        id: "date-night",
        name: "Date Night",
        title: "#da7885",
        text: "#e1b2a2",
        background: "#170f0c",
        border: "#170f0c",
    },
    LanguageTheme {
        id: "one-dark-pro",
        name: "One Dark Pro",
        title: "#61afef",
        text: "#e5c06e",
        background: "#23272e",
        border: "#3b4048",
    },
    LanguageTheme {
        id: "rose",
        name: "Rose",
        title: "#8d192b",
        text: "#862931",
        background: "#e9d8d4",
        border: "#e9d8d4",
    },
    LanguageTheme {
        id: "holi",
        name: "Holi",
        title: "#5fabee",
        text: "#d6e7ff",
        background: "#030314",
        border: "#85a4c0",
    },
    LanguageTheme {
        id: "neon",
        name: "Neon",
        title: "#00ead3",
        text: "#ff449f",
        background: "#000000",
        border: "#ffffff",
    },
    LanguageTheme {
        id: "blue-navy",
        name: "Blue Navy",
        title: "#82aaff",
        text: "#82aaff",
        background: "#000000",
        border: "#ffffff",
    },
    LanguageTheme {
        id: "calm-pink",
        name: "Calm Pink",
        title: "#e07a5f",
        text: "#edae49",
        background: "#2b2d40",
        border: "#e1bc29",
    },
    LanguageTheme {
        id: "ambient-gradient",
        name: "Ambient Gradient",
        title: "#ffffff",
        text: "#ffffff",
        background: "35,4158d0,c850c0,ffcc70",
        border: "#e4e2e2",
    },
];

impl LanguageTheme {
    /// The first theme in [`LANGUAGE_THEMES`].
    pub const DEFAULT: Self = LANGUAGE_THEMES[0];

    /// Finds a theme by id. Case-insensitive, and `_` or a space count as `-`.
    pub fn parse(value: &str) -> Option<Self> {
        let mut wanted = value.trim().to_ascii_lowercase().replace(['_', ' '], "-");
        if let Some((_, current)) = ALIASES.iter().find(|(old, _)| *old == wanted) {
            wanted = (*current).to_owned();
        }
        LANGUAGE_THEMES
            .iter()
            .find(|theme| theme.id == wanted)
            .copied()
    }

    /// `default, transparent, ...`, for error messages.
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
            ("area_color", self.text),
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
    fn the_list_is_the_github_readme_stats_list() {
        assert_eq!(LANGUAGE_THEMES[0].id, "default");
        assert_eq!(LanguageTheme::parse("shadow_red").unwrap().id, "shadow-red");
        assert_eq!(LanguageTheme::parse("TOKYONIGHT").unwrap().title, "#70a5fd");
        assert!(LANGUAGE_THEMES.len() > 60);
    }

    #[test]
    fn old_names_still_work() {
        assert_eq!(LanguageTheme::parse("light").unwrap().id, "default");
        assert_eq!(
            LanguageTheme::parse(" Tokyo_Night ").unwrap().id,
            "tokyonight"
        );
        assert_eq!(
            LanguageTheme::parse("github-dimmed").unwrap().id,
            "github-dark-dimmed"
        );
        assert!(LanguageTheme::parse("nope").is_none());
    }
}
