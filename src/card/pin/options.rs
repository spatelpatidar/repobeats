//! Options of the pin card, read from a URL query or the `pin_options` action
//! input. The names follow
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats).
//!
//! | Name | Meaning | Default |
//! |------|---------|---------|
//! | `theme` | One of the card's own themes, see [`super::PIN_THEMES`] | `default-repocard` |
//! | `show_owner` | `owner/name` as the title instead of `name` | `false` |
//! | `hide_border` | Leave the border out | `false` |
//! | `description_lines_count` | Lines of description. Any number is read as 1 to 3, and anything that is not a number as 1 | as many as it needs, up to 3 |
//! | `card_height` | Card height in pixels, 100 to 1000. The card is as tall as its text needs when left out, and a value below that is raised to 10 pixels under it. The footer stays at the bottom | as tall as the text needs |
//! | `border_radius` | Corner radius. Something that is not a number of 0 or more is left out | 4.5 |
//! | `locale` | The language of the Template and Archived badges, one of the 46 of github-readme-stats | `en` |
//! | `title_color`, `icon_color`, `text_color`, `bg_color`, `border_color` | Replace one color of the theme: hex (3, 4, 6 or 8 digits). `bg_color` can be a gradient `angle,hex,hex`. A value that is not a color is left out | theme |
//!
//! Like github-readme-stats, a wrong number or color does not stop the card:
//! the card is drawn with the default instead, so an image in a README does
//! not break over a typo. A wrong `theme` or `locale` is an error, as there.
//!
//! `animate` and `disable_animations` are read with the other cards' options
//! (see [`crate::card::CardOptions`]), not here.

use super::{
    locale::{locale_list, parse_locale},
    theme::PinTheme,
};
use crate::params::{ParamError, invalid, parse_bool};

/// The card is this wide, in pixels. github-readme-stats draws it at 400 too.
pub const PIN_CARD_WIDTH: u32 = 400;
/// Most lines of description.
pub const MAX_DESCRIPTION_LINES: u32 = 3;
/// The corner radius when none is given.
const DEFAULT_BORDER_RADIUS: f64 = 4.5;
/// `card_height` is read as a number of pixels from this to [`MAX_CARD_HEIGHT`].
pub const MIN_CARD_HEIGHT: u32 = 100;
pub const MAX_CARD_HEIGHT: u32 = 1_000;
/// How many pixels under the height its text needs a card may be made.
const HEIGHT_SHRINK: u32 = 10;

/// `description_lines_count` as github-readme-stats reads it: the number at the
/// start of the text (`parseInt`), kept between 1 and 3. Text that is not a
/// number counts as 1.
fn description_lines(value: &str) -> u32 {
    let value = value.trim();
    let negative = value.starts_with('-');
    let digits: String = value
        .trim_start_matches(['-', '+'])
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() || negative {
        return 1;
    }
    let count = digits.parse::<u64>().unwrap_or(u64::MAX);
    count.clamp(1, u64::from(MAX_DESCRIPTION_LINES)) as u32
}

/// Colors given in the query. Each replaces that color of the theme. Values
/// are CSS text that is safe to put in an SVG attribute.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PinColors {
    pub title: Option<String>,
    pub icon: Option<String>,
    pub text: Option<String>,
    pub background: Option<String>,
    pub border: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PinOptions {
    pub theme: PinTheme,
    pub show_owner: bool,
    pub hide_border: bool,
    /// `None` fits the description, up to [`MAX_DESCRIPTION_LINES`].
    pub description_lines: Option<u32>,
    pub border_radius: f64,
    /// `card_height`, in pixels, or `None` for the height the text needs.
    pub card_height: Option<u32>,
    /// The language of the badges, one of the 46 of github-readme-stats.
    pub locale: &'static str,
    pub colors: PinColors,
}

impl PinOptions {
    /// The height of the card: `card_height` when given, but not lower than
    /// `natural` (the height its text needs) minus `HEIGHT_SHRINK` pixels, so the
    /// footer cannot run into the description.
    pub fn height(&self, natural: u32) -> u32 {
        self.card_height.map_or(natural, |height| {
            height.max(natural.saturating_sub(HEIGHT_SHRINK))
        })
    }
}

