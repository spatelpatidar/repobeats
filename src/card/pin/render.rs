//! The pin card: one repository with its description, language, stars and
//! forks.
//!
//! The layout, sizes and CSS follow the pin card of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (MIT). The card draws itself from its own theme ([`super::PinTheme`]).
//!
//! All dynamic text goes through `esc`.

use std::fmt::Write as _;

use super::{
    data::PinData,
    emoji::parse_emojis,
    icons,
    locale::{archived_label, template_label},
    options::{MAX_DESCRIPTION_LINES, PIN_CARD_WIDTH, PinOptions},
    theme::PinTheme,
};
use crate::card::CardOptions;

/// Padding of the card, in pixels.
const PADDING_X: f64 = 25.0;
const PADDING_Y: f64 = 35.0;
const ICON_SIZE: f64 = 16.0;
/// Characters in a line of description.
const DESCRIPTION_LINE_WIDTH: usize = 59;
/// The longest title, in characters, before it is cut with `...`.
const TITLE_LIMIT: usize = 35;
const LINE_HEIGHT: u32 = 10;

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
    fn resolve(theme: &PinTheme, options: &PinOptions) -> Self {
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

fn badge(label: &str, color: &str) -> String {
    format!(
        "<g data-testid=\"badge\" class=\"badge\" transform=\"translate(320, -18)\"><rect stroke=\"{color}\" stroke-width=\"1\" width=\"70\" height=\"20\" x=\"-12\" y=\"-14\" ry=\"10\" rx=\"10\"></rect><text x=\"23\" y=\"-5\" alignment-baseline=\"central\" dominant-baseline=\"central\" text-anchor=\"middle\" fill=\"{color}\">{label}</text></g>",
        color = esc(color),
        label = esc(label),
    )
}

// --------------------------------------------------------------------- card

/// The pin card of `data`, drawn as `options` ask. `card` decides whether the
/// card animates.
pub fn render_pin(data: &PinData, card: CardOptions, options: &PinOptions) -> String {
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
    let max_lines = options.description_lines.unwrap_or(MAX_DESCRIPTION_LINES) as usize;
    let lines = wrap_description(&description, max_lines);
    let line_count = options.description_lines.unwrap_or(lines.len() as u32);
    let tspans: String = lines
        .iter()
        .map(|line| format!("<tspan dy=\"1.2em\" x=\"25\">{}</tspan>", esc(line)))
        .collect();
    let height =
        options.height((if line_count > 1 { 120 } else { 110 }) + line_count * LINE_HEIGHT);

    let mut footer: Vec<(String, f64)> = Vec::new();
    if let Some(language) = &data.language {
        footer.push((
            format!(
                "<g data-testid=\"primary-lang\"><circle data-testid=\"lang-color\" cx=\"0\" cy=\"-5\" r=\"6\" fill=\"{}\" /><text data-testid=\"lang-name\" class=\"gray\" x=\"15\">{}</text></g>",
                esc(language.color),
                esc(&language.name)
            ),
            measure_text(&language.name, 12.0),
        ));
    }
    footer.extend(icon_with_count(icons::STAR, data.stars, "stargazers"));
    footer.extend(icon_with_count(icons::FORK, data.forks, "forkcount"));

    let badge = if data.template {
        badge(template_label(options.locale), &colors.text)
    } else if data.archived {
        badge(archived_label(options.locale), &colors.text)
    } else {
        String::new()
    };

    let mut spoken = format!("{}.", esc(&description));
    if let Some(language) = &data.language {
        let _ = write!(spoken, " Language: {}.", esc(&language.name));
    }
    let _ = write!(spoken, " Stars: {}. Forks: {}.", data.stars, data.forks);

    let animations = if card.animate {
        ""
    } else {
        "* { animation-duration: 0s !important; animation-delay: 0s !important; }"
    };
    let width = PIN_CARD_WIDTH;
    let mut svg = String::new();
    let _ = write!(
        svg,
        "<svg width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-labelledby=\"titleId descId\">"
    );
    let _ = write!(svg, "<!-- repobeats pin theme: {} -->", options.theme.id);
    let _ = write!(
        svg,
        "<title id=\"titleId\">{}</title><desc id=\"descId\">{spoken}</desc>",
        esc(&data.name_with_owner)
    );
    let _ = write!(
        svg,
        "<style>.header {{ font: 600 18px 'Segoe UI', Ubuntu, Sans-Serif; fill: {title}; animation: fadeInAnimation 0.8s ease-in-out forwards; }} @supports(-moz-appearance: auto) {{ .header {{ font-size: 15.5px; }} }} .description {{ font: 400 13px 'Segoe UI', Ubuntu, Sans-Serif; fill: {text} }} .gray {{ font: 400 12px 'Segoe UI', Ubuntu, Sans-Serif; fill: {text} }} .icon {{ fill: {icon} }} .badge {{ font: 600 11px 'Segoe UI', Ubuntu, Sans-Serif; }} .badge rect {{ opacity: 0.2 }} @keyframes fadeInAnimation {{ from {{ opacity: 0; }} to {{ opacity: 1; }} }} @media (prefers-reduced-motion: reduce) {{ * {{ animation-duration: 0s !important; animation-delay: 0s !important; }} }} {animations}</style>",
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
        icons::REPO,
        esc(&title),
    );
    let _ = write!(
        svg,
        "<g data-testid=\"main-card-body\" transform=\"translate(0, {})\">{badge}<text class=\"description\" x=\"25\" y=\"-5\">{tspans}</text><g transform=\"translate(30, {})\">{}</g></g></svg>",
        num(PADDING_Y + 20.0),
        height - 75,
        flex_row(&footer, 25.0),
    );
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::pin::data::PinLanguage;

    fn data() -> PinData {
        PinData {
            name_with_owner: "octocat/hello-world".to_owned(),
            name: "hello-world".to_owned(),
            description: Some("My first repository on GitHub".to_owned()),
            language: Some(PinLanguage {
                name: "Rust".to_owned(),
                color: "#dea584",
            }),
            archived: false,
            template: false,
            stars: 1_250,
            forks: 48,
        }
    }

    fn card(query: &str) -> String {
        let options = PinOptions::from_query(query).unwrap();
        render_pin(&data(), CardOptions::default(), &options)
    }

    #[test]
    fn numbers_are_shortened_like_readme_stats() {
        assert_eq!(k_format(0), "0");
        assert_eq!(k_format(999), "999");
        assert_eq!(k_format(1_000), "1k");
        assert_eq!(k_format(1_250), "1.3k");
        assert_eq!(k_format(12_340), "12.3k");
        assert_eq!(k_format(12_000), "12k");
    }

    #[test]
    fn short_text_is_one_line() {
        assert_eq!(word_wrap("a short text", 59), ["a short text"]);
        assert_eq!(word_wrap("", 59), Vec::<String>::new());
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
        assert_eq!(lines[0], "one two three four");
    }

    #[test]
    fn a_word_longer_than_a_line_stays_whole() {
        let long = "x".repeat(80);
        let lines = word_wrap(&format!("hi {long} bye"), 59);
        assert_eq!(lines, ["hi", long.as_str(), "bye"]);
    }

    #[test]
    fn extra_lines_are_cut_with_dots() {
        let text = vec!["word"; 60].join(" ");
        let lines = wrap_description(&text, 3);
        assert_eq!(lines.len(), 3);
        assert!(lines[2].ends_with("..."), "{lines:?}");
        assert!(!wrap_description("fits", 3)[0].ends_with("..."));
    }

    #[test]
    fn full_width_commas_break_lines() {
        assert_eq!(wrap_description("一，二，三", 3), ["一", "二", "三"]);
    }

    #[test]
    fn the_card_shows_name_description_language_stars_and_forks() {
        let svg = card("");
        assert!(
            svg.starts_with("<svg width=\"400\" height=\"120\""),
            "{svg}"
        );
        assert!(svg.contains("data-testid=\"header\">hello-world<"));
        assert!(svg.contains("My first repository on GitHub"));
        assert!(svg.contains("data-testid=\"lang-name\" class=\"gray\" x=\"15\">Rust<"));
        assert!(svg.contains("fill=\"#dea584\""));
        assert!(svg.contains("data-testid=\"stargazers\" class=\"gray\">1.3k<"));
        assert!(svg.contains("data-testid=\"forkcount\" class=\"gray\">48<"));
        assert!(svg.contains("theme: default-repocard"));
        assert!(!svg.contains("data-testid=\"badge\""));
    }

    #[test]
    fn show_owner_uses_the_full_name() {
        assert!(card("show_owner=true").contains("data-testid=\"header\">octocat/hello-world<"));
    }

    #[test]
    fn a_long_title_is_cut() {
        let mut long = data();
        long.name = "a".repeat(50);
        let svg = render_pin(&long, CardOptions::default(), &PinOptions::default());
        assert!(svg.contains(&format!(">{}...<", "a".repeat(35))));
    }

    #[test]
    fn height_follows_the_description() {
        assert!(card("").starts_with("<svg width=\"400\" height=\"120\""));
        let mut long = data();
        long.description = Some(vec!["word"; 40].join(" "));
        let svg = render_pin(&long, CardOptions::default(), &PinOptions::default());
        assert!(
            svg.starts_with("<svg width=\"400\" height=\"150\""),
            "{svg}"
        );
        let options = PinOptions::from_query("description_lines_count=1").unwrap();
        let one = render_pin(&long, CardOptions::default(), &options);
        assert!(
            one.starts_with("<svg width=\"400\" height=\"120\""),
            "{one}"
        );
        assert_eq!(one.matches("<tspan").count(), 1);
    }

    #[test]
    fn a_missing_description_has_a_placeholder() {
        let mut empty = data();
        empty.description = None;
        let svg = render_pin(&empty, CardOptions::default(), &PinOptions::default());
        assert!(svg.contains("No description provided"));
        assert!(svg.starts_with("<svg width=\"400\" height=\"120\""));
    }

    #[test]
    fn emoji_shortcodes_in_the_description_are_turned_into_emoji() {
        let mut emoji = data();
        emoji.description = Some(":rocket: fast".to_owned());
        let svg = render_pin(&emoji, CardOptions::default(), &PinOptions::default());
        assert!(svg.contains("🚀 fast"));
    }

    #[test]
    fn zero_counts_and_no_language_are_left_out() {
        let mut bare = data();
        bare.stars = 0;
        bare.forks = 0;
        bare.language = None;
        let svg = render_pin(&bare, CardOptions::default(), &PinOptions::default());
        assert!(!svg.contains("stargazers") && !svg.contains("forkcount"));
        assert!(!svg.contains("primary-lang"));
    }

    #[test]
    fn the_footer_items_are_spaced_by_their_own_widths() {
        let svg = card("");
        let rust = measure_text("Rust", 12.0);
        let stars_x = num(rust + 25.0);
        assert!(
            svg.contains(&format!("<g transform=\"translate({stars_x}, 0)\">")),
            "{svg}"
        );
        // with no language the stars come first
        let mut no_language = data();
        no_language.language = None;
        let svg = render_pin(&no_language, CardOptions::default(), &PinOptions::default());
        assert!(svg.contains("translate(0, 0)\"><svg class=\"icon\" y=\"-12\""));
    }

    #[test]
    fn template_and_archived_get_a_badge() {
        let mut template = data();
        template.template = true;
        let svg = render_pin(&template, CardOptions::default(), &PinOptions::default());
        assert!(svg.contains("data-testid=\"badge\"") && svg.contains(">Template<"));
        let mut archived = data();
        archived.archived = true;
        let svg = render_pin(&archived, CardOptions::default(), &PinOptions::default());
        assert!(svg.contains(">Archived<"));
        // a template that is also archived shows the template badge, as in the original
        archived.template = true;
        let both = render_pin(&archived, CardOptions::default(), &PinOptions::default());
        assert!(both.contains(">Template<") && !both.contains(">Archived<"));
    }

    #[test]
    fn dynamic_text_is_escaped() {
        let mut hostile = data();
        hostile.name = "<script>&".to_owned();
        hostile.name_with_owner = "a/<script>&".to_owned();
        hostile.description = Some("<img onerror=x> & \"quotes\"".to_owned());
        hostile.language = Some(PinLanguage {
            name: "<b>".to_owned(),
            color: "#333",
        });
        let svg = render_pin(&hostile, CardOptions::default(), &PinOptions::default());
        assert!(!svg.contains("<script>") && !svg.contains("<img") && !svg.contains("<b>"));
        assert!(svg.contains("&lt;script&gt;&amp;"));
        assert!(svg.contains("&lt;img onerror=x&gt; &amp; &quot;quotes&quot;"));
    }

    #[test]
    fn colors_replace_the_theme() {
        let svg = card(
            "title_color=ff0000&text_color=00ff00&icon_color=0000ff&bg_color=111111&border_color=222222",
        );
        for color in ["#ff0000", "#00ff00", "#0000ff", "#111111", "#222222"] {
            assert!(svg.contains(color), "{color}");
        }
    }

    #[test]
    fn gradients_and_borders() {
        let svg = card("theme=ambient-gradient");
        assert!(svg.contains("<linearGradient id=\"gradient\" gradientTransform=\"rotate(35)\""));
        assert!(svg.contains("fill=\"url(#gradient)\""));
        assert!(svg.contains("stroke-opacity=\"1\""));
        assert!(card("hide_border=true").contains("stroke-opacity=\"0\""));
        assert!(card("border_radius=12").contains("rx=\"12\""));
    }

    #[test]
    fn animation_can_be_turned_off() {
        let off = CardOptions {
            animate: false,
            ..CardOptions::default()
        };
        let svg = render_pin(&data(), off, &PinOptions::default());
        assert!(svg.contains(
            "* { animation-duration: 0s !important; animation-delay: 0s !important; }</style>"
        ));
        assert!(!card("").contains(
            "animation-duration: 0s !important; animation-delay: 0s !important; }</style>"
        ));
    }

    #[test]
    fn every_theme_draws_a_card() {
        use crate::card::pin::theme::PIN_THEMES;
        for theme in PIN_THEMES {
            let svg = card(&format!("theme={}", theme.id));
            assert!(svg.starts_with("<svg"), "{}", theme.id);
            assert!(svg.contains(&format!("theme: {}", theme.id)));
            assert!(svg.ends_with("</svg>"));
        }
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
