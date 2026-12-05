//! The options of the trophy card, read from a query. The names are the ones of
//! github-profile-trophy.

use crate::params::{ParamError, invalid, parse_bool};

use super::theme::{TROPHY_THEMES, TrophyTheme, find_theme};

/// The side of one trophy in pixels.
pub const PANEL_SIZE: u32 = 110;
pub const DEFAULT_COLUMNS: u32 = 8;
pub const DEFAULT_ROWS: u32 = 3;
/// The most columns or rows a request can ask for.
pub const MAX_GRID: u32 = 100;
/// The widest space between two trophies.
pub const MAX_MARGIN: u32 = 500;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrophyOptions {
    pub theme: &'static TrophyTheme,
    /// Trophies per row. `None` (`column=-1`) puts all of them in one row.
    pub columns: Option<u32>,
    /// The most rows drawn.
    pub rows: u32,
    pub margin_width: u32,
    pub margin_height: u32,
    pub no_background: bool,
    pub no_frame: bool,
    /// The `title` entries; one starting with `-` excludes.
    pub titles: Vec<String>,
    /// The `rank` entries.
    pub ranks: Vec<String>,
}

impl Default for TrophyOptions {
    fn default() -> Self {
        Self {
            theme: &TROPHY_THEMES[0],
            columns: Some(DEFAULT_COLUMNS),
            rows: DEFAULT_ROWS,
            margin_width: 0,
            margin_height: 0,
            no_background: false,
            no_frame: false,
            titles: Vec::new(),
            ranks: Vec::new(),
        }
    }
}

fn number(name: &'static str, value: &str, min: u32, max: u32) -> Result<u32, ParamError> {
    value
        .parse::<u32>()
        .ok()
        .filter(|number| (min..=max).contains(number))
        .ok_or_else(|| invalid(name, value, &format!("use a number from {min} to {max}")))
}

fn list(value: &str) -> impl Iterator<Item = String> + '_ {
    value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
}

impl TrophyOptions {
    /// Reads a URL query such as `theme=onedark&column=4&rank=S,AAA`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        let pairs: Vec<_> = form_urlencoded::parse(query.as_bytes()).collect();
        Self::from_pairs(pairs.iter().map(|(k, v)| (k.as_ref(), v.as_ref())))
    }

    /// Reads query pairs. Names are matched in any case, unknown names and
    /// empty values are ignored, `title` and `rank` may repeat, and for the
    /// others the last value wins.
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, ParamError> {
        let mut options = Self::default();
        for (name, value) in pairs {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match name.to_ascii_lowercase().as_str() {
                "theme" => {
                    options.theme = find_theme(value).ok_or_else(|| {
                        let ids: Vec<_> = TROPHY_THEMES.iter().map(|theme| theme.id).collect();
                        invalid("theme", value, &format!("use {}", ids.join(", ")))
                    })?;
                }
                "column" => {
                    options.columns = if value == "-1" {
                        None
                    } else {
                        Some(number("column", value, 1, MAX_GRID)?)
                    };
                }
                "row" => options.rows = number("row", value, 1, MAX_GRID)?,
                "margin-w" => options.margin_width = number("margin-w", value, 0, MAX_MARGIN)?,
                "margin-h" => options.margin_height = number("margin-h", value, 0, MAX_MARGIN)?,
                "no-bg" => options.no_background = parse_bool("no-bg", value)?,
                "no-frame" => options.no_frame = parse_bool("no-frame", value)?,
                "title" => options.titles.extend(list(value)),
                "rank" => options.ranks.extend(list(value)),
                _ => {}
            }
        }
        Ok(options)
    }
}
