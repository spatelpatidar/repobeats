//! Options of the streak card, read from a URL query or the `streak_options`
//! action input. The names follow
//! [github-readme-streak-stats](https://github.com/DenverCoder1/github-readme-streak-stats).
//!
//! | Name | Meaning | Default |
//! |------|---------|---------|
//! | `theme` | One of the card's own themes, see [`super::STREAK_THEMES`] | `default` |
//! | `mode` | `daily` or `weekly` | `daily` |
//! | `starting_year` | First year to count (2005 or later) | the year the account was created |
//! | `exclude_days` | Weekdays that do not break a streak, `Sun,Sat` (daily mode) | none |
//! | `hide_total_contributions`, `hide_current_streak`, `hide_longest_streak` | Leave a column out | `false` |
//! | `short_numbers` | `1.2K` instead of `1,234` | `false` |
//! | `card_width`, `card_height` | Size in pixels. At least 100 per column and 170 high | 495, 195 |
//! | `border_radius` | Corner radius, 0 to 50 | 4.5 |
//! | `hide_border` | No border | `false` |
//! | `date_format` | A PHP style date format, `M j[, Y]` (text in `[]` is left out for dates in the current year) | `Mon 1, 2026` |
//! | `background`, `border`, `stroke`, `ring`, `fire`, `currStreakNum`, `sideNums`, `currStreakLabel`, `sideLabels`, `dates`, `excludeDaysLabel` | Replace one color of the theme: hex (3, 4, 6 or 8 digits) or a CSS color name. `background` can be a gradient `angle,hex,hex` | theme |
//!
//! `animate` and `colors`-style custom colors of the other cards are not used
//! here: this card has its own eleven colors.

use chrono::Weekday;

use super::{stats::StreakMode, theme::StreakTheme};
use crate::params::{ParamError, invalid};

/// Smallest and widest card, in pixels. The smallest also depends on the number
/// of columns shown, see [`StreakOptions::card_width`].
pub const DEFAULT_WIDTH: u32 = 495;
pub const MAX_WIDTH: u32 = 2_000;
pub const DEFAULT_HEIGHT: u32 = 195;
pub const MIN_HEIGHT: u32 = 170;
pub const MAX_HEIGHT: u32 = 1_000;

/// Longest `date_format`, in characters.
const MAX_FORMAT: usize = 40;

