//! The options of the card, read from a query or the `metrics_achievements_options`
//! action input. The names are those of the plugin without `plugin_achievements_`.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `display` | `detailed`, `compact` |
//! | `threshold` | `S`, `A`, `B`, `C`, `X` |
//! | `secrets` | `true`, `false` |
//! | `limit` | 0 (all) to 100 |
//! | `only` | achievement names |
//! | `ignored` | achievement names |
//! | `hide_border` | `true`, `false` |

use crate::params::{ParamError, invalid, parse_bool};

use super::{
    rules::{ACHIEVEMENT_IDS, Rank},
    theme::{AchievementsTheme, parse_achievements_theme},
};

pub const MAX_LIMIT: u32 = 100;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Display {
    #[default]
    Detailed,
    Compact,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AchievementsOptions {
    pub theme: &'static AchievementsTheme,
    pub display: Display,
    pub threshold: Rank,
    pub secrets: bool,
    pub limit: u32,
    pub only: Vec<String>,
    pub ignored: Vec<String>,
    pub hide_border: bool,
}

impl Default for AchievementsOptions {
    fn default() -> Self {
        Self {
            theme: AchievementsTheme::default_theme(),
            display: Display::default(),
            threshold: Rank::C,
            secrets: true,
            limit: 0,
            only: Vec::new(),
            ignored: Vec::new(),
            hide_border: false,
        }
    }
}

fn names(name: &'static str, value: &str) -> Result<Vec<String>, ParamError> {
    value
        .split(',')
        .map(|entry| entry.trim().to_ascii_lowercase())
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            if ACHIEVEMENT_IDS.contains(&entry.as_str()) {
                Ok(entry)
            } else {
                Err(invalid(
                    name,
                    &entry,
                    "use an achievement name such as developer",
                ))
            }
        })
        .collect()
}

impl AchievementsOptions {
    /// Reads a URL query such as `theme=dracula&display=compact&threshold=B`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        let mut options = Self::default();
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match name.to_ascii_lowercase().as_str() {
                "theme" => {
                    options.theme = parse_achievements_theme(value)
                        .ok_or_else(|| invalid("theme", value, "use an overview card theme"))?;
                }
                "display" => {
                    options.display = match value.to_ascii_lowercase().as_str() {
                        "detailed" => Display::Detailed,
                        "compact" => Display::Compact,
                        _ => return Err(invalid("display", value, "use detailed or compact")),
                    };
                }
                "threshold" => {
                    options.threshold = match value.to_ascii_uppercase().as_str() {
                        "S" => Rank::S,
                        "A" => Rank::A,
                        "B" => Rank::B,
                        "C" => Rank::C,
                        "X" => Rank::X,
                        _ => return Err(invalid("threshold", value, "use S, A, B, C or X")),
                    };
                }
                "secrets" => options.secrets = parse_bool("secrets", value)?,
                "limit" => {
                    options.limit = value
                        .parse()
                        .ok()
                        .filter(|limit| *limit <= MAX_LIMIT)
                        .ok_or_else(|| invalid("limit", value, "use a number from 0 to 100"))?;
                }
                "only" => options.only = names("only", value)?,
                "ignored" => options.ignored = names("ignored", value)?,
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }
}
