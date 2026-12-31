//! The SVG: where the snippet comes from, then its diff.

use std::fmt::Write as _;

use super::{
    data::{LineKind, MetricsCodeData, MetricsCodeSnippet},
    options::MetricsCodeOptions,
};
use crate::card::{
    CardOptions,
    render::{Palette, background_defs, color_comment, ellipsize, style},
};

const WIDTH: u32 = 680;
const LINE_HEIGHT: u32 = 18;
const ADDED: &str = "#2ea043";
const REMOVED: &str = "#f85149";
/// The code file octicon (MIT, GitHub).
const ICON: &str = r#"<path fill-rule="evenodd" d="M4 1.75C4 .784 4.784 0 5.75 0h5.586c.464 0 .909.184 1.237.513l2.914 2.914c.329.328.513.773.513 1.237v8.586A1.75 1.75 0 0114.25 15h-9a.75.75 0 010-1.5h9a.25.25 0 00.25-.25V6h-2.75A1.75 1.75 0 0110 4.25V1.5H5.75a.25.25 0 00-.25.25v2.5a.75.75 0 01-1.5 0v-2.5zm7.5-.188V4.25c0 .138.112.25.25.25h2.688a.252.252 0 00-.011-.013l-2.914-2.914a.272.272 0 00-.013-.011zM5.72 6.72a.75.75 0 000 1.06l1.47 1.47-1.47 1.47a.75.75 0 101.06 1.06l2-2a.75.75 0 000-1.06l-2-2a.75.75 0 00-1.06 0zM3.28 7.78a.75.75 0 00-1.06-1.06l-2 2a.75.75 0 000 1.06l2 2a.75.75 0 001.06-1.06L1.81 9.25l1.47-1.47z"/>"#;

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

fn snippet(svg: &mut String, code: &MetricsCodeSnippet, palette: &Palette) -> u32 {
    let (muted, accent) = (&palette.secondary_text, &palette.accent);
    let _ = write!(
        svg,
        r#"<text x="16" y="56" class="sans" font-size="12" fill="{muted}">From <tspan fill="{accent}">{}</tspan> on {}</text>"#,
        escape(&ellipsize(&code.repo, 60)),
        code.at.format("%-d %b %Y, %H:%M UTC"),
    );
    let _ = write!(
        svg,
        r#"<text x="16" y="76" class="sans" font-size="13" fill="{muted}">{}</text>"#,
        escape(&ellipsize(&code.message, 90)),
    );
    let _ = write!(
        svg,
        r#"<text x="16" y="96" class="mono" font-size="12" fill="{muted}" xml:space="preserve"><tspan fill="{accent}">{}</tspan>  {}  <tspan fill="{ADDED}">++{}</tspan> <tspan fill="{REMOVED}">--{}</tspan></text>"#,
        escape(&code.sha),
        escape(&ellipsize(&code.filename, 62)),
        code.additions,
        code.deletions,
    );

    let top = 110;
    let rows = code.lines.len() as u32 + u32::from(code.truncated);
    let height = rows * LINE_HEIGHT + 12;
    let _ = write!(
        svg,
        r#"<rect x="12" y="{top}" width="{}" height="{height}" rx="6" fill="{muted}" fill-opacity=".08"/>"#,
        WIDTH - 24,
    );
    let mut y = top + 6;
    for line in &code.lines {
        let color = match line.kind {
            LineKind::Added => ADDED,
            LineKind::Removed => REMOVED,
            LineKind::Header => accent,
            LineKind::Context => muted,
        };
        if matches!(line.kind, LineKind::Added | LineKind::Removed) {
            let _ = write!(
                svg,
                r#"<rect x="12" y="{y}" width="{}" height="{LINE_HEIGHT}" fill="{color}" fill-opacity=".14"/>"#,
                WIDTH - 24,
            );
        }
        let _ = write!(
            svg,
            r#"<text x="22" y="{}" class="mono" font-size="12" fill="{color}" xml:space="preserve">{}</text>"#,
            y + 13,
            escape(&line.text),
        );
        y += LINE_HEIGHT;
    }
    if code.truncated {
        let _ = write!(
            svg,
            r#"<text x="22" y="{}" class="mono" font-size="12" fill="{muted}">…</text>"#,
            y + 13,
        );
    }
    top + height + 14
}

/// Draws the snippet of `data`.
pub fn render_metrics_code(
    data: &MetricsCodeData,
    card: CardOptions,
    options: &MetricsCodeOptions,
) -> String {
    let palette = &match &card.colors {
        Some(colors) => Palette::custom(colors),
        None => options.theme.palette(),
    }
    .styled(&card.style);
    let mut body = format!(
        r#"<svg x="16" y="15" width="16" height="16" viewBox="0 0 16 16" fill="{accent}">{ICON}</svg><text x="40" y="28" class="sans" font-size="16" font-weight="600" fill="{accent}">Code snippet of the day</text>"#,
        accent = palette.accent,
    );
    let height = match &data.snippet {
        Some(code) => snippet(&mut body, code, palette),
        None => {
            let _ = write!(
                body,
                r#"<text x="16" y="58" class="sans" font-size="12" fill="{}">No recent code snippet found</text>"#,
                palette.secondary_text
            );
            74
        }
    };

    let border = if options.hide_border {
        "none"
    } else {
        &palette.panel_stroke
    };
    // a login is letters, digits and hyphens: nothing to escape
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" fill="none" role="img" aria-label="Code snippet of {login}">{comment}<style>{css}</style>{defs}<rect x=".5" y=".5" width="{w}" height="{h}" rx="6" fill="{background}" stroke="{border}"/>{body}</svg>"#,
        login = data.login,
        comment = color_comment(&card, options.theme.id),
        css = style(card.animate),
        defs = background_defs(&card.style),
        w = WIDTH - 1,
        h = height - 1,
        background = palette.background,
    )
}