/// The CSS color names, as in github-readme-streak-stats.
const CSS_COLORS: &[&str] = &[
    "aliceblue",
    "antiquewhite",
    "aqua",
    "aquamarine",
    "azure",
    "beige",
    "bisque",
    "black",
    "blanchedalmond",
    "blue",
    "blueviolet",
    "brown",
    "burlywood",
    "cadetblue",
    "chartreuse",
    "chocolate",
    "coral",
    "cornflowerblue",
    "cornsilk",
    "crimson",
    "cyan",
    "darkblue",
    "darkcyan",
    "darkgoldenrod",
    "darkgray",
    "darkgreen",
    "darkgrey",
    "darkkhaki",
    "darkmagenta",
    "darkolivegreen",
    "darkorange",
    "darkorchid",
    "darkred",
    "darksalmon",
    "darkseagreen",
    "darkslateblue",
    "darkslategray",
    "darkslategrey",
    "darkturquoise",
    "darkviolet",
    "deeppink",
    "deepskyblue",
    "dimgray",
    "dimgrey",
    "dodgerblue",
    "firebrick",
    "floralwhite",
    "forestgreen",
    "fuchsia",
    "gainsboro",
    "ghostwhite",
    "gold",
    "goldenrod",
    "gray",
    "green",
    "greenyellow",
    "grey",
    "honeydew",
    "hotpink",
    "indianred",
    "indigo",
    "ivory",
    "khaki",
    "lavender",
    "lavenderblush",
    "lawngreen",
    "lemonchiffon",
    "lightblue",
    "lightcoral",
    "lightcyan",
    "lightgoldenrodyellow",
    "lightgray",
    "lightgreen",
    "lightgrey",
    "lightpink",
    "lightsalmon",
    "lightseagreen",
    "lightskyblue",
    "lightslategray",
    "lightslategrey",
    "lightsteelblue",
    "lightyellow",
    "lime",
    "limegreen",
    "linen",
    "magenta",
    "maroon",
    "mediumaquamarine",
    "mediumblue",
    "mediumorchid",
    "mediumpurple",
    "mediumseagreen",
    "mediumslateblue",
    "mediumspringgreen",
    "mediumturquoise",
    "mediumvioletred",
    "midnightblue",
    "mintcream",
    "mistyrose",
    "moccasin",
    "navajowhite",
    "navy",
    "oldlace",
    "olive",
    "olivedrab",
    "orange",
    "orangered",
    "orchid",
    "palegoldenrod",
    "palegreen",
    "paleturquoise",
    "palevioletred",
    "papayawhip",
    "peachpuff",
    "peru",
    "pink",
    "plum",
    "powderblue",
    "purple",
    "rebeccapurple",
    "red",
    "rosybrown",
    "royalblue",
    "saddlebrown",
    "salmon",
    "sandybrown",
    "seagreen",
    "seashell",
    "sienna",
    "silver",
    "skyblue",
    "slateblue",
    "slategray",
    "slategrey",
    "snow",
    "springgreen",
    "steelblue",
    "tan",
    "teal",
    "thistle",
    "tomato",
    "transparent",
    "turquoise",
    "violet",
    "wheat",
    "white",
    "whitesmoke",
    "yellow",
    "yellowgreen",
];

/// Colors given in the query. Each replaces that color of the theme. Values
/// are CSS text that is safe to put in an SVG attribute.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StreakColors {
    pub background: Option<String>,
    pub border: Option<String>,
    pub stroke: Option<String>,
    pub ring: Option<String>,
    pub fire: Option<String>,
    pub curr_streak_num: Option<String>,
    pub side_nums: Option<String>,
    pub curr_streak_label: Option<String>,
    pub side_labels: Option<String>,
    pub dates: Option<String>,
    pub exclude_days_label: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StreakOptions {
    pub theme: StreakTheme,
    pub mode: StreakMode,
    pub starting_year: Option<i32>,
    pub exclude_days: Vec<Weekday>,
    pub hide_total_contributions: bool,
    pub hide_current_streak: bool,
    pub hide_longest_streak: bool,
    pub short_numbers: bool,
    width: Option<u32>,
    height: Option<u32>,
    pub border_radius: f64,
    pub hide_border: bool,
    pub date_format: Option<String>,
    pub colors: StreakColors,
}

impl Default for StreakOptions {
    fn default() -> Self {
        Self {
            theme: StreakTheme::default(),
            mode: StreakMode::default(),
            starting_year: None,
            exclude_days: Vec::new(),
            hide_total_contributions: false,
            hide_current_streak: false,
            hide_longest_streak: false,
            short_numbers: false,
            width: None,
            height: None,
            border_radius: 4.5,
            hide_border: false,
            date_format: None,
            colors: StreakColors::default(),
        }
    }
}

fn flag(name: &'static str, value: &str) -> Result<bool, ParamError> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(invalid(name, value, "use true or false")),
    }
}

fn weekday(name: &str) -> Option<Weekday> {
    match name.trim().to_ascii_lowercase().get(..3)? {
        "sun" => Some(Weekday::Sun),
        "mon" => Some(Weekday::Mon),
        "tue" => Some(Weekday::Tue),
        "wed" => Some(Weekday::Wed),
        "thu" => Some(Weekday::Thu),
        "fri" => Some(Weekday::Fri),
        "sat" => Some(Weekday::Sat),
        _ => None,
    }
}

