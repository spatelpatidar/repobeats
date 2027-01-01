//! The SVG: every contributor with their picture, then who did what.

use std::fmt::Write as _;

use super::{
    data::{MetricsContributor, MetricsContributorsData},
    options::{MetricsContributorsOptions, Section},
};
use crate::card::{
    CardOptions, OverviewTheme,
    render::{Palette, background_defs, color_comment, ellipsize, style},
};

// the measures of the plugin's classic template and style sheet
const WIDTH: u32 = 480;
const AVATAR: u32 = 22;
/// From the top of one line of names to the next.
const ROW: u32 = 26;
const LEFT: u32 = 11;
/// The heart octicon (MIT, GitHub), as the plugin's title has it.
const ICON: &str = r#"<path fill-rule="evenodd" d="M4.25 2.5c-1.336 0-2.75 1.164-2.75 3 0 2.15 1.58 4.144 3.365 5.682A20.565 20.565 0 008 13.393a20.561 20.561 0 003.135-2.211C12.92 9.644 14.5 7.65 14.5 5.5c0-1.836-1.414-3-2.75-3-1.373 0-2.609.986-3.029 2.456a.75.75 0 01-1.442 0C6.859 3.486 5.623 2.5 4.25 2.5zM8 14.25l-.345.666-.002-.001-.006-.003-.018-.01a7.643 7.643 0 01-.31-.17 22.075 22.075 0 01-3.434-2.414C2.045 10.731 0 8.35 0 5.5 0 2.836 2.086 1 4.25 1 5.797 1 7.153 1.802 8 3.02 8.847 1.802 10.203 1 11.75 1 13.914 1 16 2.836 16 5.5c0 2.85-2.045 5.231-3.885 6.818a22.08 22.08 0 01-3.744 2.584l-.018.01-.006.003h-.002L8 14.25zm0 0l.345.666a.752.752 0 01-.69 0L8 14.25z"/>"#;
/// The commit octicon, after a number of commits.
const COMMIT: &str = r#"<path fill-rule="evenodd" d="M10.5 7.75a2.5 2.5 0 11-5 0 2.5 2.5 0 015 0zm1.43.75a4.002 4.002 0 01-7.86 0H.75a.75.75 0 110-1.5h3.32a4.001 4.001 0 017.86 0h3.32a.75.75 0 110 1.5h-3.32z"/>"#;

/// The colors of a card. `tint` is the background of a name.
struct Look {
    title: String,
    link: String,
    tint: String,
    muted: String,
    background: String,
    border: String,
}

/// The default theme is the plugin's own look, without background or border. A
/// theme or a color of one's own replaces it.
fn look_of(card: &CardOptions, options: &MetricsContributorsOptions) -> Look {
    let own = card.colors.is_none()
        && card.style == Default::default()
        && options.theme.id == OverviewTheme::default_theme().id;
    if own {
        return Look {
            title: "#0366d6".into(),
            link: "#0366d6".into(),
            tint: "#58a6ff".into(),
            muted: "#959da5".into(),
            background: "none".into(),
            border: "none".into(),
        };
    }
    let palette = match &card.colors {
        Some(colors) => Palette::custom(colors),
        None => options.theme.palette(),
    }
    .styled(&card.style);
    Look {
        title: palette.accent.to_string(),
        link: palette.accent.to_string(),
        tint: palette.accent.to_string(),
        muted: palette.secondary_text.to_string(),
        background: palette.background.to_string(),
        border: palette.panel_stroke.to_string(),
    }
}

/// About how wide `text` is in 12px medium, per character so that narrow names
/// do not get wide labels.
fn width_of(text: &str) -> u32 {
    text.chars()
        .map(|c| match c {
            'i' | 'j' | 'l' | 'I' | '.' | '\'' | '|' => 3.3,
            'f' | 't' | 'r' | '-' | '[' | ']' => 4.6,
            'm' | 'w' | 'M' | 'W' => 10.2,
            c if c.is_ascii_uppercase() => 8.2,
            _ => 6.8,
        })
        .sum::<f32>()
        .ceil() as u32
}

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

/// A round picture, or the first letter when there is none.
fn avatar(
    svg: &mut String,
    contributor: &MetricsContributor,
    x: u32,
    y: u32,
    id: usize,
    look: &Look,
) {
    let radius = AVATAR / 2;
    let (cx, cy) = (x + radius, y + radius);
    match &contributor.avatar {
        Some(picture) => {
            let _ = write!(
                svg,
                r#"<clipPath id="a{id}"><circle cx="{cx}" cy="{cy}" r="{radius}"/></clipPath><image x="{x}" y="{y}" width="{AVATAR}" height="{AVATAR}" clip-path="url(#a{id})" href="{}"><title>{}</title></image>"#,
                picture.href(),
                escape(&contributor.login),
            );
        }
        None => {
            let initial = contributor.login.chars().take(1).collect::<String>();
            let _ = write!(
                svg,
                r#"<g><title>{}</title><circle cx="{cx}" cy="{cy}" r="{radius}" fill="{}" fill-opacity=".25"/><text x="{cx}" y="{}" class="sans" font-size="11" font-weight="600" text-anchor="middle" fill="{}">{}</text></g>"#,
                escape(&contributor.login),
                look.muted,
                cy + 4,
                look.link,
                escape(&initial.to_uppercase()),
            );
        }
    }
}

