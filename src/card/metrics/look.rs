//! What the cards drawn like the plugin's classic template share.

use crate::card::{
    CardOptions, OverviewTheme,
    render::{Palette, background_defs, color_comment, style},
};

/// The width of the classic template.
pub(crate) const WIDTH: u32 = 480;

/// The colors of a card.
pub(crate) struct Look {
    /// Titles and headings.
    pub title: String,
    /// Names on labels.
    pub link: String,
    /// The background of a label.
    pub tint: String,
    /// Lines of numbers.
    pub text: String,
    /// Icons in front of them.
    pub muted: String,
    background: String,
    border: String,
}

/// The default theme is the plugin's own look, without background or border. A
/// theme or a color of one's own replaces it.
pub(crate) fn look_of(card: &CardOptions, theme: &'static OverviewTheme) -> Look {
    let own = card.colors.is_none()
        && card.style == Default::default()
        && theme.id == OverviewTheme::default_theme().id;
    if own {
        return Look {
            title: "#0366d6".into(),
            link: "#0366d6".into(),
            tint: "#58a6ff".into(),
            text: "#777777".into(),
            muted: "#959da5".into(),
            background: "none".into(),
            border: "none".into(),
        };
    }
    let palette = match &card.colors {
        Some(colors) => Palette::custom(colors),
        None => theme.palette(),
    }
    .styled(&card.style);
    Look {
        title: palette.accent.to_string(),
        link: palette.accent.to_string(),
        tint: palette.accent.to_string(),
        text: palette.secondary_text.to_string(),
        muted: palette.secondary_text.to_string(),
        background: palette.background.to_string(),
        border: palette.panel_stroke.to_string(),
    }
}

/// The whole image around `body`.
pub(crate) fn document(
    body: &str,
    height: u32,
    label: &str,
    look: &Look,
    card: &CardOptions,
    theme: &'static OverviewTheme,
    hide_border: bool,
) -> String {
    let border = if hide_border { "none" } else { &look.border };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" fill="none" role="img" aria-label="{label}">{comment}<style>{css}</style>{defs}<rect x=".5" y=".5" width="{w}" height="{h}" rx="6" fill="{background}" stroke="{border}"/>{body}</svg>"#,
        label = escape(label),
        comment = color_comment(card, theme.id),
        css = style(card.animate),
        defs = background_defs(&card.style),
        w = WIDTH - 1,
        h = height - 1,
        background = look.background,
    )
}

/// Escapes for XML and drops what XML cannot hold at all.
pub(crate) fn escape(text: &str) -> String {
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

/// A 16px octicon in one color.
pub(crate) fn icon(path: &str, x: u32, y: u32, size: u32, color: &str) -> String {
    format!(
        r#"<svg x="{x}" y="{y}" width="{size}" height="{size}" viewBox="0 0 16 16" fill="{color}">{path}</svg>"#
    )
}

pub(crate) fn plural(count: u64) -> &'static str {
    if count == 1 { "" } else { "s" }
}
