//! Options of the pin card, read from a URL query or the `pin_options` action
//! input. The names follow
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats).
//!
//! | Name | Meaning | Default |
//! |------|---------|---------|
//! | `theme` | One of the card's own themes, see [`super::PIN_THEMES`] | `default-repocard` |
//! | `show_owner` | `owner/name` as the title instead of `name` | `false` |
//! | `hide_border` | Leave the border out | `false` |
//! | `description_lines_count` | Lines of description, 1 to 3 | as many as it needs, up to 3 |
//! | `border_radius` | Corner radius, 0 to 50 | 4.5 |
//! | `locale` | Only `en` is available | `en` |
//! | `title_color`, `icon_color`, `text_color`, `bg_color`, `border_color` | Replace one color of the theme: hex (3, 4, 6 or 8 digits). `bg_color` can be a gradient `angle,hex,hex` | theme |
//!
//! `animate` and `disable_animations` are read with the other cards' options
//! (see [`crate::card::CardOptions`]), not here.

use super::theme::PinTheme;
use crate::params::{ParamError, invalid, parse_bool};

/// The card is this wide, in pixels. github-readme-stats draws it at 400 too.
pub const PIN_CARD_WIDTH: u32 = 400;
/// Most lines of description.
pub const MAX_DESCRIPTION_LINES: u32 = 3;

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
    pub colors: PinColors,
}

impl Default for PinOptions {
    fn default() -> Self {
        Self {
            theme: PinTheme::default(),
            show_owner: false,
            hide_border: false,
            description_lines: None,
            border_radius: 4.5,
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
                    options.description_lines = Some(
                        value
                            .parse::<u32>()
                            .ok()
                            .filter(|lines| (1..=MAX_DESCRIPTION_LINES).contains(lines))
                            .ok_or_else(|| {
                                invalid("description_lines_count", value, "use 1, 2 or 3")
                            })?,
                    );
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
                "locale" => {
                    if !value.eq_ignore_ascii_case("en") {
                        return Err(invalid("locale", value, "only en is available"));
                    }
                }
                other => {
                    let colors = &mut options.colors;
                    let (slot, gradient, label) = match other {
                        "title_color" => (&mut colors.title, false, "title_color"),
                        "icon_color" => (&mut colors.icon, false, "icon_color"),
                        "text_color" => (&mut colors.text, false, "text_color"),
                        "bg_color" => (&mut colors.background, true, "bg_color"),
                        "border_color" => (&mut colors.border, false, "border_color"),
                        _ => continue,
                    };
                    let hint = if gradient {
                        "use hex such as 0d1117, or a gradient angle,hex,hex"
                    } else {
                        "use hex such as ff8800"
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
    fn flags_and_numbers_are_checked() {
        assert!(parse("show_owner=true&hide_border=1").show_owner);
        assert!(parse("hide_border=yes").hide_border);
        assert!(PinOptions::from_query("show_owner=maybe").is_err());
        assert_eq!(
            parse("description_lines_count=2").description_lines,
            Some(2)
        );
        assert!(PinOptions::from_query("description_lines_count=0").is_err());
        assert!(PinOptions::from_query("description_lines_count=4").is_err());
        assert!(PinOptions::from_query("description_lines_count=x").is_err());
        assert_eq!(parse("border_radius=10").border_radius, 10.0);
        assert!(PinOptions::from_query("border_radius=80").is_err());
        assert!(PinOptions::from_query("border_radius=NaN").is_err());
    }

    #[test]
    fn locale_is_english_only() {
        assert!(PinOptions::from_query("locale=EN").is_ok());
        assert!(PinOptions::from_query("locale=de").is_err());
    }

    #[test]
    fn colors_are_normalized_and_checked() {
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
        assert!(PinOptions::from_query("title_color=red").is_err());
        assert!(PinOptions::from_query("title_color=1,2,3").is_err());
        assert!(PinOptions::from_query("bg_color=35,4158d0").is_err());
        // a gradient is for the background only
        assert!(PinOptions::from_query("text_color=35,4158d0,c850c0").is_err());
    }
}
