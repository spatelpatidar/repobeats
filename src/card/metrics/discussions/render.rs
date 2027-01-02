//! The SVG, laid out like the plugin's classic template: a title, two columns of
//! numbers and a label per category.

use std::fmt::Write as _;

use super::{data::MetricsDiscussionsData, icons, options::MetricsDiscussionsOptions};
use crate::card::{
    CardOptions,
    metrics::look::{Look, WIDTH, document, escape, icon, plural},
    render::ellipsize,
};

const LEFT: u32 = 11;

/// An icon and a line of text.
fn field(svg: &mut String, look: &Look, path: &str, x: u32, y: u32, text: &str) {
    svg.push_str(&icon(path, x, y, 16, &look.muted));
    let _ = write!(
        svg,
        r#"<text x="{}" y="{}" class="sans" font-size="14" fill="{}">{text}</text>"#,
        x + 24,
        y + 13,
        look.text,
    );
}

/// About how wide `text` is in 12px medium.
fn width_of(text: &str) -> u32 {
    text.chars()
        .map(|c| match c {
            'i' | 'j' | 'l' | 'I' | '.' | '\'' | '|' => 3.3,
            'f' | 't' | 'r' | '-' | ' ' => 4.4,
            'm' | 'w' | 'M' | 'W' => 10.2,
            c if c.is_ascii_uppercase() => 8.2,
            c if c.is_ascii() => 6.8,
            _ => 12.0,
        })
        .sum::<f32>()
        .ceil() as u32
}

/// A label per category with its number of discussions, as many per line as fit.
fn categories(
    svg: &mut String,
    data: &MetricsDiscussionsData,
    options: &MetricsDiscussionsOptions,
    look: &Look,
    top: u32,
) -> u32 {
    let limit = match options.categories_limit {
        0 => usize::MAX,
        limit => limit as usize,
    };
    let (mut x, mut y) = (LEFT, top);
    for category in data.categories.iter().take(limit) {
        let name = ellipsize(&category.name, 40);
        let name_width = width_of(&name);
        let count = category.discussions.to_string();
        let badge = count.len() as u32 * 6 + 14;
        let width = 10 + name_width + 6 + badge;
        if x > LEFT && x + width > WIDTH - LEFT {
            x = LEFT;
            y += 26;
        }
        let left = x + 10 + name_width + 6;
        let _ = write!(
            svg,
            r#"<rect x="{x}" y="{y}" width="{width}" height="22" rx="11" fill="{tint}" fill-opacity=".19"/><path d="M{left} {y}h{flat}a11 11 0 010 22h-{flat}z" fill="{tint}" fill-opacity=".07"/><text x="{}" y="{text_y}" class="sans" font-size="12" font-weight="500" textLength="{name_width}" lengthAdjust="spacingAndGlyphs" fill="{link}">{}</text><text x="{}" y="{text_y}" class="sans" font-size="11" text-anchor="middle" fill="{link}">{count}</text>"#,
            x + 10,
            escape(&name),
            left + badge / 2,
            flat = badge.saturating_sub(11),
            tint = look.tint,
            link = look.link,
            text_y = y + 15,
        );
        x += width + 10;
    }
    y + 26
}

/// Draws the discussions of `data`.
pub fn render_metrics_discussions(
    data: &MetricsDiscussionsData,
    card: CardOptions,
    options: &MetricsDiscussionsOptions,
) -> String {
    let look = crate::card::metrics::look::look_of(&card, options.theme);
    let mut body = icon(icons::DISCUSSIONS, 13, 10, 16, &look.muted);
    let _ = write!(
        body,
        r#"<text x="37" y="23" class="sans" font-size="16" fill="{}">{} Discussion{} started</text>"#,
        look.title,
        data.started,
        plural(data.started),
    );
    let (left, right) = (13, WIDTH / 2 + 4);
    let count = |count: u64, word: &str| format!("{count} {word}{}", plural(count));
    field(
        &mut body,
        &look,
        icons::COMMENT,
        left,
        36,
        &count(data.comments, "Comment"),
    );
    field(
        &mut body,
        &look,
        icons::ANSWER,
        left,
        56,
        &count(data.answers, "Answer"),
    );
    let upvotes = count(data.discussion_upvotes, "Upvote");
    let text = format!("{upvotes} from discussions");
    field(
        &mut body,
        &look,
        icons::UPVOTE_DISCUSSIONS,
        right,
        36,
        &text,
    );
    let upvotes = count(data.comment_upvotes, "Upvote");
    let text = format!("{upvotes} from comments");
    field(&mut body, &look, icons::UPVOTE_COMMENTS, right, 56, &text);
    let mut y = 78;
    if options.categories && !data.categories.is_empty() {
        y = categories(&mut body, data, options, &look, y + 2);
    }
    if data.truncated {
        let _ = write!(
            body,
            r#"<text x="13" y="{}" class="sans" font-size="11" fill="{}">Counted from the latest 1,000 of each</text>"#,
            y + 10,
            look.muted,
        );
        y += 16;
    }
    let label = format!("Discussions of {}", data.login);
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
