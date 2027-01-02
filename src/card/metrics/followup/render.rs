//! The SVG, laid out like the plugin's classic template: for every section a
//! heading and two columns, issues and pull requests, each with a bar and a
//! legend.

use std::fmt::Write as _;

use super::{
    data::{MetricsFollowupData, MetricsFollowupStatus},
    icons,
    options::{MetricsFollowupOptions, MetricsFollowupSection},
};
use crate::card::{
    CardOptions,
    metrics::look::{Look, WIDTH, document, escape, icon, look_of, plural},
    render::ellipsize,
};

const BAR: u32 = 220;
/// The blue of the lines that name a part, in the plugin.
const BLUE: &str = "#58a6ff";

const GREEN: [&str; 2] = ["#238636", "#56d364"];
const GREY: [&str; 2] = ["#8b949e", "#c9d1d9"];
const PURPLE: [&str; 2] = ["#8957e5", "#d2a8ff"];
const RED: [&str; 2] = ["#da3633", "#ff7b72"];

/// A number of a legend: its icon, color, count and word.
type Entry = (&'static str, [&'static str; 2], u64, String);

fn issue_entries(status: &MetricsFollowupStatus) -> [Entry; 4] {
    let i = status.issues;
    [
        (icons::ISSUE_OPEN, GREEN, i.open, "open".into()),
        (icons::ISSUE_CLOSED, PURPLE, i.closed, "closed".into()),
        (
            icons::DRAFT,
            GREY,
            i.drafts,
            format!("draft{}", plural(i.drafts)),
        ),
        (icons::SKIPPED, GREY, i.skipped, "skipped".into()),
    ]
}

fn pull_entries(status: &MetricsFollowupStatus) -> [Entry; 4] {
    let p = status.pulls;
    [
        (icons::PR_OPEN, GREEN, p.open, "open".into()),
        (icons::PR_MERGED, PURPLE, p.merged, "merged".into()),
        (
            icons::PR_DRAFT,
            GREY,
            p.drafts,
            format!("draft{}", plural(p.drafts)),
        ),
        (icons::PR_CLOSED, RED, p.closed, "closed".into()),
    ]
}

/// The order of the parts of a bar.
const ISSUE_BAR: [usize; 4] = [0, 2, 1, 3];
const PULL_BAR: [usize; 4] = [0, 2, 3, 1];

/// The bar: one part per number, and with `community` each part split into
/// what is from outside and what is from collaborators.
fn bar(
    svg: &mut String,
    id: &str,
    x: u32,
    y: u32,
    all: &[Entry; 4],
    community: Option<&[Entry; 4]>,
    order: [usize; 4],
) {
    let _ = write!(
        svg,
        r#"<clipPath id="{id}"><rect x="{x}" y="{y}" width="{BAR}" height="8" rx="4"/></clipPath><g clip-path="url(#{id})">"#
    );
    let total: u64 = all.iter().map(|entry| entry.2).sum();
    if total == 0 {
        let _ = write!(
            svg,
            r##"<rect x="{x}" y="{y}" width="{BAR}" height="8" fill="#d1d5da"/>"##
        );
    }
    let mut at = f64::from(x);
    for index in order {
        let (_, colors, count, _) = &all[index];
        let light = community.map_or(0, |c| c[index].2.min(*count));
        for (part, color) in [(count - light, colors[0]), (light, colors[1])] {
            if part == 0 {
                continue;
            }
            let width = part as f64 / total as f64 * f64::from(BAR);
            let _ = write!(
                svg,
                r#"<rect x="{at:.2}" y="{y}" width="{width:.2}" height="8" fill="{color}"/>"#
            );
            at += width;
        }
    }
    svg.push_str("</g>");
}

/// The numbers, two per line. `shade` picks the darker or the lighter colors.
fn legend(
    svg: &mut String,
    look: &Look,
    x: u32,
    y: u32,
    entries: &[Entry; 4],
    shade: usize,
) -> u32 {
    for (index, (path, colors, count, word)) in entries.iter().enumerate() {
        let left = x + (index as u32 % 2) * 112;
        let top = y + (index as u32 / 2) * 19;
        svg.push_str(&icon(path, left, top, 14, colors[shade]));
        let _ = write!(
            svg,
            r#"<text x="{}" y="{}" class="sans" font-size="12" fill="{}">{count} <tspan font-size="10">{word}</tspan></text>"#,
            left + 18,
            top + 11,
            look.text,
        );
    }
    y + 40
}

