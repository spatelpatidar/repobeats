//! The options of the card, read from a query or the `metrics_gists_options`
//! action input. The plugin has none of its own.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `hide_border` | `true`, `false` |

use crate::{
    card::{OverviewTheme, parse_overview_theme},
    params::{ParamError, invalid, parse_bool},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsGistsOptions {
    pub theme: &'static OverviewTheme,
    pub hide_border: bool,
}

impl Default for MetricsGistsOptions {
    fn default() -> Self {
        Self {
            theme: OverviewTheme::default_theme(),
            hide_border: false,
        }
    }
}

impl MetricsGistsOptions {
    /// Reads a URL query such as `theme=dracula&hide_border=true`.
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
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }
}