impl Default for PinOptions {
    fn default() -> Self {
        Self {
            theme: PinTheme::default(),
            show_owner: false,
            hide_border: false,
            description_lines: None,
            border_radius: DEFAULT_BORDER_RADIUS,
            card_height: None,
            locale: "en",
            colors: PinColors::default(),
        }
    }
}

/// A color as CSS text, or `None` when it is not one the card accepts. Hex
/// colors of 3, 4, 6 or 8 digits (with or without `#`) are accepted, and so is
/// a gradient `angle,hex,hex,...` when `gradient` is true.
fn css_color(value: &str, gradient: bool) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    let hex = value.strip_prefix('#').unwrap_or(&value);
    if matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(normalize_hex(hex));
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
                matches!(stop.len(), 3 | 4 | 6 | 8) && stop.bytes().all(|b| b.is_ascii_hexdigit())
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

impl PinOptions {
    /// Reads a URL query string such as `theme=radical&show_owner=true`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        Self::from_pairs(form_urlencoded::parse(query.as_bytes()))
    }

    /// Reads the parameters. Names are case-insensitive, empty values count as
    /// unset and names this card does not know are ignored, so `username`,
    /// `repo`, `animate` and cache-busting parameters can sit in the same
    /// query.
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
                    options.theme = PinTheme::parse(value).ok_or_else(|| {
                        invalid("theme", value, &format!("use {}", PinTheme::id_list()))
                    })?;
                }
                "show_owner" => options.show_owner = parse_bool("show_owner", value)?,
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                "description_lines_count" => {
                    options.description_lines = Some(description_lines(value));
                }
                "card_height" => {
                    // Like `border_radius`: a value that is not a number is left out.
                    if let Ok(height) = value.parse::<u32>() {
                        options.card_height = Some(height.clamp(MIN_CARD_HEIGHT, MAX_CARD_HEIGHT));
                    }
                }
                "border_radius" => {
                    if let Some(radius) = value
                        .parse::<f64>()
                        .ok()
                        .filter(|radius| radius.is_finite() && *radius >= 0.0)
                    {
                        options.border_radius = radius;
                    }
                }
                "locale" => {
                    options.locale = parse_locale(value).ok_or_else(|| {
                        invalid("locale", value, &format!("use {}", locale_list()))
                    })?;
                }
                other => {
                    let colors = &mut options.colors;
                    let (slot, gradient) = match other {
                        "title_color" => (&mut colors.title, false),
                        "icon_color" => (&mut colors.icon, false),
                        "text_color" => (&mut colors.text, false),
                        "bg_color" => (&mut colors.background, true),
                        "border_color" => (&mut colors.border, false),
                        _ => continue,
                    };
                    // Not a color: leave it out, so the theme's color stays.
                    if let Some(color) = css_color(value, gradient) {
                        *slot = Some(color);
                    }
                }
            }
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(query: &str) -> PinOptions {
        PinOptions::from_query(query).unwrap()
    }

    #[test]
    fn nothing_given_is_the_default() {
        assert_eq!(parse(""), PinOptions::default());
        assert_eq!(
            parse("username=octocat&repo=hello&animate=false&size=large&v=2&theme="),
            PinOptions::default()
        );
        let options = PinOptions::default();
        assert_eq!(options.theme.id, "default-repocard");
        assert!(!options.show_owner && !options.hide_border);
        assert_eq!(options.description_lines, None);
    }

    #[test]
    fn theme_is_read_from_its_own_list() {
        assert_eq!(parse("theme=Radical").theme.id, "radical");
        assert_eq!(parse("theme=github_dark").theme.id, "github-dark");
        assert_eq!(parse("theme=default_repocard").theme.id, "default-repocard");
        let error = PinOptions::from_query("theme=nope")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("nope") && error.contains("radical"),
            "{error}"
        );
    }

    #[test]
    fn flags_are_checked() {
        assert!(parse("show_owner=true&hide_border=1").show_owner);
        assert!(parse("hide_border=yes").hide_border);
        assert!(PinOptions::from_query("show_owner=maybe").is_err());
    }

    #[test]
    fn numbers_are_read_like_the_original_reads_them() {
        let lines = |query: &str| parse(query).description_lines;
        assert_eq!(lines("description_lines_count=2"), Some(2));
        // clampValue(value, 1, 3): out of range is pulled in, not refused
        assert_eq!(lines("description_lines_count=0"), Some(1));
        assert_eq!(lines("description_lines_count=-4"), Some(1));
        assert_eq!(lines("description_lines_count=4"), Some(3));
        assert_eq!(
            lines("description_lines_count=99999999999999999999999"),
            Some(3)
        );
        // parseInt reads the digits at the start; text without any is 1
        assert_eq!(lines("description_lines_count=2abc"), Some(2));
        assert_eq!(lines("description_lines_count=x"), Some(1));
        // empty means not given
        assert_eq!(lines("description_lines_count="), None);

        assert_eq!(parse("border_radius=10").border_radius, 10.0);
        assert_eq!(parse("border_radius=80").border_radius, 80.0);
        assert_eq!(parse("border_radius=NaN").border_radius, 4.5);
        assert_eq!(parse("border_radius=-3").border_radius, 4.5);
        assert_eq!(parse("border_radius=abc").border_radius, 4.5);
    }

    #[test]
    fn locale_is_one_of_the_originals() {
        assert_eq!(parse("").locale, "en");
        assert_eq!(parse("locale=EN").locale, "en");
        assert_eq!(parse("locale=PT-BR").locale, "pt-br");
        assert_eq!(parse("locale=de").locale, "de");
        let error = PinOptions::from_query("locale=xx").unwrap_err().to_string();
        assert!(error.contains("xx") && error.contains("pt-br"), "{error}");
    }

    #[test]
    fn colors_are_normalized() {
        let options = parse("title_color=FFF&bg_color=ffffff00&icon_color=%23ff8800");
        assert_eq!(options.colors.title.as_deref(), Some("#ffffff"));
        assert_eq!(options.colors.background.as_deref(), Some("transparent"));
        assert_eq!(options.colors.icon.as_deref(), Some("#ff8800"));
        assert_eq!(
            parse("bg_color=35,4158d0,c850c0")
                .colors
                .background
                .as_deref(),
            Some("35,4158d0,c850c0")
        );
    }

    #[test]
    fn a_value_that_is_not_a_color_is_left_out() {
        // like the original, the theme's color stays and the card is drawn
        for query in [
            "title_color=red",
            "title_color=1,2,3",
            "bg_color=35,4158d0",
            // a gradient is for the background only
            "text_color=35,4158d0,c850c0",
            "border_color=xyz",
        ] {
            assert_eq!(parse(query).colors, PinColors::default(), "{query}");
        }
        // a good color next to a bad one is kept
        let options = parse("title_color=nope&icon_color=ff8800");
        assert_eq!(options.colors.title, None);
        assert_eq!(options.colors.icon.as_deref(), Some("#ff8800"));
    }
    #[test]
    fn card_height_is_read_in_pixels() {
        assert_eq!(parse("").card_height, None);
        assert_eq!(parse("card_height=200").card_height, Some(200));
        assert_eq!(parse("card_height=5").card_height, Some(100));
        assert_eq!(parse("card_height=99999").card_height, Some(1000));
        // not a number: left out, like border_radius
        assert_eq!(parse("card_height=abc").card_height, None);
        assert_eq!(parse("card_height=-20").card_height, None);
    }

    #[test]
    fn height_never_gets_too_low_for_the_text() {
        let options = |query: &str| PinOptions::from_query(query).unwrap();
        assert_eq!(options("").height(120), 120);
        assert_eq!(options("card_height=300").height(120), 300);
        assert_eq!(options("card_height=115").height(120), 115);
        assert_eq!(options("card_height=100").height(168), 158);
    }
}
