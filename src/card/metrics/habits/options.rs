//! The options of the card, read from a query or the `metrics_habits_options`
//! action input. The names are those of the plugin without `plugin_habits_`.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `facts` | `false` leaves the facts out (`true`) |
//! | `charts` | `true` draws the charts (`false`) |
//! | `trim` | `true` drops the empty hours at both ends of the chart |
//! | `days` | age of the pushes, 1 to 30 (14) |
//! | `from` | events read, 1 to 1000 (200); GitHub keeps 300 |
//! | `skipped` | repositories left out, comma separated |
//! | `languages_limit` | languages shown, 0 to 8 (8; 0: all) |
//! | `languages_threshold` | smallest share shown, `0%` to `100%` |
//! | `utc_offset` | hours from UTC, -12 to 14 (0) |
//! | `authoring` | names or emails of your commits |
//! | `hide_border` | `true`, `false` |
//!
//! The Action and the CLI also take `visibility` (`public`, `all`); the server
//! always reads public repositories only.

use crate::{
    card::{OverviewTheme, parse_overview_theme},
    params::{ParamError, invalid, parse_bool},
};

pub const MAX_FROM: u32 = 1000;
pub const MAX_DAYS: u32 = 30;
pub const MAX_LANGUAGES: u32 = 8;
pub const MIN_UTC_OFFSET: i32 = -12;
pub const MAX_UTC_OFFSET: i32 = 14;

/// Which repositories are read.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Visibility {
    /// Public repositories only.
    #[default]
    Public,
    /// Private ones too, when the token may read them.
    All,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MetricsHabitsOptions {
    pub theme: &'static OverviewTheme,
    pub facts: bool,
    pub charts: bool,
    pub trim: bool,
    pub days: u32,
    pub from: u32,
    pub skipped: Vec<String>,
    /// 0 shows every language.
    pub languages_limit: u32,
    /// In percent.
    pub languages_threshold: f64,
    pub utc_offset: i32,
    pub authoring: Vec<String>,
    pub visibility: Visibility,
    pub hide_border: bool,
}

impl Default for MetricsHabitsOptions {
    fn default() -> Self {
        Self {
            theme: OverviewTheme::default_theme(),
            facts: true,
            charts: false,
            trim: false,
            days: 14,
            from: 200,
            skipped: Vec::new(),
            languages_limit: MAX_LANGUAGES,
            languages_threshold: 0.0,
            utc_offset: 0,
            authoring: Vec::new(),
            visibility: Visibility::default(),
            hide_border: false,
        }
    }
}

/// Comma or newline separated, in lower case.
fn list(value: &str) -> Vec<String> {
    value
        .split([',', '\n'])
        .map(|entry| entry.trim().to_ascii_lowercase())
        .filter(|entry| !entry.is_empty())
        .collect()
}

fn number(name: &'static str, value: &str, min: i32, max: i32) -> Result<i32, ParamError> {
    value
        .parse()
        .ok()
        .filter(|number| (min..=max).contains(number))
        .ok_or_else(|| invalid(name, value, &format!("use a number from {min} to {max}")))
}

impl MetricsHabitsOptions {
    /// Reads a URL query such as `charts=true&days=30`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        let mut options = Self::default();
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            // the plugin writes `languages.limit` with a dot
            match name.to_ascii_lowercase().replace('.', "_").as_str() {
                "theme" => {
                    options.theme = parse_overview_theme(value)
                        .ok_or_else(|| invalid("theme", value, "use an overview card theme"))?;
                }
                "facts" => options.facts = parse_bool("facts", value)?,
                "charts" => options.charts = parse_bool("charts", value)?,
                "trim" => options.trim = parse_bool("trim", value)?,
                "days" => options.days = number("days", value, 1, 30)?.unsigned_abs(),
                "from" => options.from = number("from", value, 1, 1000)?.unsigned_abs(),
                "skipped" => options.skipped = list(value),
                "languages_limit" => {
                    options.languages_limit =
                        number("languages_limit", value, 0, 8)?.unsigned_abs();
                }
                "languages_threshold" => {
                    options.languages_threshold = value
                        .trim_end_matches('%')
                        .parse()
                        .ok()
                        .filter(|share| (0.0..=100.0).contains(share))
                        .ok_or_else(|| invalid("languages_threshold", value, "use 0% to 100%"))?;
                }
                "utc_offset" => {
                    options.utc_offset =
                        number("utc_offset", value, MIN_UTC_OFFSET, MAX_UTC_OFFSET)?;
                }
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

    /// What changes the collected data, for a cache key.
    pub fn collection_key(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{:?}",
            self.days,
            self.from,
            self.skipped.join(","),
            self.utc_offset,
            self.authoring.join(","),
            self.facts || self.charts,
            self.visibility,
        )
    }
}