/// A color as CSS text, or `None` when it is not one the card accepts. Hex
/// colors of 3, 4, 6 or 8 digits (with or without `#`) and CSS color names are
/// accepted, and so is a gradient `angle,hex,hex,...` when `gradient` is true.
fn css_color(value: &str, gradient: bool) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    let hex = value.strip_prefix('#').unwrap_or(&value);
    if matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(normalize_hex(hex));
    }
    if CSS_COLORS.contains(&value.as_str()) {
        return Some(value);
    }
    if gradient {
        let mut parts = value.split(',');
        let angle = parts.next()?;
        let digits = angle.strip_prefix('-').unwrap_or(angle);
        if digits.is_empty() || digits.len() > 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let stops: Vec<&str> = parts.collect();
        let valid = stops.len() >= 2
            && stops.len() <= 8
            && stops.iter().all(|stop| {
                (3..=8).contains(&stop.len()) && stop.bytes().all(|b| b.is_ascii_hexdigit())
            });
        return valid.then_some(value);
    }
    None
}

/// `rgb`, `rgba`, `rrggbb` or `rrggbbaa` as `#rrggbb`, `rgba(...)` or
/// `transparent`.
fn normalize_hex(hex: &str) -> String {
    let full: String = if hex.len() <= 4 {
        hex.chars().flat_map(|c| [c, c]).collect()
    } else {
        hex.to_owned()
    };
    if full.len() == 8 {
        let byte =
            |range: std::ops::Range<usize>| u8::from_str_radix(&full[range], 16).unwrap_or(0);
        let alpha = byte(6..8);
        if alpha == 0 {
            return "transparent".to_owned();
        }
        return format!(
            "rgba({},{},{},{:.2})",
            byte(0..2),
            byte(2..4),
            byte(4..6),
            f64::from(alpha) / 255.0
        );
    }
    format!("#{full}")
}

impl StreakOptions {
    /// How many of the three columns are shown.
    pub fn columns(&self) -> u32 {
        u32::from(!self.hide_total_contributions)
            + u32::from(!self.hide_current_streak)
            + u32::from(!self.hide_longest_streak)
    }

    /// Card width in pixels: at least 100 per column.
    pub fn card_width(&self) -> u32 {
        self.width
            .unwrap_or(DEFAULT_WIDTH)
            .clamp(100 * self.columns().max(1), MAX_WIDTH)
    }

    /// Card height in pixels.
    pub fn card_height(&self) -> u32 {
        self.height
            .unwrap_or(DEFAULT_HEIGHT)
            .clamp(MIN_HEIGHT, MAX_HEIGHT)
    }

