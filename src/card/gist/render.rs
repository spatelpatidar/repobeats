//! The gist card: one gist with its description, language, stars and forks.
//!
//! The layout, sizes and CSS follow the gist card of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (MIT). The card draws itself from its own theme ([`super::GistTheme`]).
//!
//! All dynamic text goes through `esc`.

use std::fmt::Write as _;

use super::{
    data::GistData,
    icons,
    options::{GIST_CARD_WIDTH, GIST_MAX_DESCRIPTION_LINES, GistOptions},
    theme::GistTheme,
};
use crate::card::{CardOptions, pin::parse_emojis};

/// Padding of the card, in pixels.
const PADDING_X: f64 = 25.0;
const PADDING_Y: f64 = 35.0;
const ICON_SIZE: f64 = 16.0;
/// Characters in a line of description.
const DESCRIPTION_LINE_WIDTH: usize = 59;
/// The longest title, in characters, before it is cut with `...`.
const TITLE_LIMIT: usize = 35;

// ------------------------------------------------------------------ helpers

/// Escapes text for SVG content and attribute values.
fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// A number for an SVG attribute: at most 2 decimals, no trailing zeros.
fn num(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// `1234` as `1.2k`, `12000` as `12k`, as github-readme-stats writes them.
fn k_format(value: u64) -> String {
    if value < 1_000 {
        return value.to_string();
    }
    let text = format!("{:.1}", ((value as f64 / 1_000.0) * 10.0).round() / 10.0);
    format!("{}k", text.trim_end_matches('0').trim_end_matches('.'))
}

const WIDTHS: [f64; 127] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2796875, 0.2765625,
    0.3546875, 0.5546875, 0.5546875, 0.8890625, 0.665625, 0.190625, 0.3328125, 0.3328125,
    0.3890625, 0.5828125, 0.2765625, 0.3328125, 0.2765625, 0.3015625, 0.5546875, 0.5546875,
    0.5546875, 0.5546875, 0.5546875, 0.5546875, 0.5546875, 0.5546875, 0.5546875, 0.5546875,
    0.2765625, 0.2765625, 0.584375, 0.5828125, 0.584375, 0.5546875, 1.0140625, 0.665625, 0.665625,
    0.721875, 0.721875, 0.665625, 0.609375, 0.7765625, 0.721875, 0.2765625, 0.5, 0.665625,
    0.5546875, 0.8328125, 0.721875, 0.7765625, 0.665625, 0.7765625, 0.721875, 0.665625, 0.609375,
    0.721875, 0.665625, 0.94375, 0.665625, 0.665625, 0.609375, 0.2765625, 0.3546875, 0.2765625,
    0.4765625, 0.5546875, 0.3328125, 0.5546875, 0.5546875, 0.5, 0.5546875, 0.5546875, 0.2765625,
    0.5546875, 0.5546875, 0.221875, 0.240625, 0.5, 0.221875, 0.8328125, 0.5546875, 0.5546875,
    0.5546875, 0.5546875, 0.3328125, 0.5, 0.2765625, 0.5546875, 0.5, 0.721875, 0.5, 0.5, 0.5,
    0.3546875, 0.259375, 0.353125, 0.5890625,
];

/// The width of `text` in pixels at `font_size`, from the glyph widths of
/// Segoe UI. Characters outside the table count as an average one.
fn measure_text(text: &str, font_size: f64) -> f64 {
    const AVERAGE: f64 = 0.527_927_631_578_947_1;
    text.chars()
        .map(|c| WIDTHS.get(c as usize).copied().unwrap_or(AVERAGE))
        .sum::<f64>()
        * font_size
}

// -------------------------------------------------------------- description

/// `text` broken into lines of at most `width` characters at spaces, the way
/// the `word-wrap` package does it: a word longer than a line stays whole.
/// Whitespace between lines is dropped.
fn word_wrap(text: &str, width: usize) -> Vec<String> {
    let chars: Vec<char> = text
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .collect();
    let mut lines = Vec::new();
    let mut pos = 0;
    while pos < chars.len() {
        let limit = width.min(chars.len() - pos);
        // The longest stretch of at most `width` characters that ends at a
        // space or at the end of the text.
        let fit = (1..=limit).rev().find(|&take| {
            let end = pos + take;
            end == chars.len() || chars[end] == ' '
        });
        let take = fit.unwrap_or_else(|| {
            // One word longer than a line: take all of it.
            chars[pos..]
                .iter()
                .position(|&c| c == ' ')
                .unwrap_or(chars.len() - pos)
                .max(1)
        });
        let line: String = chars[pos..pos + take].iter().collect();
        lines.push(line.trim().to_owned());
        pos += take;
        while pos < chars.len() && chars[pos] == ' ' {
            pos += 1;
        }
    }
    lines
}

