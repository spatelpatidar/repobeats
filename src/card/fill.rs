//! A card background that is not one flat color: transparent, a solid color or
//! a linear gradient. The `bg_color` parameter of the cards with an Advanced
//! section reads it.
//!
//! A gradient is written `angle,hex,hex` like in github-readme-stats
//! (`35,4158d0,c850c0`), with up to four stops. The angle is in degrees and the
//! stops are spread evenly.

use std::fmt::Write as _;

use super::colors::Rgb;

/// The most stops a gradient can have.
pub const MAX_GRADIENT_STOPS: usize = 4;

/// A linear gradient: an angle in degrees and 2 to 4 colors.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Gradient {
    angle: i16,
    stops: [Rgb; MAX_GRADIENT_STOPS],
    len: u8,
}

impl Gradient {
    /// Reads `angle,hex,hex[,hex[,hex]]`. The angle is a whole number from
    /// -360 to 360. `None` for anything else.
    pub fn parse(value: &str) -> Option<Self> {
        let mut parts = value.split(',').map(str::trim);
        let angle = parts.next()?.parse::<i16>().ok()?;
        if !(-360..=360).contains(&angle) {
            return None;
        }
        let mut stops = [Rgb(0, 0, 0); MAX_GRADIENT_STOPS];
        let mut len = 0;
        for part in parts {
            if len == MAX_GRADIENT_STOPS {
                return None;
            }
            stops[len] = Rgb::parse(part)?;
            len += 1;
        }
        (len >= 2).then_some(Self {
            angle,
            stops,
            len: len as u8,
        })
    }

    pub fn angle(&self) -> i16 {
        self.angle
    }

    pub fn stops(&self) -> &[Rgb] {
        &self.stops[..usize::from(self.len)]
    }

    /// The `<defs>` that declare the gradient as `id`. Fill with `url(#id)`.
    pub fn defs(&self, id: &str) -> String {
        let stops = self.stops();
        let last = stops.len().saturating_sub(1).max(1) as f64;
        let mut markup = format!(
            "<defs><linearGradient id=\"{id}\" gradientTransform=\"rotate({})\" gradientUnits=\"userSpaceOnUse\">",
            self.angle
        );
        for (index, stop) in stops.iter().enumerate() {
            let offset = index as f64 * 100.0 / last;
            let _ = write!(
                markup,
                "<stop offset=\"{}%\" stop-color=\"{stop}\" />",
                offset.round()
            );
        }
        markup.push_str("</linearGradient></defs>");
        markup
    }
}

/// What a card background is made of.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Fill {
    Transparent,
    Solid(Rgb),
    Gradient(Gradient),
}

impl Fill {
    /// Reads `transparent`, a hex color, or a gradient (`angle,hex,hex`).
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if value.eq_ignore_ascii_case("transparent") {
            Some(Self::Transparent)
        } else if value.contains(',') {
            Gradient::parse(value).map(Self::Gradient)
        } else {
            Rgb::parse(value).map(Self::Solid)
        }
    }

    /// The `fill` attribute and the `<defs>` it needs (empty unless it is a
    /// gradient, which is declared as `id`).
    pub fn paint(&self, id: &str) -> (String, String) {
        match self {
            Self::Transparent => ("transparent".to_owned(), String::new()),
            Self::Solid(color) => (color.to_string(), String::new()),
            Self::Gradient(gradient) => (format!("url(#{id})"), gradient.defs(id)),
        }
    }
}

/// The message of an error for a `bg_color` that [`Fill::parse`] rejects.
pub const FILL_HINT: &str =
    "use a hex color such as 0d1117, transparent, or a gradient such as 45,4158d0,c850c0";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gradient_has_an_angle_and_two_to_four_colors() {
        let gradient = Gradient::parse("35,4158d0,c850c0,ffcc70").unwrap();
        assert_eq!(gradient.angle(), 35);
        assert_eq!(gradient.stops().len(), 3);
        assert_eq!(gradient.stops()[0], Rgb(0x41, 0x58, 0xd0));
        assert!(Gradient::parse("-90,#fff,#000").is_some());
        for bad in [
            "",
            "45",
            "45,fff",
            "x,fff,000",
            "361,fff,000",
            "45,fff,nope",
            "45,fff,000,111,222,333",
            "4.5,fff,000",
        ] {
            assert!(Gradient::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn defs_spread_the_stops_evenly() {
        let defs = Gradient::parse("35,4158d0,c850c0,ffcc70")
            .unwrap()
            .defs("bg");
        assert!(defs.contains("<linearGradient id=\"bg\" gradientTransform=\"rotate(35)\""));
        assert!(defs.contains("offset=\"0%\" stop-color=\"#4158d0\""));
        assert!(defs.contains("offset=\"50%\" stop-color=\"#c850c0\""));
        assert!(defs.contains("offset=\"100%\" stop-color=\"#ffcc70\""));
    }

    #[test]
    fn a_fill_is_transparent_solid_or_a_gradient() {
        assert_eq!(Fill::parse(" Transparent "), Some(Fill::Transparent));
        assert_eq!(Fill::parse("0d1117"), Some(Fill::Solid(Rgb(13, 17, 23))));
        assert!(matches!(Fill::parse("45,fff,000"), Some(Fill::Gradient(_))));
        assert_eq!(Fill::parse("red"), None);
        assert_eq!(Fill::parse("45,fff"), None);
        let (paint, defs) = Fill::parse("45,fff,000").unwrap().paint("bg");
        assert_eq!(paint, "url(#bg)");
        assert!(defs.starts_with("<defs>"));
        assert_eq!(
            Fill::Solid(Rgb(1, 2, 3)).paint("bg"),
            ("#010203".into(), String::new())
        );
    }
}
