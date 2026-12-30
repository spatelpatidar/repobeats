//! The options of the card, read from a query or the `metrics_activity_options`
//! action input. The names are those of the plugin without `plugin_activity_`.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `limit` | events shown, 1 to 20 (5) |
//! | `days` | oldest event in days, 0 (any) to 365 (14) |
//! | `filter` | `all` or event types, comma separated |
//! | `timestamps` | `true`, `false` |
//! | `skipped` | repositories, `name` or `owner/name` |
//! | `ignored` | users, such as bots |
//! | `hide_border` | `true`, `false` |
//!
//! `visibility` (`public`, the default, or `all`) adds private events when the
//! token can read them. The website never does.

use crate::{
    card::{OverviewTheme, parse_overview_theme},
    params::{ParamError, invalid, parse_bool},
};

pub const MAX_LIMIT: u32 = 20;
pub const MAX_DAYS: u32 = 365;

pub const EVENT_TYPES: [&str; 13] = [
    "push",
    "pr",
    "issue",
    "review",
    "comment",
    "release",
    "ref/create",
    "ref/delete",
    "fork",
    "star",
    "wiki",
    "member",
    "public",
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Visibility {
    #[default]
    Public,
    All,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsActivityOptions {
    pub theme: &'static OverviewTheme,
    pub limit: u32,
    pub days: u32,
    /// Empty for every type.
    pub filter: Vec<String>,
    pub visibility: Visibility,
    pub timestamps: bool,
    pub skipped: Vec<String>,
    pub ignored: Vec<String>,
    pub hide_border: bool,
}

impl Default for MetricsActivityOptions {
    fn default() -> Self {
        Self {
            theme: OverviewTheme::default_theme(),
            limit: 5,
            days: 14,
            filter: Vec::new(),
            visibility: Visibility::default(),
            timestamps: false,
            skipped: Vec::new(),
            ignored: Vec::new(),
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

impl MetricsActivityOptions {
    /// Reads a URL query such as `theme=dracula&limit=8&filter=push,pr`.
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
                "limit" => options.limit = number("limit", value, 1, MAX_LIMIT)?,
                "days" => options.days = number("days", value, 0, MAX_DAYS)?,
                "filter" => {
                    let types = list(value);
                    if let Some(unknown) = types
                        .iter()
                        .find(|kind| *kind != "all" && !EVENT_TYPES.contains(&kind.as_str()))
                    {
                        return Err(invalid("filter", unknown, "use an event type such as push"));
                    }
                    options.filter = if types.iter().any(|kind| kind == "all") {
                        Vec::new()
                    } else {
                        types
                    };
                }
                "visibility" => {
                    options.visibility = match value.to_ascii_lowercase().as_str() {
                        "public" => Visibility::Public,
                        "all" => Visibility::All,
                        _ => return Err(invalid("visibility", value, "use public or all")),
                    };
                }
                "timestamps" => options.timestamps = parse_bool("timestamps", value)?,
                "skipped" => options.skipped = list(value),
                "ignored" => options.ignored = list(value),
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }

    /// Everything that changes which events are collected, for a cache key.
    pub fn collection_key(&self) -> String {
        format!(
            "{}|{}|{:?}|{:?}|{:?}|{:?}",
            self.limit, self.days, self.filter, self.visibility, self.skipped, self.ignored
        )
    }
}