/// The description as at most `max_lines` lines, the last ending in `...` when
/// the text did not fit. A description with full-width commas (`，`) breaks at
/// them instead, as in github-readme-stats.
fn wrap_description(text: &str, max_lines: usize) -> Vec<String> {
    let wrapped: Vec<String> = if text.contains('，') {
        text.split('，')
            .map(|part| part.trim().to_owned())
            .collect()
    } else {
        word_wrap(text, DESCRIPTION_LINE_WIDTH)
    };
    let mut lines: Vec<String> = wrapped.iter().take(max_lines).cloned().collect();
    if wrapped.len() > max_lines
        && let Some(last) = lines.last_mut()
    {
        last.push_str("...");
    }
    lines.retain(|line| !line.is_empty());
    lines
}

// ------------------------------------------------------------------- colors

/// The colors a card is drawn with, as CSS text. `background` is
/// `url(#gradient)` when the theme or the query asks for a gradient.
struct Colors {
    title: String,
    icon: String,
    text: String,
    background: String,
    gradient: String,
    border: String,
}

impl Colors {
    fn resolve(theme: &GistTheme, options: &GistOptions) -> Self {
        let set = &options.colors;
        let pick =
            |own: &Option<String>, theme: &str| own.clone().unwrap_or_else(|| theme.to_owned());
        let background = pick(&set.background, theme.background);
        // A gradient is `angle,hex,hex,...`. `rgba(...)` also has commas, but starts with a letter.
        let is_gradient = background
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || c == '-');
        let (background, gradient) = if is_gradient {
            let mut parts = background.split(',');
            let angle = parts.next().unwrap_or("0").to_owned();
            let stops: Vec<&str> = parts.collect();
            let mut markup = format!(
                "<defs><linearGradient id=\"gradient\" gradientTransform=\"rotate({})\" gradientUnits=\"userSpaceOnUse\">",
                esc(&angle)
            );
            for (index, stop) in stops.iter().enumerate() {
                let offset = index as f64 * 100.0 / (stops.len().saturating_sub(1).max(1)) as f64;
                let _ = write!(
                    markup,
                    "<stop offset=\"{}%\" stop-color=\"#{}\" />",
                    num(offset),
                    esc(stop)
                );
            }
            markup.push_str("</linearGradient></defs>");
            ("url(#gradient)".to_owned(), markup)
        } else {
            (background, String::new())
        };
        Self {
            title: pick(&set.title, theme.title),
            icon: pick(&set.icon, theme.icon),
            text: pick(&set.text, theme.text),
            border: pick(&set.border, theme.border),
            background,
            gradient,
        }
    }
}

// ------------------------------------------------------------------- pieces

/// `items` side by side, each followed by its size and `gap` pixels.
fn flex_row(items: &[(String, f64)], gap: f64) -> String {
    let mut out = String::new();
    let mut x = 0.0;
    for (item, size) in items {
        let _ = write!(out, "<g transform=\"translate({}, 0)\">{item}</g>", num(x));
        x += size + gap;
    }
    out
}

/// The icon and the number after it. Like github-readme-stats, a count of 0 is
/// left out.
fn icon_with_count(icon: &str, count: u64, test_id: &str) -> Option<(String, f64)> {
    if count == 0 {
        return None;
    }
    let shown = k_format(count);
    let size = ICON_SIZE + measure_text(&shown, 12.0);
    let markup = flex_row(
        &[
            (
                format!(
                    "<svg class=\"icon\" y=\"-12\" viewBox=\"0 0 16 16\" version=\"1.1\" width=\"16\" height=\"16\">{icon}</svg>"
                ),
                0.0,
            ),
            (
                format!("<text data-testid=\"{test_id}\" class=\"gray\">{shown}</text>"),
                0.0,
            ),
        ],
        20.0,
    );
    Some((markup, size))
}

// --------------------------------------------------------------------- card

