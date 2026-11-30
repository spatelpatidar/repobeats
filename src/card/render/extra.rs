//! Additional card types: contributors and overview.
//!
//! These share the palette, fonts and panel style of the activity card and
//! scale with `size` like it does. All dynamic text goes through `label`, which
//! escapes it.

use std::fmt::Write as _;

use chrono::{DateTime, Utc};
use svg::{
    Document,
    node::{
        Blob,
        element::{Rectangle, Style, Text},
    },
};

use super::{
    CardOptions, CardRenderError, Palette, begin_section, color_comment, end_section, opacity,
    panel, style, truncate_name,
};
use crate::model::{ActivitySnapshot, RepoOverview};

const WIDTH: u32 = 814;
const INNER: u32 = 813;

/// Wraps `body` in an SVG whose pixel size follows `options.size` and whose
/// height follows the content (`view_height` in the 814-wide coordinate space).
fn finish(body: String, view_height: u32, options: CardOptions, palette: &Palette) -> String {
    let comment = color_comment(&options);
    finish_with(body, view_height, options, palette, comment)
}

/// [`finish`] with the comment that names the theme chosen by the caller.
fn finish_with(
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

struct Label<'a> {
    x: u32,
    y: u32,
    class: &'a str,
    fill: &'a str,
    end: bool,
    size: Option<u32>,
}

