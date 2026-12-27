//! The hero card: a portrait made of cells, the name as a dot-matrix banner,
//! a one-line description and the city.
//!
//! ```text
//! +------------------------------------------------------+
//! | portrait   . . . . . . . . . . . . . . . . . . . .   |
//! | of cells   . banner: the name in lit dots . . . . .   |
//! |            . . . . . . . . . . . . . . . . . . . .   |
//! |            description (up to two lines)             |
//! |            ■ city                                     |
//! +------------------------------------------------------+
//! ```
//!
//! The card is 814 units wide and 288 high; `size` scales it like the other
//! cards. Every piece of text goes through [`escape`].

use std::fmt::Write as _;

use super::{
    data::HeroData,
    font::{ROWS, lit_dots, text_columns},
    options::{HeroOptions, MAX_NAME},
    portrait::Portrait,
    theme::HeroTheme,
};
use crate::card::{CardOptions, render::ellipsize};

const WIDTH: f64 = 814.0;
const HEIGHT: f64 = 288.0;
const PAD: f64 = 24.0;
/// The portrait is a square of this side.
const PORTRAIT: f64 = 240.0;
const BANNER_HEIGHT: f64 = 165.0;
const MIN_BANNER_COLUMNS: usize = 27;
/// The smallest distance between the dots of the banner before a long name
/// is split into two lines.
const MIN_PITCH: f64 = 12.0;
/// Characters of one line of the description.
const LINE: usize = 60;

const MONO: &str =
    r#"ui-monospace,SFMono-Regular,"SF Mono",Menlo,Consolas,"Liberation Mono",monospace"#;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Splits `text` at spaces into at most two lines of `LINE` characters. What
/// does not fit is cut with an ellipsis.
fn wrap(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.next() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if candidate.chars().count() <= LINE {
            current = candidate;
            continue;
        }
        if current.is_empty() {
            // One word longer than a line.
            lines.push(ellipsize(word, LINE));
        } else {
            lines.push(std::mem::take(&mut current));
            current = word.to_owned();
        }
        if lines.len() == 2 {
            break;
        }
        if words.peek().is_none() && !current.is_empty() {
            break;
        }
    }
    if !current.is_empty() && lines.len() < 2 {
        lines.push(current);
    }
    lines.truncate(2);
    // Anything left over means the last line is cut.
    let used: usize = lines
        .iter()
        .map(|line| line.split_whitespace().count())
        .sum();
    if used < text.split_whitespace().count()
        && let Some(last) = lines.last_mut()
    {
        let trimmed = last.trim_end_matches('…').to_owned();
        *last = ellipsize(&format!("{trimmed} …"), LINE);
    }
    lines
}

/// The text of the banner: the name, cut to `MAX_NAME` characters. It is cut
/// without an ellipsis, since the dot font has none.
fn description_lines(data: &HeroData, options: &HeroOptions) -> Vec<String> {
    options
        .description
        .as_deref()
        .or(data.bio.as_deref())
        .map(wrap)
        .unwrap_or_default()
}

