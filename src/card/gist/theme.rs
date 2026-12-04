//! Themes of the gist card.
//!
//! The gist card keeps its themes in this file, apart from the stats card's, the
//! graph's, the streak card's and the other cards'. `/themes?card=gist` serves
//! this list and `theme=` on `/gist` reads it, so adding, changing or removing a
//! theme here touches no other card.
//!
//! The list is the theme list of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (MIT, see `THIRD_PARTY_NOTICES.md`), so a theme name that works there works
//! here. The colors have the same roles as there. Ids are lowercase with `-`
//! where the original has `_` (`tokyonight`, `github-dark`, `rose-pine`).
//!
//! As in github-readme-stats the default theme of the gist card is `default`
//! (the repository pin card defaults to `default-repocard`, a grey-icon copy).
//!
//! To add a gist theme, add one entry to [`GIST_THEMES`]. Colors are CSS colors
//! written as text: `#rrggbb`, `rgba(...)` or `transparent`. `background` may
//! also be a gradient written as `angle,rrggbb,rrggbb,...` (for example
//! `35,4158d0,c850c0,ffcc70`).

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct GistTheme {
    /// Value of the `theme` parameter. Lowercase, words joined by `-`.
    pub id: &'static str,
    /// Name shown in the theme picker.
    pub name: &'static str,
    /// The repository name.
    pub title: &'static str,
    /// The icons: the one before the name, stars and forks.
    pub icon: &'static str,
    /// The description, the language name, stars and forks.
    pub text: &'static str,
    /// A CSS color, or a gradient `angle,hex,hex,...`.
    pub background: &'static str,
    pub border: &'static str,
}

