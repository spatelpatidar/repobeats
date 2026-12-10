//! Helpers shared by the contributors and overview cards.
//!
//! These share the palette, fonts and panel style of the activity card and
//! scale with `size` like it does. All dynamic text goes through `label`, which
//! escapes it.

use chrono::{DateTime, Utc};
use svg::{
    Document,
    node::{
        Blob,
        element::{Rectangle, Style, Text},
    },
};

use super::{CardOptions, Palette, background_defs, color_comment, style};

pub(crate) const WIDTH: u32 = 814;
pub(crate) const INNER: u32 = 813;

/// Wraps `body` in an SVG whose pixel size follows `options.size` and whose
/// height follows the content (`view_height` in the 814-wide coordinate space).
/// `theme` is the id of the card's theme, named in a comment.
pub(crate) fn finish(
    body: String,
    view_height: u32,
    options: CardOptions,
    theme: &str,
    palette: &Palette,
) -> String {
    let comment = color_comment(&options, theme);
    finish_with(body, view_height, options, palette, comment)
}

/// [`finish`] with the comment that names the theme chosen by the caller.
pub(crate) fn finish_with(
    body: String,
    view_height: u32,
    options: CardOptions,
    palette: &Palette,
    comment: svg::node::Comment,
) -> String {
    let (width, _) = options.size.dimensions();
    let height = (f64::from(width) * f64::from(view_height) / f64::from(WIDTH)).round() as u32;
    Document::new()
        .set("width", width)
        .set("height", height)
        .set("viewBox", (0, 0, WIDTH, view_height))
        .set("fill", "none")
        .add(comment)
        .add(Style::new(style(options.animate)))
        .add(Blob::new(background_defs(&options.style)))
        .add(
            Rectangle::new()
                .set("x", 0.5)
                .set("y", 0.5)
                .set("width", INNER)
                .set("height", view_height.saturating_sub(1))
                .set("fill", palette.background.to_string()),
        )
        .add(Blob::new(body))
        .to_string()
}

pub(crate) struct Label<'a> {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) class: &'a str,
    pub(crate) fill: &'a str,
    pub(crate) end: bool,
    pub(crate) size: Option<u32>,
}

pub(crate) fn label(svg: &mut String, spec: Label<'_>, content: impl Into<String>) {
    let mut text = Text::new(content.into())
        .set("x", spec.x)
        .set("y", spec.y)
        .set("class", spec.class)
        .set("fill", spec.fill);
    if spec.end {
        text = text.set("text-anchor", "end");
    }
    if let Some(size) = spec.size {
        text = text.set("font-size", size);
    }
    svg.push_str(&text.to_string());
}

pub(crate) fn plain<'a>(x: u32, y: u32, class: &'a str, fill: &'a str) -> Label<'a> {
    Label {
        x,
        y,
        class,
        fill,
        end: false,
        size: None,
    }
}

pub(crate) fn ellipsize(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        format!(
            "{}…",
            text.chars().take(max - 1).collect::<String>().trim_end()
        )
    }
}

/// 950 -> "950", 1_234 -> "1.2k", 12_345 -> "12.3k", 1_250_000 -> "1.3M".
pub(crate) fn compact(value: u64) -> String {
    fn one_decimal(number: f64, suffix: &str) -> String {
        let text = format!("{number:.1}");
        format!("{}{suffix}", text.strip_suffix(".0").unwrap_or(&text))
    }
    match value {
        0..=999 => value.to_string(),
        1_000..=999_949 => one_decimal(value as f64 / 1_000.0, "k"),
        _ => one_decimal(value as f64 / 1_000_000.0, "M"),
    }
}

pub(crate) fn relative(from: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let days = (now - from).num_days();
    match days {
        i64::MIN..=0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        2..=59 => format!("{days} days ago"),
        60..=729 => format!("{} months ago", days / 30),
        _ => format!("{} years ago", days / 365),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compacts_numbers() {
        assert_eq!(compact(0), "0");
        assert_eq!(compact(999), "999");
        assert_eq!(compact(1_000), "1k");
        assert_eq!(compact(1_234), "1.2k");
        assert_eq!(compact(12_345), "12.3k");
        assert_eq!(compact(999_949), "999.9k");
        assert_eq!(compact(1_260_000), "1.3M");
    }

    #[test]
    fn ellipsizes_on_character_boundaries() {
        assert_eq!(ellipsize("short", 10), "short");
        assert_eq!(ellipsize("abcdefghij", 5), "abcd…");
        assert_eq!(ellipsize("ééééééé", 4), "ééé…");
    }
}
