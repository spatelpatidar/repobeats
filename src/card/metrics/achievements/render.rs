//! The SVG: a title and one badge per achievement, in the layout of the
//! metrics achievements section.

use std::{borrow::Cow, fmt::Write as _};

use chrono::{DateTime, Utc};

use super::{
    data::AchievementsData,
    icons::icon,
    options::{AchievementsOptions, Display},
    rules::{Achievement, Rank, select},
};
use crate::card::{
    CardOptions,
    render::{
        Palette, background_defs, begin_section, color_comment, ellipsize, end_section, style,
    },
};

const WIDTH: u32 = 480;
const HEADER: u32 = 44;
/// The circumference of the gauge around a badge (radius 25).
const GAUGE: f64 = 157.0;

fn escape(text: &str) -> Cow<'_, str> {
    if !text.contains(['&', '<', '>', '"']) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;"),
    )
}

/// The round icon with its progress gauge, 44 px wide.
fn badge(svg: &mut String, x: u32, y: u32, entry: &Achievement) {
    let (primary, secondary) = entry.rank.colors();
    let art = icon(entry.id)
        .replace("#primary", primary)
        .replace("#secondary", secondary);
    let _ = write!(
        svg,
        r#"<svg x="{x}" y="{y}" width="44" height="44" viewBox="0 0 56 56" fill="none"><circle cx="28" cy="28" r="25" stroke="{primary}" stroke-opacity=".25" stroke-width="2"/>"#
    );
    let arc = entry.progress.clamp(0.0, 1.0) * GAUGE;
    if arc > 0.0 {
        let _ = write!(
            svg,
            r#"<circle cx="28" cy="28" r="25" stroke="{primary}" stroke-width="2" transform="rotate(-90 28 28)" stroke-dasharray="{arc:.1} {GAUGE}"/>"#
        );
    }
    let _ = write!(svg, r#"<g clip-path="url(#badge)">{art}</g></svg>"#);
}

/// Breaks `text` into at most two lines of `width` characters.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut first = String::new();
    let mut rest = String::new();
    for word in text.split_whitespace() {
        if rest.is_empty() && first.chars().count() + word.chars().count() < width {
            if !first.is_empty() {
                first.push(' ');
            }
            first.push_str(word);
        } else {
            if !rest.is_empty() {
                rest.push(' ');
            }
            rest.push_str(word);
        }
    }
    let mut lines = vec![first];
    if !rest.is_empty() {
        lines.push(ellipsize(&rest, width));
    }
    lines
}

fn text(svg: &mut String, x: u32, y: u32, size: u32, fill: &str, extra: &str, content: &str) {
    let _ = write!(
        svg,
        r#"<text x="{x}" y="{y}" class="sans" font-size="{size}" fill="{fill}"{extra}>{}</text>"#,
        escape(content)
    );
}

fn detailed(svg: &mut String, list: &[Achievement], palette: &Palette) -> u32 {
    let mut y = HEADER;
    for (index, entry) in list.iter().enumerate() {
        let lines = wrap(&entry.text, 66);
        begin_section(svg, index);
        badge(svg, 16, y, entry);
        let color = entry.rank.colors().0;
        text(
            svg,
            70,
            y + 16,
            14,
            color,
            r#" font-weight="600""#,
            &entry.title,
        );
        let mut bottom = y + 33;
        for line in &lines {
            text(svg, 70, bottom, 12, &palette.secondary_text, "", line);
            bottom += 15;
        }
        if let Some(board) = &entry.leaderboard {
            text(
                svg,
                70,
                bottom,
                10,
                &palette.secondary_text,
                r#" opacity=".8""#,
                board,
            );
            bottom += 14;
        }
        end_section(svg);
        y = bottom.max(y + 48);
    }
    y
}

fn compact(svg: &mut String, list: &[Achievement], palette: &Palette) -> u32 {
    const COLUMNS: u32 = 5;
    const CELL: u32 = (WIDTH - 20) / COLUMNS;
    const ROW: u32 = 86;
    for (index, entry) in list.iter().enumerate() {
        let column = index as u32 % COLUMNS;
        let center = 10 + column * CELL + CELL / 2;
        let y = HEADER + (index as u32 / COLUMNS) * ROW;
        begin_section(svg, index);
        badge(svg, center - 22, y, entry);
        let middle = r#" text-anchor="middle""#;
        text(
            svg,
            center,
            y + 60,
            12,
            entry.rank.colors().0,
            middle,
            &entry.title,
        );
        let value = match entry.rank {
            Rank::Secret => "☆".to_owned(),
            _ => entry.value.to_string(),
        };
        text(
            svg,
            center,
            y + 75,
            11,
            &palette.secondary_text,
            middle,
            &value,
        );
        end_section(svg);
    }
    HEADER + (list.len() as u32).div_ceil(COLUMNS) * ROW
}

/// Draws the achievements of `data`, as of `now`.
pub fn render_metrics_achievements(
    data: &AchievementsData,
    now: DateTime<Utc>,
    card: CardOptions,
    options: &AchievementsOptions,
) -> String {
    let palette = &match &card.colors {
        Some(colors) => Palette::custom(colors),
        None => options.theme.palette(),
    }
    .styled(&card.style);
    let list = select(data, options, now);
    let mut body = String::new();
    text(
        &mut body,
        16,
        28,
        16,
        &palette.accent,
        r#" font-weight="600""#,
        "Achievements",
    );
    let height = if list.is_empty() {
        text(
            &mut body,
            16,
            HEADER + 14,
            12,
            &palette.secondary_text,
            "",
            "No achievements match these options.",
        );
        HEADER + 32
    } else {
        match options.display {
            Display::Detailed => detailed(&mut body, &list, palette) + 8,
            Display::Compact => compact(&mut body, &list, palette) + 4,
        }
    };

    let border = if options.hide_border {
        "none"
    } else {
        &palette.panel_stroke
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" fill="none" role="img" aria-label="GitHub achievements of {login}">{comment}<style>{css}</style>{defs}<defs><clipPath id="badge"><circle cx="28" cy="28" r="25"/></clipPath></defs><rect x=".5" y=".5" width="{w}" height="{h}" rx="6" fill="{background}" stroke="{border}"/>{body}</svg>"#,
        login = escape(&data.login),
        comment = color_comment(&card, options.theme.id),
        css = style(card.animate),
        defs = background_defs(&card.style),
        w = WIDTH - 1,
        h = height - 1,
        background = palette.background,
    )
}