pub const GIST_THEMES: &[GistTheme] = &[
    GistTheme {
        id: "default",
        name: "Default",
        title: "#2f80ed",
        icon: "#4c71f2",
        text: "#434d58",
        background: "#fffefe",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "default-repocard",
        name: "Default Repocard",
        title: "#2f80ed",
        icon: "#586069",
        text: "#434d58",
        background: "#fffefe",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "transparent",
        name: "Transparent",
        title: "#006aff",
        icon: "#0579c3",
        text: "#417e87",
        background: "transparent",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "shadow-red",
        name: "Shadow Red",
        title: "#9a0000",
        icon: "#4f0000",
        text: "#444444",
        background: "transparent",
        border: "#4f0000",
    },
    GistTheme {
        id: "shadow-green",
        name: "Shadow Green",
        title: "#007a00",
        icon: "#003d00",
        text: "#444444",
        background: "transparent",
        border: "#003d00",
    },
    GistTheme {
        id: "shadow-blue",
        name: "Shadow Blue",
        title: "#00779a",
        icon: "#004450",
        text: "#444444",
        background: "transparent",
        border: "#004490",
    },
    GistTheme {
        id: "dark",
        name: "Dark",
        title: "#ffffff",
        icon: "#79ff97",
        text: "#9f9f9f",
        background: "#151515",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "radical",
        name: "Radical",
        title: "#fe428e",
        icon: "#f8d847",
        text: "#a9fef7",
        background: "#141321",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "merko",
        name: "Merko",
        title: "#abd200",
        icon: "#b7d364",
        text: "#68b587",
        background: "#0a0f0b",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "gruvbox",
        name: "Gruvbox",
        title: "#fabd2f",
        icon: "#fe8019",
        text: "#8ec07c",
        background: "#282828",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "gruvbox-light",
        name: "Gruvbox Light",
        title: "#b57614",
        icon: "#af3a03",
        text: "#427b58",
        background: "#fbf1c7",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "tokyonight",
        name: "Tokyonight",
        title: "#70a5fd",
        icon: "#bf91f3",
        text: "#38bdae",
        background: "#1a1b27",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "onedark",
        name: "Onedark",
        title: "#e4bf7a",
        icon: "#8eb573",
        text: "#df6d74",
        background: "#282c34",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "cobalt",
        name: "Cobalt",
        title: "#e683d9",
        icon: "#0480ef",
        text: "#75eeb2",
        background: "#193549",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "synthwave",
        name: "Synthwave",
        title: "#e2e9ec",
        icon: "#ef8539",
        text: "#e5289e",
        background: "#2b213a",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "highcontrast",
        name: "Highcontrast",
        title: "#e7f216",
        icon: "#00ffff",
        text: "#ffffff",
        background: "#000000",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "dracula",
        name: "Dracula",
        title: "#ff6e96",
        icon: "#79dafa",
        text: "#f8f8f2",
        background: "#282a36",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "prussian",
        name: "Prussian",
        title: "#bddfff",
        icon: "#38a0ff",
        text: "#6e93b5",
        background: "#172f45",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "monokai",
        name: "Monokai",
        title: "#eb1f6a",
        icon: "#e28905",
        text: "#f1f1eb",
        background: "#272822",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "vue",
        name: "Vue",
        title: "#41b883",
        icon: "#41b883",
        text: "#273849",
        background: "#fffefe",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "vue-dark",
        name: "Vue Dark",
        title: "#41b883",
        icon: "#41b883",
        text: "#fffefe",
        background: "#273849",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "shades-of-purple",
        name: "Shades Of Purple",
        title: "#fad000",
        icon: "#b362ff",
        text: "#a599e9",
        background: "#2d2b55",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "nightowl",
        name: "Nightowl",
        title: "#c792ea",
        icon: "#ffeb95",
        text: "#7fdbca",
        background: "#011627",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "buefy",
        name: "Buefy",
        title: "#7957d5",
        icon: "#ff3860",
        text: "#363636",
        background: "#ffffff",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "blue-green",
        name: "Blue Green",
        title: "#2f97c1",
        icon: "#f5b700",
        text: "#0cf574",
        background: "#040f0f",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "algolia",
        name: "Algolia",
        title: "#00aeff",
        icon: "#2dde98",
        text: "#ffffff",
        background: "#050f2c",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "great-gatsby",
        name: "Great Gatsby",
        title: "#ffa726",
        icon: "#ffb74d",
        text: "#ffd95b",
        background: "#000000",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "darcula",
        name: "Darcula",
        title: "#ba5f17",
        icon: "#84628f",
        text: "#bebebe",
        background: "#242424",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "bear",
        name: "Bear",
        title: "#e03c8a",
        icon: "#00aeff",
        text: "#bcb28d",
        background: "#1f2023",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "solarized-dark",
        name: "Solarized Dark",
        title: "#268bd2",
        icon: "#b58900",
        text: "#859900",
        background: "#002b36",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "solarized-light",
        name: "Solarized Light",
        title: "#268bd2",
        icon: "#b58900",
        text: "#859900",
        background: "#fdf6e3",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "chartreuse-dark",
        name: "Chartreuse Dark",
        title: "#7fff00",
        icon: "#00aeff",
        text: "#ffffff",
        background: "#000000",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "nord",
        name: "Nord",
        title: "#81a1c1",
        icon: "#88c0d0",
        text: "#d8dee9",
        background: "#2e3440",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "gotham",
        name: "Gotham",
        title: "#2aa889",
        icon: "#599cab",
        text: "#99d1ce",
        background: "#0c1014",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "material-palenight",
        name: "Material Palenight",
        title: "#c792ea",
        icon: "#89ddff",
        text: "#a6accd",
        background: "#292d3e",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "graywhite",
        name: "Graywhite",
        title: "#24292e",
        icon: "#24292e",
        text: "#24292e",
        background: "#ffffff",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "vision-friendly-dark",
        name: "Vision Friendly Dark",
        title: "#ffb000",
        icon: "#785ef0",
        text: "#ffffff",
        background: "#000000",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "ayu-mirage",
        name: "Ayu Mirage",
        title: "#f4cd7c",
        icon: "#73d0ff",
        text: "#c7c8c2",
        background: "#1f2430",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "midnight-purple",
        name: "Midnight Purple",
        title: "#9745f5",
        icon: "#9f4bff",
        text: "#ffffff",
        background: "#000000",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "calm",
        name: "Calm",
        title: "#e07a5f",
        icon: "#edae49",
        text: "#ebcfb2",
        background: "#373f51",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "flag-india",
        name: "Flag India",
        title: "#ff8f1c",
        icon: "#250e62",
        text: "#509e2f",
        background: "#ffffff",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "omni",
        name: "Omni",
        title: "#ff79c6",
        icon: "#e7de79",
        text: "#e1e1e6",
        background: "#191622",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "react",
        name: "React",
        title: "#61dafb",
        icon: "#61dafb",
        text: "#ffffff",
        background: "#20232a",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "jolly",
        name: "Jolly",
        title: "#ff64da",
        icon: "#a960ff",
        text: "#ffffff",
        background: "#291b3e",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "maroongold",
        name: "Maroongold",
        title: "#f7ef8a",
        icon: "#f7ef8a",
        text: "#e0aa3e",
        background: "#260000",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "yeblu",
        name: "Yeblu",
        title: "#ffff00",
        icon: "#ffff00",
        text: "#ffffff",
        background: "#002046",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "blueberry",
        name: "Blueberry",
        title: "#82aaff",
        icon: "#89ddff",
        text: "#27e8a7",
        background: "#242938",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "slateorange",
        name: "Slateorange",
        title: "#faa627",
        icon: "#faa627",
        text: "#ffffff",
        background: "#36393f",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "kacho-ga",
        name: "Kacho Ga",
        title: "#bf4a3f",
        icon: "#a64833",
        text: "#d9c8a9",
        background: "#402b23",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "outrun",
        name: "Outrun",
        title: "#ffcc00",
        icon: "#ff1aff",
        text: "#8080ff",
        background: "#141439",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "ocean-dark",
        name: "Ocean Dark",
        title: "#8957b2",
        icon: "#ffffff",
        text: "#92d534",
        background: "#151a28",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "city-lights",
        name: "City Lights",
        title: "#5d8cb3",
        icon: "#4798ff",
        text: "#718ca1",
        background: "#1d252c",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "github-dark",
        name: "Github Dark",
        title: "#58a6ff",
        icon: "#1f6feb",
        text: "#c3d1d9",
        background: "#0d1117",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "github-dark-dimmed",
        name: "Github Dark Dimmed",
        title: "#539bf5",
        icon: "#539bf5",
        text: "#adbac7",
        background: "#24292f",
        border: "#373e47",
    },
    GistTheme {
        id: "discord-old-blurple",
        name: "Discord Old Blurple",
        title: "#7289da",
        icon: "#7289da",
        text: "#ffffff",
        background: "#2c2f33",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "aura-dark",
        name: "Aura Dark",
        title: "#ff7372",
        icon: "#6cffd0",
        text: "#dbdbdb",
        background: "#252334",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "panda",
        name: "Panda",
        title: "rgba(25,249,216,0.60)",
        icon: "rgba(25,249,216,0.60)",
        text: "#ff75b5",
        background: "#31353a",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "noctis-minimus",
        name: "Noctis Minimus",
        title: "#d3b692",
        icon: "#72b7c0",
        text: "#c5cdd3",
        background: "#1b2932",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "cobalt2",
        name: "Cobalt2",
        title: "#ffc600",
        icon: "#ffffff",
        text: "#0088ff",
        background: "#193549",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "swift",
        name: "Swift",
        title: "#000000",
        icon: "#f05237",
        text: "#000000",
        background: "#f7f7f7",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "aura",
        name: "Aura",
        title: "#a277ff",
        icon: "#ffca85",
        text: "#61ffca",
        background: "#15141b",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "apprentice",
        name: "Apprentice",
        title: "#ffffff",
        icon: "#ffffaf",
        text: "#bcbcbc",
        background: "#262626",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "moltack",
        name: "Moltack",
        title: "#86092c",
        icon: "#86092c",
        text: "#574038",
        background: "#f5e1c0",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "codestackr",
        name: "codeSTACKr",
        title: "#ff652f",
        icon: "#ffe400",
        text: "#ffffff",
        background: "#09131b",
        border: "#0c1a25",
    },
    GistTheme {
        id: "rose-pine",
        name: "Rose Pine",
        title: "#9ccfd8",
        icon: "#ebbcba",
        text: "#e0def4",
        background: "#191724",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "catppuccin-latte",
        name: "Catppuccin Latte",
        title: "#137980",
        icon: "#8839ef",
        text: "#4c4f69",
        background: "#eff1f5",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        title: "#94e2d5",
        icon: "#cba6f7",
        text: "#cdd6f4",
        background: "#1e1e2e",
        border: "#e4e2e2",
    },
    GistTheme {
        id: "date-night",
        name: "Date Night",
        title: "#da7885",
        icon: "#bb8470",
        text: "#e1b2a2",
        background: "#170f0c",
        border: "#170f0c",
    },
    GistTheme {
        id: "one-dark-pro",
        name: "One Dark Pro",
        title: "#61afef",
        icon: "#c678dd",
        text: "#e5c06e",
        background: "#23272e",
        border: "#3b4048",
    },
    GistTheme {
        id: "rose",
        name: "Rose",
        title: "#8d192b",
        icon: "#b71f36",
        text: "#862931",
        background: "#e9d8d4",
        border: "#e9d8d4",
    },
    GistTheme {
        id: "holi",
        name: "Holi",
        title: "#5fabee",
        icon: "#5fabee",
        text: "#d6e7ff",
        background: "#030314",
        border: "#85a4c0",
    },
    GistTheme {
        id: "neon",
        name: "Neon",
        title: "#00ead3",
        icon: "#00ead3",
        text: "#ff449f",
        background: "#000000",
        border: "#ffffff",
    },
    GistTheme {
        id: "blue-navy",
        name: "Blue Navy",
        title: "#82aaff",
        icon: "#82aaff",
        text: "#82aaff",
        background: "#000000",
        border: "#ffffff",
    },
    GistTheme {
        id: "calm-pink",
        name: "Calm Pink",
        title: "#e07a5f",
        icon: "#ebcfb2",
        text: "#edae49",
        background: "#2b2d40",
        border: "#e1bc29",
    },
    GistTheme {
        id: "ambient-gradient",
        name: "Ambient Gradient",
        title: "#ffffff",
        icon: "#ffffff",
        text: "#ffffff",
        background: "35,4158d0,c850c0,ffcc70",
        border: "#e4e2e2",
    },
];