    /// Reads a URL query string such as `theme=radical&mode=weekly`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        Self::from_pairs(form_urlencoded::parse(query.as_bytes()))
    }

    /// Reads the parameters. Names are case-insensitive, empty values count as
    /// unset and names this card does not know are ignored, so `user`, `animate`
    /// and cache-busting parameters can sit in the same query. The color names
    /// can be written `currStreakNum` or `curr_streak_num`.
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
            let name = key.as_ref().to_ascii_lowercase();
            match name.as_str() {
                "theme" => {
                    options.theme = StreakTheme::parse(value).ok_or_else(|| {
                        invalid("theme", value, &format!("use {}", StreakTheme::id_list()))
                    })?;
                }
                "mode" => {
                    options.mode = match value.to_ascii_lowercase().as_str() {
                        "daily" => StreakMode::Daily,
                        "weekly" => StreakMode::Weekly,
                        _ => return Err(invalid("mode", value, "use daily or weekly")),
                    };
                }
                "starting_year" => {
                    let year = value
                        .parse::<i32>()
                        .ok()
                        .filter(|year| (1970..=2100).contains(year))
                        .ok_or_else(|| {
                            invalid("starting_year", value, "use a year such as 2019")
                        })?;
                    options.starting_year = Some(year);
                }
                "exclude_days" => {
                    options.exclude_days = value
                        .split(',')
                        .filter(|day| !day.trim().is_empty())
                        .map(|day| {
                            weekday(day).ok_or_else(|| {
                                invalid(
                                    "exclude_days",
                                    day,
                                    "use Sun, Mon, Tue, Wed, Thu, Fri or Sat",
                                )
                            })
                        })
                        .collect::<Result<_, _>>()?;
                }
                "hide_total_contributions" => {
                    options.hide_total_contributions = flag("hide_total_contributions", value)?;
                }
                "hide_current_streak" => {
                    options.hide_current_streak = flag("hide_current_streak", value)?;
                }
                "hide_longest_streak" => {
                    options.hide_longest_streak = flag("hide_longest_streak", value)?;
                }
                "short_numbers" => options.short_numbers = flag("short_numbers", value)?,
                "card_width" => {
                    options.width = Some(value.parse::<u32>().map_err(|_| {
                        invalid("card_width", value, "use a number of pixels, such as 495")
                    })?);
                }
                "card_height" => {
                    options.height = Some(value.parse::<u32>().map_err(|_| {
                        invalid("card_height", value, "use a number of pixels, such as 195")
                    })?);
                }
                "border_radius" => {
                    options.border_radius = value
                        .parse::<f64>()
                        .ok()
                        .filter(|radius| radius.is_finite() && (0.0..=50.0).contains(radius))
                        .ok_or_else(|| {
                            invalid("border_radius", value, "use a number from 0 to 50")
                        })?;
                }
                "hide_border" => options.hide_border = flag("hide_border", value)?,
                "date_format" => {
                    options.date_format = Some(value.chars().take(MAX_FORMAT).collect());
                }
                other => {
                    // Color names: `currStreakNum` and `curr_streak_num` are the same.
                    let key = other.replace('_', "");
                    let colors = &mut options.colors;
                    let (slot, gradient, label) = match key.as_str() {
                        "background" => (&mut colors.background, true, "background"),
                        "border" => (&mut colors.border, false, "border"),
                        "stroke" => (&mut colors.stroke, false, "stroke"),
                        "ring" => (&mut colors.ring, false, "ring"),
                        "fire" => (&mut colors.fire, false, "fire"),
                        "currstreaknum" => (&mut colors.curr_streak_num, false, "currStreakNum"),
                        "sidenums" => (&mut colors.side_nums, false, "sideNums"),
                        "currstreaklabel" => {
                            (&mut colors.curr_streak_label, false, "currStreakLabel")
                        }
                        "sidelabels" => (&mut colors.side_labels, false, "sideLabels"),
                        "dates" => (&mut colors.dates, false, "dates"),
                        "excludedayslabel" => {
                            (&mut colors.exclude_days_label, false, "excludeDaysLabel")
                        }
                        _ => continue,
                    };
                    let hint = if gradient {
                        "use hex such as 0d1117, a CSS color name, or a gradient angle,hex,hex"
                    } else {
                        "use hex such as ff8800 or a CSS color name"
                    };
                    *slot = Some(
                        css_color(value, gradient).ok_or_else(|| invalid(label, value, hint))?,
                    );
                }
            }
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(query: &str) -> StreakOptions {
        StreakOptions::from_query(query).unwrap()
    }

    #[test]
    fn nothing_given_is_the_default() {
        assert_eq!(parse(""), StreakOptions::default());
        assert_eq!(
            parse("user=octocat&animate=false&size=large&v=2&theme="),
            StreakOptions::default()
        );
        let options = StreakOptions::default();
        assert_eq!((options.card_width(), options.card_height()), (495, 195));
        assert_eq!(options.columns(), 3);
    }

    #[test]
    fn theme_mode_and_year() {
        assert_eq!(parse("theme=Radical").theme.id, "radical");
        assert_eq!(parse("theme=tokyonight").theme.id, "tokyonight");
        let error = StreakOptions::from_query("theme=nope")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("nope") && error.contains("radical"),
            "{error}"
        );
        assert_eq!(parse("mode=WEEKLY").mode, StreakMode::Weekly);
        assert!(StreakOptions::from_query("mode=hourly").is_err());
        assert_eq!(parse("starting_year=2019").starting_year, Some(2019));
        assert!(StreakOptions::from_query("starting_year=1800").is_err());
        assert!(StreakOptions::from_query("starting_year=abc").is_err());
    }

    #[test]
    fn excluded_days_accept_short_and_long_names() {
        assert_eq!(
            parse("exclude_days=Sun,saturday,%20Wed%20").exclude_days,
            [Weekday::Sun, Weekday::Sat, Weekday::Wed]
        );
        assert!(StreakOptions::from_query("exclude_days=Funday").is_err());
    }

    #[test]
    fn columns_decide_the_smallest_width() {
        let options = parse("hide_total_contributions=true&card_width=100");
        assert_eq!(options.columns(), 2);
        assert_eq!(options.card_width(), 200);
        assert_eq!(parse("card_width=100").card_width(), 300);
        assert_eq!(parse("card_width=700").card_width(), 700);
        assert_eq!(parse("card_width=99999").card_width(), MAX_WIDTH);
        assert_eq!(parse("card_height=50").card_height(), 170);
        assert!(StreakOptions::from_query("card_width=wide").is_err());
        assert!(StreakOptions::from_query("hide_border=maybe").is_err());
        assert!(parse("hide_border=true&short_numbers=1").short_numbers);
        assert!(StreakOptions::from_query("border_radius=51").is_err());
    }

    #[test]
    fn colors_are_checked_and_normalized() {
        let options = parse("background=0D1117&ring=%23FB8C00&fire=red&dates=0f08&border=00000000");
        assert_eq!(options.colors.background.as_deref(), Some("#0d1117"));
        assert_eq!(options.colors.ring.as_deref(), Some("#fb8c00"));
        assert_eq!(options.colors.fire.as_deref(), Some("red"));
        assert_eq!(options.colors.dates.as_deref(), Some("rgba(0,255,0,0.53)"));
        assert_eq!(options.colors.border.as_deref(), Some("transparent"));
        // Either spelling of the camelCase names.
        let both = parse("currStreakNum=fff&side_nums=000&EXCLUDEDAYSLABEL=ccc");
        assert_eq!(both.colors.curr_streak_num.as_deref(), Some("#ffffff"));
        assert_eq!(both.colors.side_nums.as_deref(), Some("#000000"));
        assert_eq!(both.colors.exclude_days_label.as_deref(), Some("#cccccc"));
        for bad in [
            "background=zzz",
            "fire=not-a-color",
            "ring=12345",
            "dates=%22onload%3D1",
        ] {
            assert!(StreakOptions::from_query(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_the_background_can_be_a_gradient() {
        let options = parse("background=45,8A2386,E94056,F27120");
        assert_eq!(
            options.colors.background.as_deref(),
            Some("45,8a2386,e94056,f27120")
        );
        assert!(StreakOptions::from_query("background=45,8a2386,e94056").is_ok());
        assert!(StreakOptions::from_query("background=45,8a2386").is_err());
        assert!(StreakOptions::from_query("background=45,8a2386,zz").is_err());
        assert!(StreakOptions::from_query("background=45").is_err());
        assert!(StreakOptions::from_query("fire=45,8a2386,e94056").is_err());
    }

    #[test]
    fn the_date_format_is_cut_to_a_sane_length() {
        assert_eq!(
            parse("date_format=M%20j").date_format.as_deref(),
            Some("M j")
        );
        assert_eq!(
            parse(&format!("date_format={}", "d".repeat(500)))
                .date_format
                .unwrap()
                .len(),
            MAX_FORMAT
        );
    }
}
