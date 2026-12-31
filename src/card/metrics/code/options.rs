//! The options of the card, read from a query or the `metrics_code_options`
//! action input. The names are those of the plugin without `plugin_code_`.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `lines` | lines of code shown, 1 to 60 (12) |
//! | `days` | oldest push in days, 0 (any) to 365 (14) |
//! | `languages` | languages to pick from, such as `rust,python` |
//! | `skipped` | repositories, `name` or `owner/name` |
//! | `authoring` | more commit names or emails that are the user |
//! | `hide_border` | `true`, `false` |
//!
//! `visibility` (`public`, the default, or `all`) adds private repositories when
//! the token can read them. The website never does.

use crate::{
    card::{OverviewTheme, parse_overview_theme},
    params::{ParamError, invalid, parse_bool},
};

pub const MAX_LINES: u32 = 60;
pub const MAX_DAYS: u32 = 365;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Visibility {
    #[default]
    Public,
    All,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsCodeOptions {
    pub theme: &'static OverviewTheme,
    pub lines: u32,
    pub days: u32,
    /// Empty for every language.
    pub languages: Vec<String>,
    pub skipped: Vec<String>,
    pub authoring: Vec<String>,
    pub visibility: Visibility,
    pub hide_border: bool,
}

impl Default for MetricsCodeOptions {
    fn default() -> Self {
        Self {
            theme: OverviewTheme::default_theme(),
            lines: 12,
            days: 14,
            languages: Vec::new(),
            skipped: Vec::new(),
            authoring: Vec::new(),
            visibility: Visibility::default(),
            hide_border: false,
        }
    }
}

fn list(value: &str) -> Vec<String> {
    value
        .split([',', '\n'])
        .map(|entry| entry.trim().to_ascii_lowercase())
        .filter(|entry| !entry.is_empty())
        .collect()
}

fn number(name: &'static str, value: &str, min: u32, max: u32) -> Result<u32, ParamError> {
    value
        .parse()
        .ok()
        .filter(|number| (min..=max).contains(number))
        .ok_or_else(|| invalid(name, value, &format!("use a number from {min} to {max}")))
}

impl MetricsCodeOptions {
    /// Reads a URL query such as `lines=20&languages=rust`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        let mut options = Self::default();
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match name.to_ascii_lowercase().as_str() {
                "theme" => {
                    options.theme = parse_overview_theme(value)
                        .ok_or_else(|| invalid("theme", value, "use an overview card theme"))?;
                }
                "lines" => options.lines = number("lines", value, 1, MAX_LINES)?,
                "days" => options.days = number("days", value, 0, MAX_DAYS)?,
                "languages" => options.languages = list(value),
                "skipped" => options.skipped = list(value),
                "authoring" => options.authoring = list(value),
                "visibility" => {
                    options.visibility = match value.to_ascii_lowercase().as_str() {
                        "public" => Visibility::Public,
                        "all" => Visibility::All,
                        _ => return Err(invalid("visibility", value, "use public or all")),
                    };
                }
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }

    /// Everything that changes which snippet is picked, for a cache key.
    pub fn collection_key(&self) -> String {
        format!(
            "{}|{}|{:?}|{:?}|{:?}|{:?}",
            self.lines, self.days, self.languages, self.skipped, self.authoring, self.visibility
        )
    }
}
