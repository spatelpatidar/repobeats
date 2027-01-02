//! The SVG, laid out like the plugin's classic template: a title, the facts as a
//! list, then the hour chart above the day and language charts.

use std::fmt::Write as _;

use super::{data::MetricsHabitsData, icons, options::MetricsHabitsOptions};
use crate::card::{
    CardOptions,
    metrics::look::{Look, WIDTH, document, escape, icon, look_of, plural},
};

/// The greens of the contribution calendar, from no activity to the most.
const GREENS: [&str; 5] = ["#ebedf0", "#9be9a8", "#40c463", "#30a14e", "#216e39"];

/// The color of a bar of `part` of the largest value.
struct Scale {
    /// The plugin's own greens, else shades of one color.
    own: bool,
    tint: String,
}

impl Scale {
    fn fill(&self, part: f64) -> String {
        let level = (part / 0.25).ceil().clamp(0.0, 4.0) as usize;
        if self.own {
            return format!(r#"fill="{}""#, GREENS[level]);
        }
        let opacity = [0.15, 0.35, 0.55, 0.75, 1.0][level];
        format!(r#"fill="{}" fill-opacity="{opacity}""#, self.tint)
    }
}

fn heading(svg: &mut String, look: &Look, x: u32, y: u32, text: &str) {
    let _ = write!(
        svg,
        r#"<text x="{x}" y="{y}" class="sans" font-size="14" font-weight="600" text-anchor="middle" fill="{}">{text}</text>"#,
        look.text,
    );
}

/// Upright bars with their value on top and their label below, 70px high.
fn columns(
    svg: &mut String,
    look: &Look,
    scale: &Scale,
    bars: &[(String, u64)],
    max: u64,
    (left, width, top): (u32, u32, u32),
) {
    let slot = f64::from(width) / bars.len().max(1) as f64;
    for (index, (label, value)) in bars.iter().enumerate() {
        let x = f64::from(left) + slot * (index as f64 + 0.5);
        let part = *value as f64 / max.max(1) as f64;
        let height = part * 50.0 + 2.0;
        let bar = f64::from(top) + 56.0 - height;
        if *value > 0 {
            let _ = write!(
                svg,
                r#"<text x="{x:.1}" y="{:.1}" class="sans" font-size="6" text-anchor="middle" fill="{}">{value}</text>"#,
                bar - 2.0,
                look.text,
            );
        }
        let _ = write!(
            svg,
            r##"<rect x="{:.1}" y="{bar:.1}" width="9" height="{height:.1}" rx="{:.1}" {} stroke="#1b1f23" stroke-opacity=".06"/><text x="{x:.1}" y="{}" class="sans" font-size="10" text-anchor="middle" fill="{}">{label}</text>"##,
            x - 4.5,
            (height / 2.0).min(4.5),
            scale.fill(part),
            top + 68,
            look.text,
        );
    }
}

/// A line per language: name, bar, share.
fn languages(
    svg: &mut String,
    look: &Look,
    scale: &Scale,
    data: &MetricsHabitsData,
    options: &MetricsHabitsOptions,
    left: u32,
    top: u32,
) -> u32 {
    let limit = match options.languages_limit {
        0 => usize::MAX,
        limit => limit as usize,
    };
    let mut y = top;
    for language in data
        .languages
        .iter()
        .filter(|language| language.share * 100.0 > options.languages_threshold)
        .take(limit)
    {
        let width = (language.share * 180.0).clamp(2.0, 112.0);
        let _ = write!(
            svg,
            r##"<text x="{name_x}" y="{text_y}" class="sans" font-size="10" text-anchor="end" fill="{text}">{name}</text><rect x="{bar_x}" y="{bar_y}" width="{width:.1}" height="7" rx="{rx:.1}" {fill} stroke="#1b1f23" stroke-opacity=".06"/><text x="{share_x:.1}" y="{text_y}" class="sans" font-size="10" fill="{text}">{share:.0}%</text>"##,
            name_x = left + 72,
            text_y = y + 11,
            text = look.text,
            name = escape(language.name),
            bar_x = left + 78,
            bar_y = y + 4,
            rx = (width / 2.0).min(3.5),
            fill = scale.fill(language.share),
            share_x = f64::from(left + 84) + width,
            share = language.share * 100.0,
        );
        y += 16;
    }
    y
}

fn facts(data: &MetricsHabitsData) -> Vec<String> {
    let mut facts = Vec::new();
    if let Some(indent) = data.indent {
        facts.push(format!("Uses {indent} for indentation"));
    }
    if let Some(length) = data.line_length {
        facts.push(format!(
            "Has approximately {length:.1} characters per line of code written"
        ));
    }
    if let Some(hour) = data.hour() {
        facts.push(format!("Mostly pushes code around {hour:02}:00"));
    }
    if let Some(day) = data.weekday() {
        facts.push(format!("Mostly active on {day}"));
    }
    facts
}

/// Draws the habits of `data`.
pub fn render_metrics_habits(
    data: &MetricsHabitsData,
    card: CardOptions,
    options: &MetricsHabitsOptions,
) -> String {
    let look = look_of(&card, options.theme);
    let scale = Scale {
        own: card.colors.is_none() && look.tint == "#58a6ff",
        tint: look.tint.clone(),
    };
    let mut body = icon(icons::BULB, 13, 10, 16, &look.muted);
    let small = if data.commits > 0 {
        format!(
            r#"<tspan dx="8" font-size="11">(computed from last {} commit{})</tspan>"#,
            data.commits,
            plural(data.commits),
        )
    } else {
        String::new()
    };
    let _ = write!(
        body,
        r#"<text x="37" y="23" class="sans" font-size="16" fill="{}">Recent coding habits{small}</text>"#,
        look.title,
    );
    let mut y = 36;
    if data.pushes == 0 {
        let _ = write!(
            body,
            r#"<text x="37" y="{}" class="sans" font-size="14" fill="{}">No pushes in the last {} day{}</text>"#,
            y + 13,
            look.text,
            data.days,
            plural(u64::from(data.days)),
        );
        y += 20;
    } else {
        if options.facts {
            for fact in facts(data) {
                let _ = write!(
                    body,
                    r#"<text x="37" y="{}" class="sans" font-size="14" fill="{}">{fact}</text>"#,
                    y + 13,
                    look.text,
                );
                y += 20;
            }
        }
        if options.charts {
            y += 8;
            heading(
                &mut body,
                &look,
                WIDTH / 2,
                y + 14,
                "Commit activity per hour of day",
            );
            let mut hours: Vec<(String, u64)> = (0..24)
                .map(|hour| (format!("{hour:02}"), data.hours[hour]))
                .collect();
            if options.trim {
                let first = hours.iter().position(|(_, count)| *count > 0);
                let last = hours.iter().rposition(|(_, count)| *count > 0);
                if let (Some(first), Some(last)) = (first, last) {
                    hours = hours[first..=last].to_vec();
                }
            }
            let max = data.hours.iter().copied().max().unwrap_or(0);
            columns(
                &mut body,
                &look,
                &scale,
                &hours,
                max,
                (11, WIDTH - 22, y + 22),
            );
            y += 98;
            heading(
                &mut body,
                &look,
                WIDTH / 4 + 4,
                y + 14,
                "Commit activity per day of week",
            );
            let days: Vec<(String, u64)> = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
                .into_iter()
                .zip(data.weekdays)
                .map(|(day, count)| (day.to_owned(), count))
                .collect();
            let max = data.weekdays.iter().copied().max().unwrap_or(0);
            columns(
                &mut body,
                &look,
                &scale,
                &days,
                max,
                (11, WIDTH / 2 - 19, y + 22),
            );
            let mut bottom = y + 94;
            if !data.languages.is_empty() {
                heading(
                    &mut body,
                    &look,
                    WIDTH * 3 / 4 - 4,
                    y + 14,
                    "Language activity",
                );
                let end = languages(
                    &mut body,
                    &look,
                    &scale,
                    data,
                    options,
                    WIDTH / 2 + 8,
                    y + 24,
                );
                bottom = bottom.max(end);
            }
            y = bottom;
        }
    }
    let label = format!("Coding habits of {}", data.login);
    document(
        &body,
        y + 8,
        &label,
        &look,
        &card,
        options.theme,
        options.hide_border,
    )
}
