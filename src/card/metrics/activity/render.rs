//! The SVG: a title and one entry per event, in the layout of the metrics
//! "recent activity" section.

use std::fmt::Write as _;

use super::{
    data::{Detail, Icon, MetricsActivityData, MetricsActivityEvent, Span},
    icons,
    options::MetricsActivityOptions,
};
use crate::card::{
    CardOptions,
    render::{
        Palette, background_defs, begin_section, color_comment, ellipsize, end_section, style,
    },
};

const WIDTH: u32 = 480;
/// Where the text of an entry starts, right of its icon.
const TEXT_X: u32 = 40;
const HEADLINE_CHARS: usize = 64;
const DETAIL_CHARS: usize = 68;

/// Escapes for XML and drops what XML cannot hold at all.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\u{fffe}' | '\u{ffff}' => {}
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn icon_art(icon: Icon) -> &'static str {
    match icon {
        Icon::Repository => icons::REPOSITORY,
        Icon::Branch => icons::BRANCH,
        Icon::Tag => icons::TAG,
        Icon::ReviewComment => icons::REVIEW_COMMENT,
        Icon::Comment => icons::COMMENT,
        Icon::Wiki => icons::WIKI,
        Icon::PullRequest => icons::PULL_REQUEST,
        Icon::IssueOpened => icons::ISSUE_OPENED,
        Icon::IssueClosed => icons::ISSUE_CLOSED,
        Icon::IssueReopened => icons::ISSUE_REOPENED,
        Icon::Fork => icons::FORK,
        Icon::Public => icons::PUBLIC,
        Icon::Review => icons::REVIEW,
        Icon::Push => icons::PUSH,
        Icon::Release => icons::RELEASE,
        Icon::Star => icons::STAR,
        Icon::Member => icons::MEMBER,
    }
}

fn icon(svg: &mut String, x: u32, y: u32, color: &str, art: &str) {
    let _ = write!(
        svg,
        r#"<svg x="{x}" y="{y}" width="16" height="16" viewBox="0 0 16 16" fill="{color}">{art}</svg>"#
    );
}

/// Where a line goes and how it looks; `max` is where it is cut.
struct Type<'a> {
    x: u32,
    size: u32,
    fill: &'a str,
    accent: &'a str,
    max: usize,
}

/// One line of text made of spans.
fn line(svg: &mut String, y: u32, spans: &[Span], look: &Type) {
    let Type {
        x,
        size,
        fill,
        accent,
        max,
    } = *look;
    let _ = write!(
        svg,
        r#"<text x="{x}" y="{y}" class="sans" font-size="{size}" fill="{fill}" xml:space="preserve">"#
    );
    let mut left = max;
    for span in spans {
        if left == 0 {
            break;
        }
        let text = ellipsize(&span.text, left);
        left = left.saturating_sub(span.text.chars().count());
        if span.strong {
            let _ = write!(svg, r#"<tspan fill="{accent}">{}</tspan>"#, escape(&text));
        } else {
            svg.push_str(&escape(&text));
        }
    }
    svg.push_str("</text>");
}

/// At most two lines of `width` characters.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut first = String::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.peek() {
        if !first.is_empty() && first.chars().count() + word.chars().count() >= width {
            break;
        }
        if !first.is_empty() {
            first.push(' ');
        }
        first.push_str(word);
        words.next();
    }
    let rest = words.collect::<Vec<_>>().join(" ");
    let mut lines = vec![ellipsize(&first, width)];
    if !rest.is_empty() {
        lines.push(ellipsize(&rest, width));
    }
    lines
}

/// Draws one event from `top` and returns where it ends.
fn entry(
    svg: &mut String,
    top: u32,
    event: &MetricsActivityEvent,
    palette: &Palette,
    timestamps: bool,
) -> u32 {
    let (muted, accent) = (&palette.secondary_text, &palette.accent);
    icon(svg, 16, top, muted, icon_art(event.icon));
    let headline = Type {
        x: TEXT_X,
        size: 13,
        fill: muted,
        accent,
        max: HEADLINE_CHARS,
    };
    line(svg, top + 13, &event.headline, &headline);
    let small = Type {
        x: TEXT_X,
        size: 12,
        fill: muted,
        accent,
        max: DETAIL_CHARS,
    };
    let mut y = top + 16;
    for detail in &event.details {
        match detail {
            Detail::Line(spans) => {
                line(svg, y + 14, spans, &small);
                y += 17;
            }
            Detail::Commit { sha, message } => {
                let _ = write!(
                    svg,
                    r#"<text x="{TEXT_X}" y="{}" class="mono" font-size="11" fill="{accent}">#{}</text><text x="102" y="{}" class="sans" font-size="12" fill="{muted}">{}</text>"#,
                    y + 14,
                    escape(sha),
                    y + 14,
                    escape(&ellipsize(message, DETAIL_CHARS - 10)),
                );
                y += 17;
            }
            Detail::Quote(body) => {
                let lines = wrap(body, DETAIL_CHARS - 2);
                let _ = write!(
                    svg,
                    r#"<rect x="{TEXT_X}" y="{}" width="3" height="{}" fill="{muted}" opacity=".6"/>"#,
                    y + 5,
                    lines.len() * 16,
                );
                let quoted = Type {
                    x: TEXT_X + 10,
                    ..small
                };
                for content in lines {
                    let spans = [Span {
                        text: content,
                        strong: false,
                    }];
                    line(svg, y + 17, &spans, &quoted);
                    y += 16;
                }
                y += 5;
            }
        }
    }
    if timestamps {
        let _ = write!(
            svg,
            r#"<text x="{TEXT_X}" y="{}" class="sans" font-size="10" fill="{muted}" opacity=".8">{}</text>"#,
            y + 13,
            event.at.format("%-d %b %Y, %H:%M UTC"),
        );
        y += 16;
    }
    y
}

/// Draws the recent activity of `data`.
pub fn render_metrics_activity(
    data: &MetricsActivityData,
    card: CardOptions,
    options: &MetricsActivityOptions,
) -> String {
    let palette = &match &card.colors {
        Some(colors) => Palette::custom(colors),
        None => options.theme.palette(),
    }
    .styled(&card.style);
    let mut body = String::new();
    icon(&mut body, 16, 15, &palette.accent, icons::TITLE);
    let _ = write!(
        body,
        r#"<text x="{TEXT_X}" y="28" class="sans" font-size="16" font-weight="600" fill="{}">Recent activity</text>"#,
        palette.accent
    );
    let mut y = 46;
    if data.events.is_empty() {
        let _ = write!(
            body,
            r#"<text x="16" y="{}" class="sans" font-size="12" fill="{}">No recent activity</text>"#,
            y + 12,
            palette.secondary_text
        );
        y += 28;
    }
    for (index, event) in data.events.iter().enumerate() {
        begin_section(&mut body, index);
        y = entry(&mut body, y, event, palette, options.timestamps) + 14;
        end_section(&mut body);
    }

    let border = if options.hide_border {
        "none"
    } else {
        &palette.panel_stroke
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{y}" viewBox="0 0 {WIDTH} {y}" fill="none" role="img" aria-label="Recent GitHub activity of {login}">{comment}<style>{css}</style>{defs}<rect x=".5" y=".5" width="{w}" height="{h}" rx="6" fill="{background}" stroke="{border}"/>{body}</svg>"#,
        login = escape(&data.login),
        comment = color_comment(&card, options.theme.id),
        css = style(card.animate),
        defs = background_defs(&card.style),
        w = WIDTH - 1,
        h = y - 1,
        background = palette.background,
    )
}