/// A line naming the part below it.
fn part(svg: &mut String, x: u32, y: u32, path: &str, text: &str) -> u32 {
    svg.push_str(&icon(path, x, y, 14, BLUE));
    let _ = write!(
        svg,
        r#"<text x="{}" y="{}" class="sans" font-size="12" fill="{BLUE}">{text}</text>"#,
        x + 20,
        y + 11,
    );
    y + 20
}

/// A centered heading.
fn heading(svg: &mut String, look: &Look, x: u32, y: u32, text: &str) {
    let _ = write!(
        svg,
        r#"<text x="{x}" y="{y}" class="sans" font-size="14" text-anchor="middle" fill="{}">{text}</text>"#,
        look.title,
    );
}

/// The two columns of one section. Returns the height used up to.
fn section(
    svg: &mut String,
    look: &Look,
    id: usize,
    y: u32,
    all: &MetricsFollowupStatus,
    community: Option<&MetricsFollowupStatus>,
) -> u32 {
    let mut end = y;
    let columns = [
        (
            "Issues",
            "i",
            issue_entries(all),
            community.map(issue_entries),
            ISSUE_BAR,
        ),
        (
            "Pull requests",
            "p",
            pull_entries(all),
            community.map(pull_entries),
            PULL_BAR,
        ),
    ];
    for (column, (title, letter, all, community, order)) in columns.into_iter().enumerate() {
        let x = 10 + column as u32 * (WIDTH / 2);
        heading(svg, look, x + BAR / 2, y + 14, title);
        bar(
            svg,
            &format!("{letter}{id}"),
            x,
            y + 22,
            &all,
            community.as_ref(),
            order,
        );
        let mut top = y + 38;
        match community {
            Some(community) => {
                // the rest of each number is the collaborators'
                let mut own = all.clone();
                for (mine, other) in own.iter_mut().zip(&community) {
                    mine.2 = mine.2.saturating_sub(other.2);
                }
                top = part(svg, x, top, icons::PEOPLE, "From communities");
                top = legend(svg, look, x, top, &community, 0);
                top = part(
                    svg,
                    x,
                    top + 2,
                    icons::PERSON_ADD,
                    "From self and collaborators",
                );
                top = legend(svg, look, x, top, &own, 1);
            }
            None => top = legend(svg, look, x, top, &all, 0),
        }
        end = end.max(top);
    }
    end
}

/// Draws the follow-up of `data`.
pub fn render_metrics_followup(
    data: &MetricsFollowupData,
    card: CardOptions,
    options: &MetricsFollowupOptions,
) -> String {
    let look = look_of(&card, options.theme);
    let mut body = icon(icons::PULSE, 13, 10, 16, &look.muted);
    let _ = write!(
        body,
        r#"<text x="37" y="23" class="sans" font-size="16" fill="{}">Overall issues and pull requests status</text>"#,
        look.title,
    );
    let name = escape(&ellipsize(&data.name, 30));
    let mut y = 36;
    for (id, wanted) in options.sections.iter().enumerate() {
        let (title, all, community) = match wanted {
            MetricsFollowupSection::Repositories => (
                format!("On {name}'s repositories"),
                &data.repositories,
                data.community.as_ref(),
            ),
            MetricsFollowupSection::User => (format!("Created by {name}"), &data.user, None),
        };
        let Some(all) = all else { continue };
        heading(&mut body, &look, WIDTH / 2, y + 14, &title);
        y = section(&mut body, &look, id, y + 22, all, community) + 6;
    }
    if data.truncated && options.shows(MetricsFollowupSection::Repositories) {
        let _ = write!(
            body,
            r#"<text x="13" y="{}" class="sans" font-size="11" fill="{}">Repositories counted: the {} pushed to last</text>"#,
            y + 10,
            look.muted,
            data.counted,
        );
        y += 16;
    }
    let label = format!("Issues and pull requests of {}", data.login);
    document(
        &body,
        y + 4,
        &label,
        &look,
        &card,
        options.theme,
        options.hide_border,
    )
}
