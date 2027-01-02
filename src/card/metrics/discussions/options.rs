//! The options of the card, read from a query or the
//! `metrics_discussions_options` action input. The names are those of the
//! plugin without `plugin_discussions_`.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `categories` | `false` leaves the categories out (`true`) |
//! | `categories_limit` | categories shown, 0 to 100 (0: all) |
//! | `hide_border` | `true`, `false` |

use crate::{
    card::{OverviewTheme, parse_overview_theme},
    params::{ParamError, invalid, parse_bool},
};

pub const MAX_CATEGORIES_LIMIT: u32 = 100;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsDiscussionsOptions {
    pub theme: &'static OverviewTheme,
    pub categories: bool,
    /// 0 shows every category.
    pub categories_limit: u32,
    pub hide_border: bool,
}

impl Default for MetricsDiscussionsOptions {
    fn default() -> Self {
        Self {
            theme: OverviewTheme::default_theme(),
            categories: true,
            categories_limit: 0,
            hide_border: false,
        }
    }
}

impl MetricsDiscussionsOptions {
    /// Reads a URL query such as `categories_limit=5&theme=dracula`.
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
                "categories" => options.categories = parse_bool("categories", value)?,
                // the plugin writes it with a dot
                "categories_limit" | "categories.limit" => {
                    options.categories_limit = value
                        .parse()
                        .ok()
                        .filter(|limit| *limit <= MAX_CATEGORIES_LIMIT)
                        .ok_or_else(|| {
                            invalid("categories_limit", value, "use a number from 0 to 100")
                        })?;
                }
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }
}
