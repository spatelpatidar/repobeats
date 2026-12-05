//! Options of the gist card, read from a URL query or the `gist_options` action
//! input. The names follow
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats).
//!
//! | Name | Meaning | Default |
//! |------|---------|---------|
//! | `theme` | One of the card's own themes, see [`super::GIST_THEMES`] | `default` |
//! | `show_owner` | `owner/file` as the title instead of `file` | `false` |
//! | `hide_border` | Leave the border out | `false` |
//! | `card_height` | Card height in pixels, 100 to 1000. The card is as tall as its text needs when left out, and a value below that is raised to 10 pixels under it. The footer stays at the bottom | as tall as the text needs |
//! | `border_radius` | Corner radius. Something that is not a number of 0 or more is left out | 4.5 |
//! | `locale` | Checked against the 46 languages of github-readme-stats. The card has no translated text, so it changes nothing, as there | `en` |
//! | `title_color`, `icon_color`, `text_color`, `bg_color`, `border_color` | Replace one color of the theme: hex (3, 4, 6 or 8 digits). `bg_color` can be a gradient `angle,hex,hex`. A value that is not a color is left out | theme |
//!
//! Like github-readme-stats, a wrong number or color does not stop the card:
//! the card is drawn with the default instead, so an image in a README does
//! not break over a typo. A wrong `theme` or `locale` is an error, as there.
//!
//! `animate` and `disable_animations` are read with the other cards' options
//! (see [`crate::card::CardOptions`]), not here.

use super::theme::GistTheme;
use crate::{
    card::pin::{locale_list, parse_locale},
    params::{ParamError, invalid, parse_bool},
};

/// The card is this wide, in pixels. github-readme-stats draws it at 400 too.
pub const GIST_CARD_WIDTH: u32 = 400;
/// Most lines of description. The gist card of github-readme-stats allows 10.
pub const GIST_MAX_DESCRIPTION_LINES: u32 = 10;
/// The corner radius when none is given.
const DEFAULT_BORDER_RADIUS: f64 = 4.5;
/// `card_height` is read as a number of pixels from this to [`MAX_CARD_HEIGHT`].
pub const MIN_CARD_HEIGHT: u32 = 100;
pub const MAX_CARD_HEIGHT: u32 = 1_000;
/// How many pixels under the height its text needs a card may be made.
const HEIGHT_SHRINK: u32 = 10;

/// Colors given in the query. Each replaces that color of the theme. Values
/// are CSS text that is safe to put in an SVG attribute.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GistColors {
    pub title: Option<String>,
    pub icon: Option<String>,
    pub text: Option<String>,
    pub background: Option<String>,
    pub border: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GistOptions {
    pub theme: GistTheme,
    pub show_owner: bool,
    pub hide_border: bool,
    pub border_radius: f64,
    /// `card_height`, in pixels, or `None` for the height the text needs.
    pub card_height: Option<u32>,
    /// Checked, not used: the gist card has no translated text.
    pub locale: &'static str,
    pub colors: GistColors,
}

impl GistOptions {
    /// The height of the card: `card_height` when given, but not lower than
    /// `natural` (the height its text needs) minus `HEIGHT_SHRINK` pixels, so the
    /// footer cannot run into the description.
    pub fn height(&self, natural: u32) -> u32 {
        self.card_height.map_or(natural, |height| {
            height.max(natural.saturating_sub(HEIGHT_SHRINK))
        })
    }
}

impl Default for GistOptions {
    fn default() -> Self {
        Self {
            theme: GistTheme::default(),
            show_owner: false,
            hide_border: false,
            border_radius: DEFAULT_BORDER_RADIUS,
            card_height: None,
            locale: "en",
            colors: GistColors::default(),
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

impl GistOptions {
    /// Reads a URL query string such as `theme=radical&show_owner=true`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        Self::from_pairs(form_urlencoded::parse(query.as_bytes()))
    }

    /// Reads the parameters. Names are case-insensitive, empty values count as
    /// unset and names this card does not know are ignored, so `id`,
    /// `animate` and cache-busting parameters can sit in the same query.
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
                    options.theme = GistTheme::parse(value).ok_or_else(|| {
                        invalid("theme", value, &format!("use {}", GistTheme::id_list()))
                    })?;
                }
                "show_owner" => options.show_owner = parse_bool("show_owner", value)?,
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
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

    fn parse(query: &str) -> GistOptions {
        GistOptions::from_query(query).unwrap()
    }

    #[test]
    fn nothing_given_is_the_default() {
        assert_eq!(parse(""), GistOptions::default());
        assert_eq!(
            parse("id=abc123&animate=false&size=large&v=2&theme="),
            GistOptions::default()
        );
        let options = GistOptions::default();
        assert_eq!(options.theme.id, "default");
        assert!(!options.show_owner && !options.hide_border);
        assert_eq!(options.border_radius, 4.5);
    }

    #[test]
    fn theme_is_read_from_its_own_list() {
        assert_eq!(parse("theme=Radical").theme.id, "radical");
        assert_eq!(parse("theme=github_dark").theme.id, "github-dark");
        assert_eq!(parse("theme=light").theme.id, "default");
        let error = GistOptions::from_query("theme=nope")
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
        assert!(GistOptions::from_query("show_owner=maybe").is_err());
    }

    #[test]
    fn border_radius_is_read_like_the_original_reads_it() {
        assert_eq!(parse("border_radius=10").border_radius, 10.0);
        assert_eq!(parse("border_radius=NaN").border_radius, 4.5);
        assert_eq!(parse("border_radius=-3").border_radius, 4.5);
        assert_eq!(parse("border_radius=abc").border_radius, 4.5);
    }

    #[test]
    fn locale_is_checked_against_the_originals() {
        assert_eq!(parse("").locale, "en");
        assert_eq!(parse("locale=PT-BR").locale, "pt-br");
        let error = GistOptions::from_query("locale=xx")
            .unwrap_err()
            .to_string();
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
        for query in [
            "title_color=red",
            "title_color=1,2,3",
            "bg_color=35,4158d0",
            "text_color=35,4158d0,c850c0",
            "border_color=xyz",
        ] {
            assert_eq!(parse(query).colors, GistColors::default(), "{query}");
        }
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
        let options = |query: &str| GistOptions::from_query(query).unwrap();
        assert_eq!(options("").height(120), 120);
        assert_eq!(options("card_height=300").height(120), 300);
        assert_eq!(options("card_height=115").height(120), 115);
        assert_eq!(options("card_height=100").height(168), 158);
    }
}
