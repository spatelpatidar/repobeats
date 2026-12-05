//! Options of the languages card, read from a URL query or the
//! `languages_options` action input. The names follow the top-languages card
//! of [github-readme-stats](https://github.com/anuraghazra/github-readme-stats).
//!
//! | Name           | Meaning                                                        | Default  |
//! |----------------|----------------------------------------------------------------|----------|
//! | `theme`        | One of the card's own themes, see [`super::LANGUAGE_THEMES`]   | `default`|
//! | `layout`       | `normal` (`list`), `compact` (`bar`), `donut`, `donut-vertical` or `pie` | `normal` |
//! | `langs_count`  | Languages shown, 1 to 20                                        | by layout|
//! | `hide`         | Comma-separated languages to leave out                          | none     |
//! | `hide_progress`| Compact layout without the bar and with no percentages          | `false`  |
//! | `stats_format` | `percentages` or `bytes`                                        | percentages |
//! | `card_width`   | Width in pixels, 280 to 1000                                    | 300      |
//! | `hide_title`, `hide_border` | Leave the title or the border out                  | `false`  |
//! | `border_radius`| Corner radius, 0 to 50                                          | 4.5      |
//! | `title_color`, `text_color`, `bg_color`, `border_color` | Hex colors that replace the theme's. `bg_color` also takes `transparent` or a gradient `angle,hex,hex` (up to four colors) | theme |
//! | `exclude_repo` | Comma-separated repositories to leave out (profile only)        | none     |
//! | `size_weight`  | Weight of the bytes of code when ranking (profile only)        | `1`      |
//! | `count_weight` | Weight of the number of repositories (profile only)            | `0`      |
//! | `custom_title` | Replaces the title                                              | none     |
//!
//! `exclude_repo`, `size_weight` and `count_weight` apply to the card of a
//! profile (`?user=name`), which adds up the languages of all the repositories
//! the user owns. The card of one repository ignores them.

use super::theme::LanguageTheme;
use crate::card::{FILL_HINT, Fill, colors::Rgb};
use crate::params::{ParamError, invalid};

/// Most languages the card shows.
pub const MAX_LANGUAGES: usize = 20;

/// Narrowest and widest card, in pixels.
pub const MIN_WIDTH: u32 = 280;
pub const MAX_WIDTH: u32 = 1_000;
pub const DEFAULT_WIDTH: u32 = 300;

/// Longest custom title, in characters.
const MAX_TITLE: usize = 60;

/// Most names accepted in `hide` and `exclude_repo`.
const MAX_NAMES: usize = 100;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LanguageLayout {
    /// One row per language, with its own bar (`normal` in github-readme-stats).
    #[default]
    List,
    /// A stacked bar with the languages in two columns under it (`compact`).
    Bar,
    /// A ring chart with the languages beside it.
    Donut,
    /// A ring chart with the languages under it.
    DonutVertical,
    /// A pie chart with the languages under it.
    Pie,
}

impl LanguageLayout {
    pub const IDS: &'static str =
        "normal, compact, donut, donut-vertical or pie (list and bar also work)";

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "normal" | "list" => Some(Self::List),
            "compact" | "bar" => Some(Self::Bar),
            "donut" => Some(Self::Donut),
            "donut-vertical" => Some(Self::DonutVertical),
            "pie" => Some(Self::Pie),
            _ => None,
        }
    }

    /// The name used in the `layout` parameter.
    pub const fn id(self) -> &'static str {
        match self {
            Self::List => "normal",
            Self::Bar => "compact",
            Self::Donut => "donut",
            Self::DonutVertical => "donut-vertical",
            Self::Pie => "pie",
        }
    }

    /// Languages shown when `langs_count` is not given.
    pub const fn default_count(self) -> usize {
        match self {
            Self::List | Self::Donut => 5,
            Self::Bar | Self::DonutVertical | Self::Pie => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StatsFormat {
    #[default]
    Percentages,
    Bytes,
}

/// Colors given in the query. Each replaces that color of the theme.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ColorOverrides {
    pub title: Option<Rgb>,
    pub text: Option<Rgb>,
    pub background: Option<Fill>,
    pub border: Option<Rgb>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LanguagesOptions {
    /// The card's own theme. It is not [`crate::card::CardTheme`], which some other
    /// cards use, nor the graph's.
    pub theme: LanguageTheme,
    pub layout: LanguageLayout,
    /// `None` for the layout's default.
    pub count: Option<usize>,
    /// Lowercase language names.
    pub hide: Vec<String>,
    pub hide_progress: bool,
    pub stats_format: StatsFormat,
    pub width: u32,
    pub hide_title: bool,
    pub hide_border: bool,
    pub border_radius: f64,
    pub colors: ColorOverrides,
    pub exclude_repo: Vec<String>,
    pub size_weight: f64,
    pub count_weight: f64,
    pub title: Option<String>,
}

impl Default for LanguagesOptions {
    fn default() -> Self {
        Self {
            theme: LanguageTheme::default(),
            layout: LanguageLayout::default(),
            count: None,
            hide: Vec::new(),
            hide_progress: false,
            stats_format: StatsFormat::default(),
            width: DEFAULT_WIDTH,
            hide_title: false,
            hide_border: false,
            border_radius: 4.5,
            colors: ColorOverrides::default(),
            exclude_repo: Vec::new(),
            size_weight: 1.0,
            count_weight: 0.0,
            title: None,
        }
    }
}

fn names(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|name| name.trim().to_lowercase())
        .filter(|name| !name.is_empty())
        .take(MAX_NAMES)
        .collect()
}

fn weight(name: &'static str, value: &str) -> Result<f64, ParamError> {
    value
        .parse::<f64>()
        .ok()
        .filter(|weight| weight.is_finite() && (0.0..=10.0).contains(weight))
        .ok_or_else(|| invalid(name, value, "use a number from 0 to 10"))
}

fn flag(name: &'static str, value: &str) -> Result<bool, ParamError> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(invalid(name, value, "use true or false")),
    }
}

