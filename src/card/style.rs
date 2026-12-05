//! Per-part colors for the activity, contributors and overview cards: the
//! options of their Advanced section.
//!
//! Each part that is set replaces that color of the theme (or of a `colors`
//! list). Parts that are not set keep it. The values are read from the same
//! query as the other options, by [`CardStyle::set`].
//!
//! | Name | Part |
//! |------|------|
//! | `bg_color` | Card background: hex, `transparent`, or a gradient `angle,hex,hex` (up to four colors) |
//! | `border_color` | Border of the panels |
//! | `panel_color` | Fill of the panels |
//! | `title_color` | Heading and header icon |
//! | `text_color` | Values and labels |
//! | `muted_color` | Captions, subtitles and dates |
//! | `primary_color` | Issues series, top contributor bars, first tiles |
//! | `secondary_color` | Pull requests series, second tiles |
//! | `tertiary_color` | Pushes series, third tiles |

use super::{
    colors::Rgb,
    fill::{FILL_HINT, Fill},
};
use crate::params::{ParamError, invalid};

/// The names [`CardStyle::set`] reads, in the order of the Advanced menu.
pub const STYLE_PARAMS: [&str; 9] = [
    "bg_color",
    "border_color",
    "panel_color",
    "title_color",
    "text_color",
    "muted_color",
    "primary_color",
    "secondary_color",
    "tertiary_color",
];

const HEX: &str = "use a hex color such as 58a6ff or #58a6ff";

/// The colors set one by one. `None` keeps the color of the theme.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct CardStyle {
    pub background: Option<Fill>,
    pub border: Option<Rgb>,
    pub panel: Option<Rgb>,
    pub title: Option<Rgb>,
    pub text: Option<Rgb>,
    pub muted: Option<Rgb>,
    pub primary: Option<Rgb>,
    pub secondary: Option<Rgb>,
    pub tertiary: Option<Rgb>,
}

impl CardStyle {
    /// Reads one parameter. `Ok(true)` when `name` is one of [`STYLE_PARAMS`]
    /// (case-insensitive) and the value was read, `Ok(false)` for any other
    /// name, so the caller can go on with its own options.
    pub fn set(&mut self, name: &str, value: &str) -> Result<bool, ParamError> {
        let name = name.to_ascii_lowercase();
        let value = value.trim();
        let hex = |name: &'static str| Rgb::parse(value).ok_or_else(|| invalid(name, value, HEX));
        match name.as_str() {
            "bg_color" => {
                self.background =
                    Some(Fill::parse(value).ok_or_else(|| invalid("bg_color", value, FILL_HINT))?);
            }
            "border_color" => self.border = Some(hex("border_color")?),
            "panel_color" => self.panel = Some(hex("panel_color")?),
            "title_color" => self.title = Some(hex("title_color")?),
            "text_color" => self.text = Some(hex("text_color")?),
            "muted_color" => self.muted = Some(hex("muted_color")?),
            "primary_color" => self.primary = Some(hex("primary_color")?),
            "secondary_color" => self.secondary = Some(hex("secondary_color")?),
            "tertiary_color" => self.tertiary = Some(hex("tertiary_color")?),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Reads a query string such as `bg_color=45,0d1117,161b22&title_color=ff7b72`.
    /// Names that are not colors are ignored.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        let mut style = Self::default();
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            if !value.trim().is_empty() {
                style.set(&key, &value)?;
            }
        }
        Ok(style)
    }

    /// True when nothing is set.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_read() {
        let mut style = CardStyle::default();
        for name in STYLE_PARAMS {
            let value = if name == "bg_color" {
                "45,fff,000"
            } else {
                "ff8800"
            };
            assert_eq!(style.set(name, value), Ok(true), "{name}");
        }
        assert_eq!(style.title, Some(Rgb(255, 136, 0)));
        assert!(matches!(style.background, Some(Fill::Gradient(_))));
        assert_eq!(style.set("theme", "dark"), Ok(false));
    }

    #[test]
    fn a_query_is_read_and_other_names_are_ignored() {
        let style = CardStyle::from_query(
            "repo=a/b&theme=dark&TEXT_COLOR=%23fff&muted_color=&bg_color=transparent",
        )
        .unwrap();
        assert_eq!(style.text, Some(Rgb(255, 255, 255)));
        assert_eq!(style.muted, None);
        assert_eq!(style.background, Some(Fill::Transparent));
        assert!(CardStyle::from_query("repo=a/b").unwrap().is_empty());
    }

    #[test]
    fn a_wrong_color_is_an_error_that_says_what_to_use() {
        let error = CardStyle::from_query("title_color=red")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("title_color") && error.contains("hex"),
            "{error}"
        );
        let error = CardStyle::from_query("bg_color=45,fff")
            .unwrap_err()
            .to_string();
        assert!(error.contains("gradient"), "{error}");
    }
}