/// The gist card of `data`, drawn as `options` ask. `card` decides whether the
/// card animates.
pub fn render_gist(data: &GistData, card: CardOptions, options: &GistOptions) -> String {
    let colors = Colors::resolve(&options.theme, options);

    let header = if options.show_owner {
        &data.name_with_owner
    } else {
        &data.name
    };
    let title = if header.chars().count() > TITLE_LIMIT {
        format!(
            "{}...",
            header.chars().take(TITLE_LIMIT).collect::<String>()
        )
    } else {
        header.clone()
    };

    let description = parse_emojis(
        data.description
            .as_deref()
            .unwrap_or("No description provided"),
    );
    let lines = wrap_description(&description, GIST_MAX_DESCRIPTION_LINES as usize);
    let line_count = lines.len() as u32;
    let tspans: String = lines
        .iter()
        .map(|line| format!("<tspan dy=\"1.2em\" x=\"25\">{}</tspan>", esc(line)))
        .collect();
    let line_height = if line_count > 3 { 12 } else { 10 };
    let height =
        options.height((if line_count > 1 { 120 } else { 110 }) + line_count * line_height);

    let mut footer: Vec<(String, f64)> = vec![(
        format!(
            "<g data-testid=\"primary-lang\"><circle data-testid=\"lang-color\" cx=\"0\" cy=\"-5\" r=\"6\" fill=\"{}\" /><text data-testid=\"lang-name\" class=\"gray\" x=\"15\">{}</text></g>",
            esc(data.language.color),
            esc(&data.language.name)
        ),
        measure_text(&data.language.name, 12.0),
    )];
    footer.extend(
        data.stars
            .and_then(|stars| icon_with_count(icons::STAR, stars, "starsCount")),
    );
    footer.extend(
        data.forks
            .and_then(|forks| icon_with_count(icons::FORK, forks, "forksCount")),
    );

    let mut spoken = format!(
        "{}. Language: {}.",
        esc(&description),
        esc(&data.language.name)
    );
    if let Some(stars) = data.stars {
        let _ = write!(spoken, " Stars: {stars}.");
    }
    if let Some(forks) = data.forks {
        let _ = write!(spoken, " Forks: {forks}.");
    }

    let animations = if card.animate {
        ""
    } else {
        "* { animation-duration: 0s !important; animation-delay: 0s !important; }"
    };
    let width = GIST_CARD_WIDTH;
    let mut svg = String::new();
    let _ = write!(
        svg,
        "<svg width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-labelledby=\"titleId descId\">"
    );
    let _ = write!(svg, "<!-- repobeats gist theme: {} -->", options.theme.id);
    let _ = write!(
        svg,
        "<title id=\"titleId\">{}</title><desc id=\"descId\">{spoken}</desc>",
        esc(&data.name_with_owner)
    );
    let _ = write!(
        svg,
        "<style>.header {{ font: 600 18px 'Segoe UI', Ubuntu, Sans-Serif; fill: {title}; animation: fadeInAnimation 0.8s ease-in-out forwards; }} @supports(-moz-appearance: auto) {{ .header {{ font-size: 15.5px; }} }} .description {{ font: 400 13px 'Segoe UI', Ubuntu, Sans-Serif; fill: {text} }} .gray {{ font: 400 12px 'Segoe UI', Ubuntu, Sans-Serif; fill: {text} }} .icon {{ fill: {icon} }} @keyframes fadeInAnimation {{ from {{ opacity: 0; }} to {{ opacity: 1; }} }} @media (prefers-reduced-motion: reduce) {{ * {{ animation-duration: 0s !important; animation-delay: 0s !important; }} }} {animations}</style>",
        title = colors.title,
        text = colors.text,
        icon = colors.icon,
    );
    svg.push_str(&colors.gradient);
    let _ = write!(
        svg,
        "<rect data-testid=\"card-bg\" x=\"0.5\" y=\"0.5\" rx=\"{}\" height=\"99%\" stroke=\"{}\" width=\"{}\" fill=\"{}\" stroke-opacity=\"{}\"/>",
        num(options.border_radius),
        esc(&colors.border),
        width - 1,
        esc(&colors.background),
        u8::from(!options.hide_border),
    );
    let _ = write!(
        svg,
        "<g data-testid=\"card-title\" transform=\"translate({}, {})\"><g transform=\"translate(0, 0)\"><svg class=\"icon\" x=\"0\" y=\"-13\" viewBox=\"0 0 16 16\" version=\"1.1\" width=\"16\" height=\"16\">{}</svg></g><g transform=\"translate(25, 0)\"><text x=\"0\" y=\"0\" class=\"header\" data-testid=\"header\">{}</text></g></g>",
        num(PADDING_X),
        num(PADDING_Y),
        icons::GIST,
        esc(&title),
    );
    let _ = write!(
        svg,
        "<g data-testid=\"main-card-body\" transform=\"translate(0, {})\"><text class=\"description\" x=\"25\" y=\"-5\">{tspans}</text><g transform=\"translate(30, {})\">{}</g></g></svg>",
        num(PADDING_Y + 20.0),
        height - 75,
        flex_row(&footer, 25.0),
    );
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::gist::data::GistLanguage;

    fn data() -> GistData {
        GistData {
            owner: "octocat".to_owned(),
            name: "hello.rs".to_owned(),
            name_with_owner: "octocat/hello.rs".to_owned(),
            description: Some("A few helpers for my scripts :rocket:".to_owned()),
            language: GistLanguage {
                name: "Rust".to_owned(),
                color: "#dea584",
            },
            stars: Some(1_250),
            forks: Some(48),
        }
    }

    fn card(query: &str) -> String {
        let options = GistOptions::from_query(query).unwrap();
        render_gist(&data(), CardOptions::default(), &options)
    }

    #[test]
    fn numbers_are_shortened_like_readme_stats() {
        assert_eq!(k_format(0), "0");
        assert_eq!(k_format(999), "999");
        assert_eq!(k_format(1_250), "1.3k");
        assert_eq!(k_format(12_000), "12k");
    }

    #[test]
    fn long_text_breaks_at_spaces() {
        let text = "one two three four five six seven eight nine ten eleven twelve thirteen";
        let lines = word_wrap(text, 20);
        assert!(
            lines.iter().all(|line| line.chars().count() <= 20),
            "{lines:?}"
        );
        assert_eq!(lines.join(" "), text);
    }

    #[test]
    fn extra_lines_are_cut_with_dots() {
        let text = vec!["word"; 400].join(" ");
        let lines = wrap_description(&text, 10);
        assert_eq!(lines.len(), 10);
        assert!(lines[9].ends_with("..."), "{lines:?}");
    }

    #[test]
    fn the_card_shows_name_description_language_stars_and_forks() {
        let svg = card("");
        assert!(
            svg.starts_with("<svg width=\"400\" height=\"120\""),
            "{svg}"
        );
        assert!(svg.contains("data-testid=\"header\">hello.rs<"));
        assert!(svg.contains("A few helpers for my scripts 🚀"));
        assert!(svg.contains("data-testid=\"lang-name\" class=\"gray\" x=\"15\">Rust<"));
        assert!(svg.contains("fill=\"#dea584\""));
        assert!(svg.contains("data-testid=\"starsCount\" class=\"gray\">1.3k<"));
        assert!(svg.contains("data-testid=\"forksCount\" class=\"gray\">48<"));
        assert!(svg.contains("theme: default "));
        assert!(svg.ends_with("</svg>"));
    }

    #[test]
    fn show_owner_uses_the_full_name() {
        assert!(card("show_owner=true").contains("data-testid=\"header\">octocat/hello.rs<"));
    }

    #[test]
    fn unknown_counts_are_left_out() {
        let mut unknown = data();
        unknown.stars = None;
        unknown.forks = Some(0);
        let svg = render_gist(&unknown, CardOptions::default(), &GistOptions::default());
        assert!(!svg.contains("starsCount") && !svg.contains("forksCount"));
    }

    #[test]
    fn text_is_escaped() {
        let mut evil = data();
        evil.name = "<b>&\"x\"".to_owned();
        evil.description = Some("</text><script>alert(1)</script>".to_owned());
        let svg = render_gist(&evil, CardOptions::default(), &GistOptions::default());
        assert!(!svg.contains("<script>") && !svg.contains("<b>"));
        assert!(svg.contains("&lt;script&gt;"));
    }

    #[test]
    fn a_long_title_is_cut() {
        let mut long = data();
        long.name = "a".repeat(50);
        let svg = render_gist(&long, CardOptions::default(), &GistOptions::default());
        assert!(svg.contains(&format!("{}...<", "a".repeat(35))));
    }

    #[test]
    fn height_grows_with_the_description() {
        let mut long = data();
        long.description = Some(vec!["word"; 40].join(" "));
        let svg = render_gist(&long, CardOptions::default(), &GistOptions::default());
        assert!(
            svg.starts_with("<svg width=\"400\" height=\"168\""),
            "{}",
            &svg[..60]
        );
    }

    #[test]
    fn border_hidden_and_animation_off() {
        assert!(card("hide_border=true").contains("stroke-opacity=\"0\""));
        let options = GistOptions::default();
        let svg = render_gist(
            &data(),
            CardOptions {
                animate: false,
                ..CardOptions::default()
            },
            &options,
        );
        assert!(svg.contains("* { animation-duration: 0s !important;"));
    }
    #[test]
    fn card_height_sets_the_height_and_keeps_the_footer_at_the_bottom() {
        let natural = card("");
        assert!(natural.starts_with("<svg width=\"400\" height=\"120\""));
        let tall = card("card_height=250");
        assert!(tall.starts_with("<svg width=\"400\" height=\"250\" viewBox=\"0 0 400 250\""));
        // the footer moves down with the bottom edge: 250 - 75
        assert!(tall.contains("translate(30, 175)"), "{tall}");
        assert!(natural.contains("translate(30, 45)"));
        // a little shorter than the text needs is allowed, much shorter is not
        assert!(card("card_height=112").starts_with("<svg width=\"400\" height=\"112\""));
        assert!(card("card_height=100").starts_with("<svg width=\"400\" height=\"110\""));
    }
}