fn color(name: &'static str, value: &str) -> Result<Rgb, ParamError> {
    Rgb::parse(value).ok_or_else(|| invalid(name, value, "use a hex color such as 2f80ed"))
}

impl LanguagesOptions {
    /// Languages to show.
    pub fn shown(&self) -> usize {
        match self.count {
            Some(count) => count,
            // Without the bar the card is the compact layout.
            None if self.hide_progress => LanguageLayout::Bar.default_count(),
            None => self.layout.default_count(),
        }
    }

    /// True when `name` is one of the hidden languages.
    pub fn hides(&self, name: &str) -> bool {
        self.hide
            .iter()
            .any(|hidden| hidden.eq_ignore_ascii_case(name))
    }

    /// Reads a URL query string such as `layout=donut&langs_count=10`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        Self::from_pairs(form_urlencoded::parse(query.as_bytes()))
    }

    /// Reads the parameters. Names are case-insensitive, empty values count as
    /// unset and names this card does not know are ignored, so `repo`, `user`,
    /// `size` and cache-busting parameters can sit in the same query.
    pub fn from_pairs<I, K, V>(pairs: I) -> Result<Self, ParamError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut options = Self::default();
        for (key, value) in pairs {
            let value = value.as_ref().trim();
            if value.is_empty() {
                continue;
            }
            match key.as_ref().to_ascii_lowercase().as_str() {
                "theme" => {
                    options.theme = LanguageTheme::parse(value).ok_or_else(|| {
                        invalid("theme", value, &format!("use {}", LanguageTheme::id_list()))
                    })?;
                }
                "layout" => {
                    options.layout = LanguageLayout::parse(value)
                        .ok_or_else(|| invalid("layout", value, LanguageLayout::IDS))?;
                }
                "langs_count" => {
                    let count = value
                        .parse::<usize>()
                        .ok()
                        .filter(|count| (1..=MAX_LANGUAGES).contains(count))
                        .ok_or_else(|| {
                            invalid("langs_count", value, "use a number from 1 to 20")
                        })?;
                    options.count = Some(count);
                }
                "hide" => options.hide = names(value),
                "hide_progress" => options.hide_progress = flag("hide_progress", value)?,
                "stats_format" => {
                    options.stats_format = match value.to_ascii_lowercase().as_str() {
                        "percentages" => StatsFormat::Percentages,
                        "bytes" => StatsFormat::Bytes,
                        _ => {
                            return Err(invalid("stats_format", value, "use percentages or bytes"));
                        }
                    };
                }
                "card_width" => {
                    options.width = value
                        .parse::<u32>()
                        .ok()
                        .filter(|width| (MIN_WIDTH..=MAX_WIDTH).contains(width))
                        .ok_or_else(|| invalid("card_width", value, "use 280 to 1000"))?;
                }
                "hide_title" => options.hide_title = flag("hide_title", value)?,
                "hide_border" => options.hide_border = flag("hide_border", value)?,
                "border_radius" => {
                    options.border_radius = value
                        .parse::<f64>()
                        .ok()
                        .filter(|radius| radius.is_finite() && (0.0..=50.0).contains(radius))
                        .ok_or_else(|| {
                            invalid("border_radius", value, "use a number from 0 to 50")
                        })?;
                }
                "title_color" => options.colors.title = Some(color("title_color", value)?),
                "text_color" => options.colors.text = Some(color("text_color", value)?),
                "bg_color" => {
                    options.colors.background = Some(
                        Fill::parse(value).ok_or_else(|| invalid("bg_color", value, FILL_HINT))?,
                    );
                }
                "border_color" => options.colors.border = Some(color("border_color", value)?),
                "exclude_repo" => options.exclude_repo = names(value),
                "size_weight" => options.size_weight = weight("size_weight", value)?,
                "count_weight" => options.count_weight = weight("count_weight", value)?,
                "custom_title" => {
                    options.title = Some(value.chars().take(MAX_TITLE).collect());
                }
                _ => {}
            }
        }
        if options.size_weight == 0.0 && options.count_weight == 0.0 {
            return Err(ParamError::Conflict(
                "size_weight and count_weight cannot both be 0",
            ));
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(query: &str) -> LanguagesOptions {
        LanguagesOptions::from_query(query).unwrap()
    }

    #[test]
    fn nothing_given_is_the_default() {
        assert_eq!(parse(""), LanguagesOptions::default());
        assert_eq!(
            parse("repo=a/b&user=x&size=large&v=2&theme="),
            LanguagesOptions::default()
        );
        assert_eq!(LanguagesOptions::default().shown(), 5);
        assert_eq!(LanguagesOptions::default().layout, LanguageLayout::List);
    }

    #[test]
    fn layouts_and_the_default_counts() {
        assert_eq!(parse("layout=DONUT").layout, LanguageLayout::Donut);
        assert_eq!(parse("layout=compact").layout, LanguageLayout::Bar);
        assert_eq!(parse("layout=bar").layout, LanguageLayout::Bar);
        assert_eq!(parse("layout=normal").layout, LanguageLayout::List);
        assert_eq!(
            parse("layout=donut_vertical").layout,
            LanguageLayout::DonutVertical
        );
        assert_eq!(parse("layout=pie").shown(), 6);
        assert_eq!(parse("layout=donut").shown(), 5);
        assert_eq!(parse("layout=pie&langs_count=3").shown(), 3);
        assert_eq!(parse("hide_progress=true").shown(), 6);
        assert!(LanguagesOptions::from_query("layout=square").is_err());
        assert_eq!(LanguageLayout::DonutVertical.id(), "donut-vertical");
    }

    #[test]
    fn counts_and_weights_are_checked() {
        assert!(LanguagesOptions::from_query("langs_count=0").is_err());
        assert!(LanguagesOptions::from_query("langs_count=21").is_err());
        assert!(LanguagesOptions::from_query("langs_count=x").is_err());
        assert_eq!(parse("langs_count=20").shown(), 20);
        assert!(LanguagesOptions::from_query("size_weight=-1").is_err());
        assert!(LanguagesOptions::from_query("count_weight=11").is_err());
        assert!(LanguagesOptions::from_query("size_weight=NaN").is_err());
        assert_eq!(parse("size_weight=0.5&count_weight=0.5").count_weight, 0.5);
        assert!(LanguagesOptions::from_query("size_weight=0").is_err());
        assert!(LanguagesOptions::from_query("size_weight=0&count_weight=1").is_ok());
    }

    #[test]
    fn width_border_and_flags_are_checked() {
        assert_eq!(parse("card_width=500").width, 500);
        assert!(LanguagesOptions::from_query("card_width=100").is_err());
        assert!(LanguagesOptions::from_query("card_width=5000").is_err());
        assert!(parse("hide_title=true&hide_border=1").hide_title);
        assert!(parse("hide_border=yes").hide_border);
        assert!(LanguagesOptions::from_query("hide_title=maybe").is_err());
        assert_eq!(parse("border_radius=0").border_radius, 0.0);
        assert!(LanguagesOptions::from_query("border_radius=60").is_err());
        assert_eq!(parse("stats_format=bytes").stats_format, StatsFormat::Bytes);
        assert!(LanguagesOptions::from_query("stats_format=words").is_err());
    }

    #[test]
    fn colors_replace_the_theme() {
        let options =
            parse("title_color=f00&bg_color=0d1117&text_color=ffffff&border_color=123456");
        assert_eq!(options.colors.title, Rgb::parse("ff0000"));
        assert_eq!(
            options.colors.background,
            Rgb::parse("0d1117").map(Fill::Solid)
        );
        assert_eq!(
            parse("bg_color=transparent").colors.background,
            Some(Fill::Transparent)
        );
        assert!(matches!(
            parse("bg_color=35,4158d0,c850c0").colors.background,
            Some(Fill::Gradient(_))
        ));
        assert!(LanguagesOptions::from_query("bg_color=35,4158d0").is_err());
        assert!(options.colors.text.is_some() && options.colors.border.is_some());
        assert!(LanguagesOptions::from_query("title_color=red").is_err());
    }

    #[test]
    fn name_lists_are_trimmed_and_lowercased() {
        let options = parse("hide=JavaScript,%20HTML%20,,css&exclude_repo=My-Repo,a/b");
        assert_eq!(options.hide, ["javascript", "html", "css"]);
        assert_eq!(options.exclude_repo, ["my-repo", "a/b"]);
        assert!(options.hides("JavaScript") && options.hides("Css"));
        assert!(!options.hides("Rust"));
    }

    #[test]
    fn theme_comes_from_the_languages_list() {
        assert_eq!(parse("theme=Tokyo_Night").theme.id, "tokyonight");
        assert_eq!(parse("theme=radical").theme.id, "radical");
        let error = LanguagesOptions::from_query("theme=nope")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("nope") && error.contains("shadow-red"),
            "{error}"
        );
    }

    #[test]
    fn the_title_is_cut_to_a_sane_length() {
        assert_eq!(parse("custom_title=Hello").title.as_deref(), Some("Hello"));
        assert_eq!(
            parse(&format!("custom_title={}", "x".repeat(500)))
                .title
                .unwrap()
                .len(),
            60
        );
    }
}