impl GistTheme {
    /// `default`, the theme github-readme-stats uses for the gist card.
    pub const DEFAULT: Self = GIST_THEMES[0];

    /// Finds a theme by id. Case-insensitive, and `_` or a space count as `-`.
    ///
    /// `light` is not a theme of github-readme-stats, but it is the default
    /// `theme` of the Action, so it reads as `default`: `card: gist` without a
    /// `theme` then draws the card the original draws by default.
    pub fn parse(value: &str) -> Option<Self> {
        let wanted = value.trim().to_ascii_lowercase().replace(['_', ' '], "-");
        let wanted = if wanted == "light" {
            "default"
        } else {
            wanted.as_str()
        };
        GIST_THEMES.iter().find(|theme| theme.id == wanted).copied()
    }

    /// `default, default-repocard, ...`, for error messages.
    pub fn id_list() -> String {
        GIST_THEMES
            .iter()
            .map(|theme| theme.id)
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The colors as `(parameter name, color)` pairs, named like the graph's
    /// color parameters so every theme picker draws its swatch the same way.
    pub fn colors(&self) -> [(&'static str, &'static str); 7] {
        [
            ("bg_color", self.background),
            ("border_color", self.border),
            ("title_color", self.title),
            ("color", self.text),
            ("line", self.title),
            ("point", self.icon),
            ("area_color", self.icon),
        ]
    }
}

impl Default for GistTheme {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_parse_back() {
        for (index, theme) in GIST_THEMES.iter().enumerate() {
            assert_eq!(GistTheme::parse(theme.id), Some(*theme));
            assert!(
                GIST_THEMES[..index]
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
    fn the_list_is_the_readme_stats_list() {
        assert_eq!(GIST_THEMES[0].id, "default");
        assert_eq!(GistTheme::DEFAULT.id, "default");
        assert_eq!(GIST_THEMES.len(), 75);
        assert_eq!(GistTheme::parse("TokyoNight").unwrap().id, "tokyonight");
        assert_eq!(GistTheme::parse("github_dark").unwrap().id, "github-dark");
        // `light` is the Action's default theme, so it reads as the default card
        assert_eq!(GistTheme::parse("light"), Some(GistTheme::DEFAULT));
        assert_eq!(GistTheme::parse("Light"), Some(GistTheme::DEFAULT));
        assert_eq!(GistTheme::parse("codeSTACKr").unwrap().id, "codestackr");
        assert_eq!(GistTheme::parse("radical").unwrap().background, "#141321");
        assert_eq!(
            GistTheme::parse("transparent").unwrap().background,
            "transparent"
        );
        assert!(
            GistTheme::parse("ambient-gradient")
                .unwrap()
                .background
                .contains(',')
        );
        assert!(GistTheme::parse("nope").is_none());
    }
}
