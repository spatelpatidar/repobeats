//! The SVG: a title and, for each year, its weeks as columns of days.

use std::fmt::Write as _;

use chrono::{Datelike, NaiveDate};

use super::{
    data::{MetricsCalendarData, MetricsCalendarYear},
    options::{MetricsCalendarOptions, Scale},
};
use crate::card::{
    CardOptions,
    render::{Palette, background_defs, begin_section, color_comment, end_section, style},
};

/// Wide enough for the 54 weeks a year can touch.
const WIDTH: u32 = 680;
const LEFT: u32 = 16;
const CELL: u32 = 10;
const STEP: u32 = 12;
const YEAR_HEIGHT: u32 = 7 * STEP + 30;
const GREENS: [&str; 4] = ["#9be9a8", "#40c463", "#30a14e", "#216e39"];
const SHADES: [&str; 4] = [".35", ".55", ".75", "1"];
/// The calendar octicon (MIT, GitHub).
const ICON: &str = r#"<path fill-rule="evenodd" d="M4.75 0a.75.75 0 01.75.75V2h5V.75a.75.75 0 011.5 0V2h1.25c.966 0 1.75.784 1.75 1.75v10.5A1.75 1.75 0 0113.25 16H2.75A1.75 1.75 0 011 14.25V3.75C1 2.784 1.784 2 2.75 2H4V.75A.75.75 0 014.75 0zm0 3.5h8.5a.25.25 0 01.25.25V6h-11V3.75a.25.25 0 01.25-.25h2zm-2.25 4v6.75c0 .138.112.25.25.25h10.5a.25.25 0 00.25-.25V7.5h-11z"/>"#;

/// The days of `year` with contributions, fewest first.
fn busy_days(year: &MetricsCalendarYear) -> Vec<u32> {
    let mut counts: Vec<u32> = year
        .days
        .iter()
        .map(|(_, count)| *count)
        .filter(|count| *count > 0)
        .collect();
    counts.sort_unstable();
    counts
}

/// Which of the four colors a day with `count` gets: the quarter of the busy
/// days it falls in, so one very busy day does not fade the rest.
fn level(busy: &[u32], count: u32) -> usize {
    let at_most = busy.partition_point(|other| *other <= count);
    (at_most * 4).div_ceil(busy.len().max(1)).clamp(1, 4) - 1
}

/// Column (week, from Sunday) and row (weekday) of a day.
fn place(date: NaiveDate) -> (u32, u32) {
    let weekday = date.weekday().num_days_from_sunday();
    let first = NaiveDate::from_ymd_opt(date.year(), 1, 1)
        .map_or(0, |new_year| new_year.weekday().num_days_from_sunday());
    ((date.ordinal0() + first) / 7, weekday)
}

/// `12345` as `12,345`.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn year_block(
    svg: &mut String,
    top: u32,
    year: &MetricsCalendarYear,
    palette: &Palette,
    scale: Scale,
) {
    let (muted, accent) = (&palette.secondary_text, &palette.accent);
    let _ = write!(
        svg,
        r#"<text x="{LEFT}" y="{}" class="sans" font-size="13" font-weight="600" fill="{muted}">{}</text><text x="{}" y="{}" class="sans" font-size="11" fill="{muted}" text-anchor="end">{} contribution{}</text>"#,
        top + 12,
        year.year,
        WIDTH - LEFT,
        top + 12,
        grouped(year.total),
        if year.total == 1 { "" } else { "s" },
    );
    let busy = busy_days(year);
    for &(date, count) in &year.days {
        let (week, weekday) = place(date);
        let level = level(&busy, count);
        let paint = match (count, scale) {
            (0, _) => format!(r#"fill="{muted}" fill-opacity=".15""#),
            (_, Scale::Green) => format!(r#"fill="{}""#, GREENS[level]),
            (_, Scale::Accent) => format!(r#"fill="{accent}" fill-opacity="{}""#, SHADES[level]),
        };
        let _ = write!(
            svg,
            r#"<rect x="{}" y="{}" width="{CELL}" height="{CELL}" rx="2" {paint}/>"#,
            LEFT + week * STEP,
            top + 20 + weekday * STEP,
        );
    }
}

/// Draws the calendar of `data`.
pub fn render_metrics_calendar(
    data: &MetricsCalendarData,
    card: CardOptions,
    options: &MetricsCalendarOptions,
) -> String {
    let palette = &match &card.colors {
        Some(colors) => Palette::custom(colors),
        None => options.theme.palette(),
    }
    .styled(&card.style);
    let mut body = format!(
        r#"<svg x="{LEFT}" y="15" width="16" height="16" viewBox="0 0 16 16" fill="{accent}">{ICON}</svg><text x="40" y="28" class="sans" font-size="16" font-weight="600" fill="{accent}">Contributions calendar</text>"#,
        accent = palette.accent,
    );
    let mut y = 46;
    for (index, year) in data.years.iter().enumerate() {
        begin_section(&mut body, index);
        year_block(&mut body, y, year, palette, options.scale);
        end_section(&mut body);
        y += YEAR_HEIGHT;
    }

    let border = if options.hide_border {
        "none"
    } else {
        &palette.panel_stroke
    };
    // a login is letters, digits and hyphens: nothing to escape
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{y}" viewBox="0 0 {WIDTH} {y}" fill="none" role="img" aria-label="Contribution calendar of {login}">{comment}<style>{css}</style>{defs}<rect x=".5" y=".5" width="{w}" height="{h}" rx="6" fill="{background}" stroke="{border}"/>{body}</svg>"#,
        login = data.login,
        comment = color_comment(&card, options.theme.id),
        css = style(card.animate),
        defs = background_defs(&card.style),
        w = WIDTH - 1,
        h = y - 1,
        background = palette.background,
    )
}
