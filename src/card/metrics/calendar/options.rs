//! The options of the card, read from a query or the `metrics_calendar_options`
//! action input.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `limit` | years shown, 1 to 20 (1), or 0 for every year |
//! | `scale` | `green`, `accent` |
//! | `hide_border` | `true`, `false` |

use crate::{
    card::{OverviewTheme, parse_overview_theme},
    params::{ParamError, invalid, parse_bool},
};

pub const MAX_YEARS: u32 = 20;

/// The colors of the days.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Scale {
    /// The greens of GitHub.
    #[default]
    Green,
    /// Shades of the accent color of the theme.
    Accent,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsCalendarOptions {
    pub theme: &'static OverviewTheme,
    /// Zero for every year.
    pub limit: u32,
    pub scale: Scale,
    pub hide_border: bool,
}

impl Default for MetricsCalendarOptions {
    fn default() -> Self {
        Self {
            theme: OverviewTheme::default_theme(),
            limit: 1,
            scale: Scale::default(),
            hide_border: false,
        }
    }
}

impl MetricsCalendarOptions {
    /// Reads a URL query such as `limit=3&scale=accent`.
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
                "limit" => {
                    options.limit = value
                        .parse()
                        .ok()
                        .filter(|years| *years <= MAX_YEARS)
                        .ok_or_else(|| {
                            invalid("limit", value, "use 1 to 20 years, or 0 for every year")
                        })?;
                }
                "scale" => {
                    options.scale = match value.to_ascii_lowercase().as_str() {
                        "green" => Scale::Green,
                        "accent" => Scale::Accent,
                        _ => return Err(invalid("scale", value, "use green or accent")),
                    };
                }
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }
}