fn banner_text(data: &HeroData, options: &HeroOptions) -> String {
    let name = options
        .name
        .as_deref()
        .or(data.name.as_deref())
        .unwrap_or(&data.login);
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ");
    name.chars()
        .take(MAX_NAME)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// Rows of dots of a banner of `lines` lines: the font's rows, one row between
/// lines and a row of margin above and below.
fn banner_rows(lines: usize) -> usize {
    lines * ROWS + lines.saturating_sub(1) + 2
}

/// Columns of a banner: the widest line and a margin, never fewer than
/// `MIN_BANNER_COLUMNS`.
fn banner_columns(lines: &[String]) -> usize {
    let widest = lines
        .iter()
        .map(|line| text_columns(line))
        .max()
        .unwrap_or(0);
    (widest + 4).max(MIN_BANNER_COLUMNS)
}

/// The distance between dots, which is what the text size follows.
fn banner_pitch(lines: &[String], width: f64) -> f64 {
    (width / banner_columns(lines) as f64).min(BANNER_HEIGHT / banner_rows(lines.len()) as f64)
}

/// One line when the dots stay big enough, otherwise the name split in two at
/// the space that makes the dots biggest. A single long word stays one line.
fn banner_lines(text: &str, width: f64) -> Vec<String> {
    let single = vec![text.to_owned()];
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() < 2 || banner_pitch(&single, width) >= MIN_PITCH {
        return single;
    }
    let split = (1..words.len())
        .map(|at| vec![words[..at].join(" "), words[at..].join(" ")])
        .max_by(|a, b| banner_pitch(a, width).total_cmp(&banner_pitch(b, width)))
        .unwrap_or_else(|| single.clone());
    if banner_pitch(&split, width) > banner_pitch(&single, width) {
        split
    } else {
        single
    }
}

fn banner(
    svg: &mut String,
    lines: &[String],
    x: f64,
    y: f64,
    width: f64,
    theme: &HeroTheme,
    animate: bool,
) {
    let columns = banner_columns(lines);
    let rows = banner_rows(lines.len());
    let pitch = banner_pitch(lines, width);
    let size = pitch * 0.84;
    let radius = size * 0.14;
    let mut lit: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    for (index, line) in lines.iter().enumerate() {
        let offset = (columns - text_columns(line)) / 2;
        let first_row = 1 + index * (ROWS + 1);
        lit.extend(
            lit_dots(line)
                .into_iter()
                .map(|(row, column)| (row + first_row, column + offset)),
        );
    }
    let left = x + (width - pitch * columns as f64) / 2.0;
    let _ = write!(svg, r#"<g class="banner" fill="{}">"#, theme.dot_off);
    for row in 0..rows {
        for column in 0..columns {
            if lit.contains(&(row, column)) {
                continue;
            }
            let _ = write!(
                svg,
                r#"<rect x="{:.1}" y="{:.1}" width="{size:.1}" height="{size:.1}" rx="{radius:.1}"/>"#,
                left + pitch * column as f64,
                y + pitch * row as f64
            );
        }
    }
    svg.push_str("</g>");
    let _ = write!(svg, r#"<g fill="{}">"#, theme.accent);
    for row in 0..rows {
        for column in 0..columns {
            if !lit.contains(&(row, column)) {
                continue;
            }
            let delay = if animate {
                format!(
                    r#" class="dot" style="animation-delay:{}ms""#,
                    150 + column * 22
                )
            } else {
                String::new()
            };
            let _ = write!(
                svg,
                r#"<rect{delay} x="{:.1}" y="{:.1}" width="{size:.1}" height="{size:.1}" rx="{radius:.1}"/>"#,
                left + pitch * column as f64,
                y + pitch * row as f64
            );
        }
    }
    svg.push_str("</g>");
}

fn portrait(
    svg: &mut String,
    portrait: &Portrait,
    x: f64,
    y: f64,
    theme: &HeroTheme,
    animate: bool,
) {
    let pitch = PORTRAIT / portrait.cells as f64;
    let size = pitch * 0.88;
    let radius = size * 0.12;
    let _ = write!(svg, r#"<g class="portrait" fill="{}">"#, theme.dot_off);
    let cells = portrait.cells;
    // One group per diagonal, so the squares ripple in from the top left.
    for diagonal in 0..cells * 2 - 1 {
        if animate {
            let _ = write!(
                svg,
                r#"<g class="cell" style="animation-delay:{}ms">"#,
                diagonal * 20
            );
        } else {
            svg.push_str("<g>");
        }
        for row in 0..cells {
            let Some(column) = diagonal.checked_sub(row).filter(|column| *column < cells) else {
                continue;
            };
            let color = portrait.colors[row * cells + column];
            // A cell of the group's own color needs no fill of its own.
            let fill = if color == theme.dot_off {
                String::new()
            } else {
                format!(r#" fill="{color}""#)
            };
            let _ = write!(
                svg,
                r#"<rect{fill} x="{:.2}" y="{:.2}" width="{size:.2}" height="{size:.2}" rx="{radius:.2}"/>"#,
                x + pitch * column as f64,
                y + pitch * row as f64
            );
        }
        svg.push_str("</g>");
    }
    svg.push_str("</g>");
}

/// A square of `theme.dot_off` where the portrait would be, when the photo is
/// missing or is not an image.
fn blank(cells: usize, theme: &HeroTheme) -> Portrait {
    Portrait {
        cells,
        colors: vec![theme.dot_off; cells * cells],
    }
}

/// Draws the hero card.
pub fn render_hero(data: &HeroData, card: CardOptions, options: &HeroOptions) -> String {
    let theme = options.resolved_theme();
    let theme = &theme;
    let (width, _) = card.size.dimensions();
    let height = (f64::from(width) * HEIGHT / WIDTH).round();

    let column_x = if options.hide_portrait {
        PAD
    } else {
        PAD + PORTRAIT + 26.0
    };
    let column_width = WIDTH - PAD - column_x;

    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {WIDTH} {HEIGHT}" fill="none" role="img" aria-label="{}">"#,
        escape(&format!("{}'s profile card", data.login))
    );
    let _ = write!(
        svg,
        "<title>{}</title>",
        escape(&banner_text(data, options))
    );
    let _ = write!(svg, "<style>.m{{font-family:{MONO}}}.b{{font-weight:700}}");
    if card.animate {
        svg.push_str(
            ".dot{transform-box:fill-box;transform-origin:center;animation:pop 12s cubic-bezier(.2,.8,.2,1) infinite backwards}\
             @keyframes pop{0%{opacity:0;transform:scale(.4)}4%,93%{opacity:1;transform:scale(1)}97%,100%{opacity:0;transform:scale(.4)}}\
             .in{animation:rise .6s ease-out both}\
             @keyframes rise{from{opacity:0;transform:translateY(6px)}}\
             .cell{animation:cell 12s infinite backwards}\
             @keyframes cell{0%{opacity:0}4%,93%{opacity:1}97%,100%{opacity:0}}\
             @media (prefers-reduced-motion:reduce){*{animation:none!important}}",
        );
    }
    svg.push_str("</style>");

    let stroke = if options.hide_border {
        "none".to_owned()
    } else {
        theme.border.to_string()
    };
    let _ = write!(
        svg,
        r#"<rect x="0.5" y="0.5" width="{}" height="{}" rx="10" fill="{}" stroke="{stroke}"/>"#,
        WIDTH - 1.0,
        HEIGHT - 1.0,
        theme.panel
    );

    if !options.hide_portrait {
        let cells = match &data.avatar {
            Some(bytes) => {
                Portrait::from_bytes(bytes, options.cells, options.portrait_color, theme)
                    .unwrap_or_else(|_| blank(options.cells, theme))
            }
            None => blank(options.cells, theme),
        };
        portrait(&mut svg, &cells, PAD, PAD, theme, card.animate);
    }

    let lines = banner_lines(&banner_text(data, options), column_width);
    let banner_height = banner_pitch(&lines, column_width) * banner_rows(lines.len()) as f64;
    let description = description_lines(data, options);
    let location = options.location.as_deref().or(data.location.as_deref());

    // The banner and the text are one block, centered against the portrait, so
    // a short name does not leave a gap above the description.
    let first = banner_height + 30.0;
    let last = first + 20.0 * description.len().saturating_sub(1) as f64;
    let city = if description.is_empty() {
        first
    } else {
        last + 20.0
    } + 10.0;
    let bottom = match (location.is_some(), description.is_empty()) {
        (true, _) => city + 4.0,
        (false, false) => last + 4.0,
        (false, true) => banner_height,
    };
    let top = PAD + ((PORTRAIT - bottom) / 2.0).max(0.0);

    banner(
        &mut svg,
        &lines,
        column_x,
        top,
        column_width,
        theme,
        card.animate,
    );

    let _ = write!(svg, r#"<g class="in" style="animation-delay:500ms">"#);
    for (index, line) in description.iter().enumerate() {
        let _ = write!(
            svg,
            r#"<text class="m b" x="{column_x}" y="{:.1}" font-size="13" fill="{}">{}</text>"#,
            top + first + 20.0 * index as f64,
            theme.text,
            escape(line)
        );
    }
    if let Some(location) = location {
        let _ = write!(
            svg,
            r#"<rect x="{column_x}" y="{:.1}" width="8" height="8" rx="1.5" fill="{}"/><text class="m" x="{:.1}" y="{:.1}" font-size="12" fill="{}">{}</text>"#,
            top + city - 8.0,
            theme.accent,
            column_x + 14.0,
            top + city,
            theme.muted,
            escape(&ellipsize(location, 48))
        );
    }
    svg.push_str("</g></svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> HeroData {
        HeroData {
            login: "neevbuilds".into(),
            name: Some("Neev".into()),
            bio: Some("Full stack developer who builds cinematic portfolio sites".into()),
            location: Some("Bengaluru, India".into()),
            avatar: None,
        }
    }

    fn draw(data: &HeroData, query: &str) -> String {
        render_hero(
            data,
            CardOptions::default(),
            &HeroOptions::from_query(query).unwrap(),
        )
    }

    #[test]
    fn shows_the_name_the_description_and_the_city() {
        let svg = draw(&data(), "");
        assert!(svg.contains("Full stack developer who builds cinematic portfolio sites"));
        assert!(svg.contains("Bengaluru, India"));
        assert!(svg.contains("<title>Neev</title>"));
        // The banner is 66 lit dots for NEEV, each with a staggered delay.
        assert_eq!(svg.matches(r#"class="dot""#).count(), 66);
    }

    #[test]
    fn the_login_is_the_banner_without_a_name() {
        let mut data = data();
        data.name = None;
        assert!(draw(&data, "").contains("<title>neevbuilds</title>"));
        assert!(draw(&data, "name=Zed").contains("<title>Zed</title>"));
    }

    #[test]
    fn text_is_escaped() {
        let mut data = data();
        data.bio = Some(r#"<script>alert("x")</script> & more"#.into());
        let svg = draw(&data, "");
        assert!(!svg.contains("<script>"));
        assert!(svg.contains("&lt;script&gt;"));
        assert!(svg.contains("&amp; more"));
    }

    #[test]
    fn the_options_replace_the_profile() {
        let svg = draw(&data(), "description=Hello&location=Pune");
        assert!(svg.contains(">Hello<") && svg.contains(">Pune<"));
        assert!(!svg.contains("Bengaluru"));
    }

    #[test]
    fn a_long_description_wraps_to_two_lines_and_is_cut() {
        let long = "word ".repeat(60);
        let lines = wrap(&long);
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with('…'));
        assert!(lines.iter().all(|line| line.chars().count() <= LINE));
        assert_eq!(wrap("short"), vec!["short"]);
        assert!(wrap("").is_empty());
    }

    #[test]
    fn a_bad_photo_leaves_an_empty_portrait() {
        let mut data = data();
        data.avatar = Some(b"nope".to_vec());
        let svg = draw(&data, "cells=12");
        assert!(svg.contains(r#"class="portrait""#));
        assert!(svg.matches("<rect").count() > 144);
    }

    #[test]
    fn hide_portrait_and_animation_are_honored() {
        let svg = draw(&data(), "hide_portrait=true");
        assert!(!svg.contains(r#"class="portrait""#));
        let card = CardOptions {
            animate: false,
            ..CardOptions::default()
        };
        let svg = render_hero(&data(), card, &HeroOptions::default());
        assert!(!svg.contains("@keyframes") && !svg.contains(r#"class="dot""#));
    }

    #[test]
    fn a_long_name_wraps_to_two_lines_instead_of_shrinking() {
        let lines = banner_lines("SHAILENDRA KUMAR PATEL", 500.0);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(lines.join(" "), "SHAILENDRA KUMAR PATEL");
        // The dots stay larger than on one line.
        assert!(
            banner_pitch(&lines, 500.0) > banner_pitch(&["SHAILENDRA KUMAR PATEL".into()], 500.0)
        );
        // A short name, and one long word, stay on one line.
        assert_eq!(banner_lines("NEEV", 500.0).len(), 1);
        assert_eq!(banner_lines("SPATEL", 500.0).len(), 1);
        assert_eq!(banner_lines("ABCDEFGHIJKLMNOP", 500.0).len(), 1);
    }

    #[test]
    fn a_long_name_is_cut_without_an_ellipsis() {
        let mut data = data();
        data.name = Some("Shailendra Kumar Patel Of Bengaluru".into());
        let text = banner_text(&data, &HeroOptions::default());
        assert_eq!(text.chars().count(), MAX_NAME);
        assert!(!text.contains('…'), "{text}");
        assert!(text.starts_with("Shailendra Kumar Patel"));
    }

    #[test]
    fn the_text_follows_the_banner_with_no_gap() {
        // The first line of the description is 30 units under the banner, for a
        // short name (a small banner) as well as for a tall one.
        for name in ["NEEV", "SPATEL"] {
            let mut data = data();
            data.name = Some(name.into());
            let svg = draw(&data, "");
            let lines = banner_lines(name, 500.0);
            let height = banner_pitch(&lines, 500.0) * banner_rows(lines.len()) as f64;
            let first = svg
                .split(r#"class="m b" x="290" y=""#)
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .and_then(|y| y.parse::<f64>().ok())
                .expect("the description is drawn");
            let banner_top = svg
                .split(r#"<g class="banner""#)
                .nth(1)
                .and_then(|rest| rest.split(r#" y=""#).nth(1))
                .and_then(|rest| rest.split('"').next())
                .and_then(|y| y.parse::<f64>().ok())
                .expect("the banner is drawn");
            assert!(
                (first - (banner_top + height + 30.0)).abs() < 1.0,
                "{name}: {first} {banner_top} {height}"
            );
        }
    }

    #[test]
    fn a_profile_with_no_bio_still_draws_the_city() {
        let mut data = data();
        data.bio = None;
        let svg = draw(&data, "");
        assert!(svg.contains("Bengaluru, India"));
        assert!(!svg.contains(r#"class="m b""#));
    }

    #[test]
    fn size_scales_the_card() {
        let card = CardOptions {
            size: crate::card::CardSize::Small,
            ..CardOptions::default()
        };
        let svg = render_hero(&data(), card, &HeroOptions::default());
        assert!(
            svg.contains(r#"width="610" height="216""#),
            "{}",
            &svg[..200]
        );
    }
}