fn label(svg: &mut String, spec: Label<'_>, content: impl Into<String>) {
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

fn plain<'a>(x: u32, y: u32, class: &'a str, fill: &'a str) -> Label<'a> {
    Label {
        x,
        y,
        class,
        fill,
        end: false,
        size: None,
    }
}

pub(super) fn ellipsize(text: &str, max: usize) -> String {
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
fn compact(value: u64) -> String {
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

fn relative(from: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let days = (now - from).num_days();
    match days {
        i64::MIN..=0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        2..=59 => format!("{days} days ago"),
        60..=729 => format!("{} months ago", days / 30),
        _ => format!("{} years ago", days / 365),
    }
}

/// Ranked contributors for the selected period, one bar per person (top 10).
pub fn render_contributors(
    snapshot: &ActivitySnapshot,
    options: CardOptions,
) -> Result<String, CardRenderError> {
    const MAX_ROWS: usize = 10;
    let days = options.period.get();
    if snapshot.current.len() < days {
        return Err(CardRenderError(days));
    }
    let palette = &Palette::resolve(&options);
    let mut ranked = snapshot
        .contributors
        .iter()
        .filter_map(|contributor| {
            let start = contributor.days.len().checked_sub(days)?;
            let total: u32 = contributor.days[start..].iter().sum();
            (total > 0).then_some((contributor.name.as_str(), total))
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));
    let people = ranked.len();
    let all: u32 = ranked.iter().map(|(_, total)| total).sum();
    ranked.truncate(MAX_ROWS);

    let mut body = String::new();
    begin_section(&mut body, 0);
    panel(&mut body, 0, 0, INNER, 47, palette);
    label(
        &mut body,
        plain(12, 29, "sans small bold", &palette.accent),
        "Top Contributors",
    );
    label(
        &mut body,
        Label {
            end: true,
            ..plain(801, 29, "mono smaller", &palette.secondary_text)
        },
        format!(
            "{people} {} · {all} contributions · last {days} days",
            if people == 1 {
                "contributor"
            } else {
                "contributors"
            }
        ),
    );
    end_section(&mut body);

    if ranked.is_empty() {
        begin_section(&mut body, 1);
        panel(&mut body, 0, 58, INNER, 40, palette);
        label(
            &mut body,
            plain(12, 83, "sans smaller", &palette.secondary_text),
            "No activity in this period",
        );
        end_section(&mut body);
        return Ok(finish(body, 99, options, palette));
    }

    let rows = ranked.len() as u32;
    let panel_height = rows * 24 + 12;
    begin_section(&mut body, 1);
    panel(&mut body, 0, 58, INNER, panel_height, palette);
    end_section(&mut body);
    let max = ranked[0].1;
    for (index, (name, total)) in ranked.iter().enumerate() {
        let y = 58 + 6 + index as u32 * 24;
        begin_section(&mut body, index + 2);
        label(
            &mut body,
            plain(12, y + 15, "mono bold smaller", &palette.contributor),
            truncate_name(name),
        );
        let width = (f64::from(*total) / f64::from(max) * 500.0).max(3.0);
        write!(
            body,
            r#"<rect class="hbar w{}" x="200" y="{}" width="{width:.1}" height="10" rx="2" fill="{}" opacity="{:.2}"/>"#,
            index.min(15),
            y + 5,
            palette.contributor,
            opacity(*total, max).max(0.45),
        )
        .unwrap();
        label(
            &mut body,
            Label {
                end: true,
                ..plain(801, y + 15, "mono smaller", &palette.secondary_text)
            },
            format!(
                "{total} ({}%)",
                trim_percent(f64::from(*total) * 100.0 / f64::from(all))
            ),
        );
        end_section(&mut body);
    }
    Ok(finish(body, 58 + panel_height + 1, options, palette))
}

fn trim_percent(value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").unwrap_or(&text).to_owned()
}

// ----------------------------------------------------------------- overview

struct Tile<'a> {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    stripe: &'a str,
    name: &'a str,
    value: String,
    value_size: u32,
    step: usize,
}

fn tile(svg: &mut String, tile: Tile<'_>, palette: &Palette) {
    begin_section(svg, tile.step);
    panel(svg, tile.x, tile.y, tile.width, tile.height, palette);
    write!(
        svg,
        r#"<rect x="{}" y="{}" width="3" height="{}" rx="1.5" fill="{}"/>"#,
        tile.x + 8,
        tile.y + 10,
        tile.height - 20,
        tile.stripe
    )
    .unwrap();
    label(
        svg,
        plain(
            tile.x + 20,
            tile.y + 24,
            "sans smaller",
            &palette.secondary_text,
        ),
        tile.name,
    );
    label(
        svg,
        Label {
            size: Some(tile.value_size),
            ..plain(
                tile.x + 20,
                tile.y + tile.height - 13,
                "sans bold",
                &palette.text,
            )
        },
        tile.value,
    );
    end_section(svg);
}

/// Stars, forks, open issues, watchers, license, language, last push and latest release.
pub fn render_overview(overview: &RepoOverview, options: CardOptions) -> String {
    let palette = &Palette::resolve(&options);
    let mut body = String::new();

    let header = if overview.description.is_some() {
        66
    } else {
        47
    };
    begin_section(&mut body, 0);
    panel(&mut body, 0, 0, INNER, header, palette);
    label(
        &mut body,
        plain(12, 29, "sans small bold", &palette.accent),
        overview.repository.to_string(),
    );
    if let Some(description) = &overview.description {
        label(
            &mut body,
            plain(12, 52, "sans smaller", &palette.secondary_text),
            ellipsize(description, 110),
        );
    }
    end_section(&mut body);

    let top = header + 10;
    let stripes = &palette.stripes;
    let first = [
        (&stripes[0], "Stars", compact(overview.stars)),
        (&stripes[1], "Forks", compact(overview.forks)),
        (&stripes[2], "Open issues", compact(overview.open_issues)),
        (&stripes[3], "Watchers", compact(overview.watchers)),
    ];
    for (index, (stripe, name, value)) in first.into_iter().enumerate() {
        tile(
            &mut body,
            Tile {
                x: index as u32 * 206,
                y: top,
                width: 195,
                height: 70,
                stripe,
                name,
                value,
                value_size: 26,
                step: index + 1,
            },
            palette,
        );
    }

    let second = [
        (
            &stripes[4],
            "License",
            overview
                .license
                .clone()
                .unwrap_or_else(|| "None".to_owned()),
        ),
        (
            &stripes[5],
            "Main language",
            overview
                .language
                .clone()
                .unwrap_or_else(|| "n/a".to_owned()),
        ),
        (
            &stripes[6],
            "Last push",
            overview.pushed_at.map_or_else(
                || "n/a".to_owned(),
                |at| relative(at, overview.generated_at),
            ),
        ),
        (
            &stripes[7],
            "Latest release",
            overview
                .latest_release
                .clone()
                .unwrap_or_else(|| "none".to_owned()),
        ),
    ];
    for (index, (stripe, name, value)) in second.into_iter().enumerate() {
        tile(
            &mut body,
            Tile {
                x: index as u32 * 206,
                y: top + 80,
                width: 195,
                height: 60,
                stripe,
                name,
                value: ellipsize(&value, 14),
                value_size: 16,
                step: index + 5,
            },
            palette,
        );
    }
    finish(body, top + 80 + 60 + 2, options, palette)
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
