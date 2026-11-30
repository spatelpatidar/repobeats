//! Options of the languages card, read from a URL query or the
//! `languages_options` action input.
//!
//! | Name           | Meaning                                                       | Default |
//! |----------------|---------------------------------------------------------------|---------|
//! | `theme`        | One of the card's own themes, see [`super::LANGUAGE_THEMES`]  | `light` |
//! | `layout`       | `bar`, `list` or `donut`                                      | `bar`   |
//! | `langs_count`  | Languages shown, 1 to 20; the rest becomes "Other"            | 8 (`bar`), 6 |
//! | `hide`         | Comma-separated languages to leave out                        | none    |
//! | `exclude_repo` | Comma-separated repositories to leave out (profile only)      | none    |
//! | `size_weight`  | Weight of the bytes of code when ranking (profile only)       | `1`     |
//! | `count_weight` | Weight of the number of repositories (profile only)           | `0`     |
//! | `custom_title` | Replaces the title                                            | none    |
//!
//! `exclude_repo`, `size_weight` and `count_weight` apply to the card of a
//! profile (`?user=name`), which adds up the languages of all the repositories
//! the user owns. The card of one repository ignores them.

use super::language_theme::LanguageTheme;
use crate::params::{ParamError, invalid};

/// Most languages the card shows (not counting "Other").
pub const MAX_LANGUAGES: usize = 20;

/// Longest custom title, in characters.
const MAX_TITLE: usize = 60;

/// Most names accepted in `hide` and `exclude_repo`.
const MAX_NAMES: usize = 100;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LanguageLayout {
    /// A stacked bar, with the languages in a grid under it.
    #[default]
    Bar,
    /// One row per language, each with its own bar.
    List,
    /// A ring chart with the languages beside it.
    Donut,
}

impl LanguageLayout {
    pub const IDS: &'static str = "bar, list or donut";

    /// `compact` and `normal` are accepted too, the names github-readme-stats
    /// uses for the same two designs.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "bar" | "compact" => Some(Self::Bar),
            "list" | "normal" => Some(Self::List),
            "donut" => Some(Self::Donut),
            _ => None,
        }
    }

    /// Languages shown when `langs_count` is not given.
    pub const fn default_count(self) -> usize {
        match self {
            Self::Bar => 8,
            Self::List | Self::Donut => 6,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LanguagesOptions {
    /// The card's own theme. It is not [`super::CardTheme`], which some other
    /// cards use, nor the graph's.
    pub theme: LanguageTheme,
    pub layout: LanguageLayout,
    /// `None` for the layout's default.
    pub count: Option<usize>,
    /// Lowercase language names.
    pub hide: Vec<String>,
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

impl LanguagesOptions {
    /// Languages to show.
    pub fn shown(&self) -> usize {
        self.count.unwrap_or_else(|| self.layout.default_count())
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
        assert_eq!(LanguagesOptions::default().shown(), 8);
    }

    #[test]
    fn layouts_and_the_default_counts() {
        assert_eq!(parse("layout=DONUT").layout, LanguageLayout::Donut);
        assert_eq!(parse("layout=compact").layout, LanguageLayout::Bar);
        assert_eq!(parse("layout=normal").layout, LanguageLayout::List);
        assert_eq!(parse("layout=list").shown(), 6);
        assert_eq!(parse("layout=list&langs_count=3").shown(), 3);
        assert!(LanguagesOptions::from_query("layout=pie").is_err());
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
    fn name_lists_are_trimmed_and_lowercased() {
        let options = parse("hide=JavaScript,%20HTML%20,,css&exclude_repo=My-Repo,a/b");
        assert_eq!(options.hide, ["javascript", "html", "css"]);
        assert_eq!(options.exclude_repo, ["my-repo", "a/b"]);
        assert!(options.hides("JavaScript") && options.hides("Css"));
        assert!(!options.hides("Rust"));
    }

    #[test]
    fn theme_comes_from_the_languages_list() {
        assert_eq!(parse("theme=Tokyo_Night").theme.id, "tokyo-night");
        let error = LanguagesOptions::from_query("theme=neon")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("neon") && error.contains("solarized-light"),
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