/// Every contributor as a label with the picture, the login and, when asked
/// for, the number of commits. Returns the height used up to.
fn people(
    svg: &mut String,
    data: &MetricsContributorsData,
    options: &MetricsContributorsOptions,
    look: &Look,
    top: u32,
) -> u32 {
    let (mut x, mut y) = (LEFT, top);
    for (index, contributor) in data.contributors.iter().enumerate() {
        let name = ellipsize(&contributor.login, 39);
        let name_width = width_of(&name);
        let count = contributor.contributions.to_string();
        // the number, a gap and the commit icon, with 7px on both sides
        let badge = if options.contributions {
            count.len() as u32 * 6 + 30
        } else {
            0
        };
        let named = AVATAR + 6 + name_width;
        let width = if badge > 0 {
            named + 6 + badge
        } else {
            named + 10
        };
        if x > LEFT && x + width > WIDTH - LEFT {
            x = LEFT;
            y += ROW;
        }
        let _ = write!(
            svg,
            r#"<rect x="{x}" y="{y}" width="{width}" height="{AVATAR}" rx="11" fill="{}" fill-opacity=".19"/>"#,
            look.tint,
        );
        avatar(svg, contributor, x, y, index, look);
        let _ = write!(
            svg,
            r#"<text x="{}" y="{}" class="sans" font-size="12" font-weight="500" textLength="{name_width}" lengthAdjust="spacingAndGlyphs" fill="{}">{}</text>"#,
            x + AVATAR + 6,
            y + 15,
            look.link,
            escape(&name),
        );
        if badge > 0 {
            // a second shade, round on the right like the label
            let left = x + named + 6;
            let _ = write!(
                svg,
                r#"<path d="M{left} {y}h{flat}a11 11 0 010 22h-{flat}z" fill="{tint}" fill-opacity=".07"/><text x="{}" y="{}" class="sans" font-size="11" fill="{link}">{count}</text><svg x="{}" y="{}" width="12" height="12" viewBox="0 0 16 16" fill="{link}">{COMMIT}</svg>"#,
                left + 7,
                y + 15,
                left + badge - 19,
                y + 5,
                flat = badge - 11,
                tint = look.tint,
                link = look.link,
            );
        }
        x += width + 10;
    }
    y + ROW
}

/// A heading and the pictures of each category.
fn categories(svg: &mut String, data: &MetricsContributorsData, look: &Look, mut y: u32) -> u32 {
    let step = AVATAR + 6;
    let per_row = (WIDTH - 2 * LEFT) / step;
    // clip ids after those of the list above
    let mut id = data.contributors.len();
    for category in &data.categories {
        let _ = write!(
            svg,
            r#"<text x="14" y="{}" class="sans" font-size="14" fill="{}">{}</text>"#,
            y + 14,
            look.title,
            escape(&ellipsize(&category.name, 56)),
        );
        y += 20;
        let mut column = 0;
        for login in &category.logins {
            let Some(contributor) = data.contributors.iter().find(|c| &c.login == login) else {
                continue;
            };
            if column == per_row {
                column = 0;
                y += AVATAR + 2;
            }
            avatar(svg, contributor, LEFT + column * step, y, id, look);
            column += 1;
            id += 1;
        }
        y += AVATAR + 8;
    }
    y
}

/// The title of the plugin: of a branch, or of a range.
fn title(data: &MetricsContributorsData) -> String {
    match &data.base {
        Some(base) => format!(
            "Contributors from {} to {}",
            ellipsize(base, 18),
            ellipsize(&data.head, 18)
        ),
        None => format!("Contributors of {}", ellipsize(&data.head, 36)),
    }
}

/// Draws the contributors of `data`.
pub fn render_metrics_contributors(
    data: &MetricsContributorsData,
    card: CardOptions,
    options: &MetricsContributorsOptions,
) -> String {
    let look = look_of(&card, options);
    let mut body = format!(
        r#"<svg x="13" y="10" width="16" height="16" viewBox="0 0 16 16" fill="{}">{ICON}</svg><text x="37" y="23" class="sans" font-size="16" fill="{}">{}</text>"#,
        look.muted,
        look.title,
        escape(&title(data)),
    );
    let mut y = 34;
    let note = |svg: &mut String, y: u32, text: &str| {
        let _ = write!(
            svg,
            r#"<text x="14" y="{}" class="sans" font-size="12" fill="{}">{text}</text>"#,
            y + 12,
            look.muted,
        );
        y + 20
    };
    if data.contributors.is_empty() {
        y = note(&mut body, y, "No contributors found in these commits");
    } else {
        // in the order the sections were asked for
        for section in &options.sections {
            match section {
                Section::Contributors => {
                    y = people(&mut body, data, options, &look, y);
                    let more = data.total - data.contributors.len();
                    if more > 0 {
                        y = note(&mut body, y, &format!("and {more} more"));
                    }
                }
                Section::Categories if data.categories.is_empty() => {
                    y = note(&mut body, y, "No changed file matched a category");
                }
                Section::Categories => y = categories(&mut body, data, &look, y),
            }
        }
        if data.truncated {
            let text = format!("Counted from the latest {} commits", data.commits);
            y = note(&mut body, y, &text);
        }
    }
    let height = y + 6;

    let border = if options.hide_border {
        "none"
    } else {
        &look.border
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" fill="none" role="img" aria-label="Contributors of {label}">{comment}<style>{css}</style>{defs}<rect x=".5" y=".5" width="{w}" height="{h}" rx="6" fill="{background}" stroke="{border}"/>{body}</svg>"#,
        label = escape(&data.repo),
        comment = color_comment(&card, options.theme.id),
        css = style(card.animate),
        defs = background_defs(&card.style),
        w = WIDTH - 1,
        h = height - 1,
        background = look.background,
    )
}
