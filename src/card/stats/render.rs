//! The stats card: stars, commits, pull requests, issues, contributions and a
//! rank.
//!
//! The layout, sizes, rank circle and animation timings follow the stats card
//! of [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (MIT). The card draws itself from its own theme ([`super::StatsTheme`]).
//!
//! All dynamic text goes through `esc`.

use std::fmt::Write as _;

use thiserror::Error;

use super::{
    data::StatsData,
    icons,
    options::{NumberFormat, RankIcon, Stat, StatsOptions},
    theme::StatsTheme,
};
use crate::card::CardOptions;

const CARD_MIN_WIDTH: f64 = 287.0;
const CARD_DEFAULT_WIDTH: f64 = 287.0;
const RANK_CARD_MIN_WIDTH: f64 = 420.0;
const RANK_CARD_DEFAULT_WIDTH: f64 = 450.0;
const RANK_ONLY_CARD_MIN_WIDTH: f64 = 290.0;
const RANK_ONLY_CARD_DEFAULT_WIDTH: f64 = 290.0;

/// Padding of the card, in pixels.
const PADDING_X: f64 = 25.0;
const PADDING_Y: f64 = 35.0;

/// Why a stats card could not be drawn.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum StatsError {
    #[error("could not render the stats card: either stats or the rank are required")]
    NothingToShow,
}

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

/// `value` with `decimals` decimals, ties rounded up like JavaScript's
/// `toFixed`.
fn to_fixed(value: f64, decimals: u32) -> String {
    let factor = 10_f64.powi(decimals as i32);
    format!(
        "{:.*}",
        decimals as usize,
        (value * factor).round() / factor
    )
}

/// `1234` as `1.2k`. With a `precision` the number always gets the `k` and
/// that many decimals (`5` is `0.0k` at precision 1), as in
/// github-readme-stats.
fn k_format(value: u64, precision: Option<u8>) -> String {
    if let Some(precision) = precision {
        return format!(
            "{}k",
            to_fixed(value as f64 / 1_000.0, u32::from(precision))
        );
    }
    if value < 1_000 {
        return value.to_string();
    }
    let text = to_fixed(value as f64 / 1_000.0, 1);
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

// ------------------------------------------------------------------- colors

/// The colors a card is drawn with, as CSS text. `background` is
/// `url(#gradient)` when the theme or the query asks for a gradient.
struct Colors {
    title: String,
    ring: String,
    icon: String,
    text: String,
    background: String,
    gradient: String,
    border: String,
}

impl Colors {
    fn resolve(theme: &StatsTheme, options: &StatsOptions) -> Self {
        let set = &options.colors;
        let pick =
            |own: &Option<String>, theme: &str| own.clone().unwrap_or_else(|| theme.to_owned());
        let title = pick(&set.title, theme.title);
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
            ring: pick(&set.ring, &title),
            icon: pick(&set.icon, theme.icon),
            text: pick(&set.text, theme.text),
            border: pick(&set.border, theme.border),
            title,
            background,
            gradient,
        }
    }
}

// -------------------------------------------------------------------- lines

/// One stat of the card, ready to draw.
struct Line {
    stat: Stat,
    icon: &'static str,
    label: String,
    /// The value as shown, without the unit.
    shown: String,
    /// The value as read out to screen readers.
    spoken: String,
    unit: Option<&'static str>,
}

/// The ` (2024)` after `Total Commits`.
fn commits_suffix(options: &StatsOptions) -> String {
    if options.include_all_commits {
        String::new()
    } else if let Some(year) = options.commits_year {
        format!(" ({year})")
    } else {
        " (last year)".to_owned()
    }
}

fn lines(data: &StatsData, options: &StatsOptions) -> Vec<Line> {
    let precision = options.number_precision;
    let count = |value: u64| {
        if options.number_format == NumberFormat::Long {
            value.to_string()
        } else {
            k_format(value, precision)
        }
    };
    Stat::ALL
        .into_iter()
        .filter(|stat| options.shows(*stat))
        .map(|stat| {
            let (icon, label, value) = match stat {
                Stat::Stars => (
                    icons::STAR,
                    "Total Stars Earned".to_owned(),
                    data.total_stars,
                ),
                Stat::Commits => (
                    icons::COMMITS,
                    format!("Total Commits{}", commits_suffix(options)),
                    data.total_commits,
                ),
                Stat::Prs => (icons::PRS, "Total PRs".to_owned(), data.total_prs),
                Stat::PrsMerged => (
                    icons::PRS_MERGED,
                    "Total PRs Merged".to_owned(),
                    data.total_prs_merged,
                ),
                Stat::PrsMergedPercentage => {
                    let percentage = to_fixed(
                        data.merged_prs_percentage,
                        u32::from(precision.unwrap_or(2)),
                    );
                    return Line {
                        stat,
                        icon: icons::PRS_MERGED_PERCENTAGE,
                        label: "Merged PRs Percentage".to_owned(),
                        spoken: percentage.clone(),
                        shown: percentage,
                        unit: Some("%"),
                    };
                }
                Stat::Reviews => (
                    icons::REVIEWS,
                    "Total PRs Reviewed".to_owned(),
                    data.total_reviews,
                ),
                Stat::Issues => (icons::ISSUES, "Total Issues".to_owned(), data.total_issues),
                Stat::DiscussionsStarted => (
                    icons::DISCUSSIONS_STARTED,
                    "Total Discussions Started".to_owned(),
                    data.total_discussions_started,
                ),
                Stat::DiscussionsAnswered => (
                    icons::DISCUSSIONS_ANSWERED,
                    "Total Discussions Answered".to_owned(),
                    data.total_discussions_answered,
                ),
                Stat::Contribs => (
                    icons::CONTRIBS,
                    "Contributed to (last year)".to_owned(),
                    data.contributed_to,
                ),
            };
            Line {
                stat,
                icon,
                label,
                shown: count(value),
                spoken: value.to_string(),
                unit: None,
            }
        })
        .collect()
}

/// One line of the card: the icon, the label and the value.
fn text_node(line: &Line, index: usize, options: &StatsOptions) -> String {
    let weight = if options.text_bold {
        "bold"
    } else {
        "not_bold"
    };
    let label_offset = if options.show_icons { " x=\"25\"" } else { "" };
    let icon = if options.show_icons {
        format!(
            "<svg data-testid=\"icon\" class=\"icon\" viewBox=\"0 0 16 16\" version=\"1.1\" width=\"16\" height=\"16\">{}</svg>",
            line.icon
        )
    } else {
        String::new()
    };
    let value_x = if options.show_icons { 140.0 } else { 120.0 } + 79.01;
    let unit = line.unit.map(|unit| format!(" {unit}")).unwrap_or_default();
    format!(
        "<g class=\"stagger\" style=\"animation-delay: {}ms\" transform=\"translate(25, 0)\">{icon}<text class=\"stat {weight}\"{label_offset} y=\"12.5\">{}:</text><text class=\"stat {weight}\" x=\"{}\" y=\"12.5\" data-testid=\"{}\">{}{unit}</text></g>",
        (index + 3) * 150,
        esc(&line.label),
        num(value_x),
        line.stat.id(),
        esc(&line.shown),
    )
}

// ------------------------------------------------------------- rank circle

/// The circumference of the rank circle, radius 40.
const CIRCLE: f64 = std::f64::consts::PI * 80.0;

/// The `stroke-dashoffset` that shows `value` percent of the circle.
fn circle_offset(value: f64) -> f64 {
    (100.0 - value.clamp(0.0, 100.0)) / 100.0 * CIRCLE
}

fn rank_icon(options: &StatsOptions, data: &StatsData) -> String {
    match options.rank_icon {
        RankIcon::Github => icons::GITHUB_RANK.to_owned(),
        RankIcon::Percentile => format!(
            "<text x=\"-5\" y=\"-12\" alignment-baseline=\"central\" dominant-baseline=\"central\" text-anchor=\"middle\" data-testid=\"percentile-top-header\" class=\"rank-percentile-header\">Top</text><text x=\"-5\" y=\"12\" alignment-baseline=\"central\" dominant-baseline=\"central\" text-anchor=\"middle\" data-testid=\"percentile-rank-value\" class=\"rank-percentile-text\">{}%</text>",
            to_fixed(data.rank.percentile, 1)
        ),
        RankIcon::Default => format!(
            "<text x=\"-5\" y=\"3\" alignment-baseline=\"central\" dominant-baseline=\"central\" text-anchor=\"middle\" data-testid=\"level-rank-icon\">{}</text>",
            esc(data.rank.level)
        ),
    }
}

fn styles(colors: &Colors, options: &StatsOptions, progress: f64) -> String {
    format!(
        ".stat {{ font: 600 14px 'Segoe UI', Ubuntu, \"Helvetica Neue\", Sans-Serif; fill: {text}; }} @supports(-moz-appearance: auto) {{ .stat {{ font-size:12px; }} }} .stagger {{ opacity: 0; animation: fadeInAnimation 0.3s ease-in-out forwards; }} .rank-text {{ font: 800 24px 'Segoe UI', Ubuntu, Sans-Serif; fill: {text}; animation: scaleInAnimation 0.3s ease-in-out forwards; }} .rank-percentile-header {{ font-size: 14px; }} .rank-percentile-text {{ font-size: 16px; }} .not_bold {{ font-weight: 400 }} .bold {{ font-weight: 700 }} .icon {{ fill: {icon}; display: {display}; }} .rank-circle-rim {{ stroke: {ring}; fill: none; stroke-width: 6; opacity: 0.2; }} .rank-circle {{ stroke: {ring}; stroke-dasharray: 250; fill: none; stroke-width: 6; stroke-linecap: round; opacity: 0.8; transform-origin: -10px 8px; transform: rotate(-90deg); animation: rankAnimation 1s forwards ease-in-out; }} @keyframes rankAnimation {{ from {{ stroke-dashoffset: {from}; }} to {{ stroke-dashoffset: {to}; }} }}",
        text = colors.text,
        icon = colors.icon,
        ring = colors.ring,
        display = if options.show_icons { "block" } else { "none" },
        from = num(circle_offset(0.0)),
        to = num(circle_offset(progress)),
    )
}

// --------------------------------------------------------------------- card

/// The stats card of `data`, drawn as `options` ask. `card` decides whether
/// the card animates.
pub fn render_stats(
    data: &StatsData,
    card: CardOptions,
    options: &StatsOptions,
) -> Result<String, StatsError> {
    let colors = Colors::resolve(&options.theme, options);
    let lines = lines(data, options);
    if lines.is_empty() && options.hide_rank {
        return Err(StatsError::NothingToShow);
    }
    let has_lines = !lines.is_empty();
    let line_height = f64::from(options.line_height);

    // The card is as high as its lines, but at least as high as the rank
    // circle needs.
    let rank_height = if options.hide_rank {
        0.0
    } else if has_lines {
        150.0
    } else {
        180.0
    };
    let height = (45.0 + (lines.len() as f64 + 1.0) * line_height).max(rank_height);
    let card_height = if options.hide_title {
        height - 30.0
    } else {
        height
    };

    let name = data.name.trim();
    let apostrophe = if name.to_ascii_lowercase().ends_with('s') {
        ""
    } else {
        "s"
    };
    let default_title = if has_lines {
        format!("{name}'{apostrophe} GitHub Stats")
    } else {
        format!("{name}'{apostrophe} GitHub Rank")
    };
    let title = options.custom_title.clone().unwrap_or(default_title);

    // The smallest width: with the rank hidden 270 px plus the title and its
    // padding, with it 340 px plus the icon. The numbers come from the cards
    // on github-readme-stats.
    let icon_width = if options.show_icons && has_lines {
        17.0
    } else {
        0.0
    };
    let min_width = if options.hide_rank {
        (50.0 + measure_text(&title, 10.0) * 2.0).max(CARD_MIN_WIDTH)
    } else if has_lines {
        RANK_CARD_MIN_WIDTH
    } else {
        RANK_ONLY_CARD_MIN_WIDTH
    } + icon_width;
    let default_width = if options.hide_rank {
        CARD_DEFAULT_WIDTH
    } else if has_lines {
        RANK_CARD_DEFAULT_WIDTH
    } else {
        RANK_ONLY_CARD_DEFAULT_WIDTH
    } + icon_width;
    let width = options
        .requested_width()
        .map_or(default_width, f64::from)
        .max(min_width);

    // The rank circle keeps its right padding of 70 px on a wide card, and
    // grows its side paddings equally on a narrow one.
    let rank_x = if has_lines {
        let min_x = RANK_CARD_MIN_WIDTH + icon_width - 70.0;
        if width > RANK_CARD_DEFAULT_WIDTH {
            min_x + (RANK_CARD_DEFAULT_WIDTH - min_width) / 2.0 + width - RANK_CARD_DEFAULT_WIDTH
        } else {
            min_x + (width - min_width) / 2.0
        }
    } else {
        width / 2.0 + 20.0 - 10.0
    };
    let rank_circle = if options.hide_rank {
        String::new()
    } else {
        format!(
            "<g data-testid=\"rank-circle\" transform=\"translate({}, {})\"><circle class=\"rank-circle-rim\" cx=\"-10\" cy=\"8\" r=\"40\" /><circle class=\"rank-circle\" cx=\"-10\" cy=\"8\" r=\"40\" /><g class=\"rank-text\">{}</g></g>",
            num(rank_x),
            num(height / 2.0 - 50.0),
            rank_icon(options, data)
        )
    };

    let mut stats = String::new();
    for (index, line) in lines.iter().enumerate() {
        let _ = write!(
            stats,
            "<g transform=\"translate(0, {})\">{}</g>",
            num(index as f64 * line_height),
            text_node(line, index, options)
        );
    }

    let spoken = lines
        .iter()
        .map(|line| format!("{}: {}", line.label, line.spoken))
        .collect::<Vec<_>>()
        .join(", ");

    let animations = if card.animate {
        String::new()
    } else {
        "* { animation-duration: 0s !important; animation-delay: 0s !important; }".to_owned()
    };
    let progress = 100.0 - data.rank.percentile;
    let (w, h) = (num(width), num(card_height));
    let mut svg = String::new();
    let _ = write!(
        svg,
        "<svg width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-labelledby=\"titleId descId\">"
    );
    let _ = write!(svg, "<!-- repobeats stats theme: {} -->", options.theme.id);
    let _ = write!(
        svg,
        "<title id=\"titleId\">{}, Rank: {}</title><desc id=\"descId\">{}</desc>",
        esc(&title),
        esc(data.rank.level),
        esc(&spoken)
    );
    let _ = write!(
        svg,
        "<style>.header {{ font: 600 18px 'Segoe UI', Ubuntu, Sans-Serif; fill: {}; animation: fadeInAnimation 0.8s ease-in-out forwards; }} @supports(-moz-appearance: auto) {{ .header {{ font-size: 15.5px; }} }} {} @keyframes scaleInAnimation {{ from {{ transform: translate(-5px, 5px) scale(0); }} to {{ transform: translate(-5px, 5px) scale(1); }} }} @keyframes fadeInAnimation {{ from {{ opacity: 0; }} to {{ opacity: 1; }} }} @media (prefers-reduced-motion: reduce) {{ * {{ animation-duration: 0s !important; animation-delay: 0s !important; }} }} {animations}</style>",
        colors.title,
        styles(&colors, options, progress),
    );
    svg.push_str(&colors.gradient);
    let _ = write!(
        svg,
        "<rect data-testid=\"card-bg\" x=\"0.5\" y=\"0.5\" rx=\"{}\" height=\"99%\" stroke=\"{}\" width=\"{}\" fill=\"{}\" stroke-opacity=\"{}\"/>",
        num(options.border_radius),
        esc(&colors.border),
        num(width - 1.0),
        esc(&colors.background),
        u8::from(!options.hide_border),
    );
    if !options.hide_title {
        let _ = write!(
            svg,
            "<g data-testid=\"card-title\" transform=\"translate({}, {})\"><g transform=\"translate(0, 0)\"><text x=\"0\" y=\"0\" class=\"header\" data-testid=\"header\">{}</text></g></g>",
            num(PADDING_X),
            num(PADDING_Y),
            esc(&title)
        );
    }
    let _ = write!(
        svg,
        "<g data-testid=\"main-card-body\" transform=\"translate(0, {})\">{rank_circle}<svg x=\"0\" y=\"0\">{stats}</svg></g></svg>",
        num(if options.hide_title {
            PADDING_X
        } else {
            PADDING_Y + 20.0
        }),
    );
    Ok(svg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::stats::rank::Rank;

    fn data() -> StatsData {
        StatsData {
            login: "octocat".to_owned(),
            name: "The Octocat".to_owned(),
            total_stars: 1_250,
            total_commits: 120,
            total_prs: 40,
            total_prs_merged: 30,
            merged_prs_percentage: 75.0,
            total_reviews: 7,
            total_issues: 15,
            total_discussions_started: 2,
            total_discussions_answered: 4,
            contributed_to: 9,
            rank: Rank {
                level: "A+",
                percentile: 12.34,
            },
        }
    }

    fn card(query: &str) -> String {
        let options = StatsOptions::from_query(query).unwrap();
        render_stats(&data(), CardOptions::default(), &options).unwrap()
    }

    #[test]
    fn numbers_are_shortened_like_readme_stats() {
        assert_eq!(k_format(0, None), "0");
        assert_eq!(k_format(999, None), "999");
        assert_eq!(k_format(1_000, None), "1k");
        assert_eq!(k_format(1_250, None), "1.3k");
        assert_eq!(k_format(12_340, None), "12.3k");
        assert_eq!(k_format(5, Some(1)), "0.0k");
        assert_eq!(k_format(1_250, Some(2)), "1.25k");
        assert_eq!(k_format(1_250, Some(0)), "1k");
    }

    #[test]
    fn text_width_uses_the_glyph_table() {
        assert_eq!(measure_text("", 10.0), 0.0);
        let narrow = measure_text("iii", 10.0);
        let wide = measure_text("WWW", 10.0);
        assert!(wide > narrow * 2.0, "{wide} {narrow}");
        // A character beyond the table counts as an average one.
        assert!((measure_text("é\u{4e2d}", 10.0) - measure_text("é", 10.0) * 2.0).abs() < 1e-9);
    }

    #[test]
    fn the_default_card_lists_five_stats_and_the_rank() {
        let svg = card("");
        assert!(
            svg.starts_with("<svg width=\"450\" height=\"195\""),
            "{svg}"
        );
        assert!(svg.contains("The Octocat&#39;s GitHub Stats"));
        for label in [
            "Total Stars Earned:",
            "Total Commits (last year):",
            "Total PRs:",
            "Total Issues:",
            "Contributed to (last year):",
        ] {
            assert!(svg.contains(label), "{label}");
        }
        assert!(!svg.contains("Total PRs Reviewed"));
        assert!(svg.contains("data-testid=\"stars\"") && svg.contains(">1.3k<"));
        assert!(svg.contains("data-testid=\"level-rank-icon\">A+<"));
        assert!(svg.contains("theme: default"));
    }

    #[test]
    fn show_and_hide_pick_the_lines() {
        let svg = card("show=reviews,prs_merged,prs_merged_percentage&hide=issues,stars");
        assert!(svg.contains("Total PRs Reviewed") && svg.contains("Total PRs Merged"));
        assert!(svg.contains("Merged PRs Percentage:") && svg.contains(">75.00 %<"));
        assert!(!svg.contains("Total Issues") && !svg.contains("Total Stars"));
        // 5 lines: reviews, merged, percentage, commits, prs, contribs = 6
        assert!(svg.contains("height=\"220\""), "{svg}");
    }

    #[test]
    fn commits_label_follows_the_options() {
        assert!(card("commits_year=2024").contains("Total Commits (2024):"));
        let all = card("include_all_commits=true");
        assert!(all.contains("Total Commits:") && !all.contains("Total Commits ("));
    }

    #[test]
    fn long_numbers_and_precision() {
        assert!(card("number_format=long").contains(">1250<"));
        assert!(card("number_precision=2").contains(">1.25k<"));
    }

    #[test]
    fn icons_show_on_request_and_widen_the_card() {
        let plain = card("");
        let icons = card("show_icons=true");
        assert!(!plain.contains("data-testid=\"icon\""));
        assert!(icons.contains("data-testid=\"icon\""));
        assert!(icons.starts_with("<svg width=\"467\""), "{icons}");
        assert!(icons.contains("display: block"));
        assert!(plain.contains("display: none"));
    }

    #[test]
    fn the_rank_can_be_shown_three_ways() {
        assert!(card("rank_icon=percentile").contains(">12.3%<"));
        assert!(card("rank_icon=github").contains("data-testid=\"github-rank-icon\""));
        assert!(!card("hide_rank=true").contains("rank-circle\""));
        // without the rank, the card shrinks to the title: 50 px of padding
        // plus twice its width, and never under 287 px
        let width = (50.0 + measure_text("The Octocat's GitHub Stats", 10.0) * 2.0).max(287.0);
        assert!(width < 450.0);
        assert!(card("hide_rank=true").starts_with(&format!("<svg width=\"{}\"", num(width))));
        // a short custom title falls back to the minimum
        assert!(card("hide_rank=true&custom_title=Hi").starts_with("<svg width=\"287\""));
    }

    #[test]
    fn a_card_with_no_stats_is_the_rank_alone() {
        let svg = card("hide=stars,commits,prs,issues,contribs");
        assert!(svg.contains("The Octocat&#39;s GitHub Rank"), "{svg}");
        assert!(
            svg.starts_with("<svg width=\"290\" height=\"180\""),
            "{svg}"
        );
        assert!(!svg.contains("class=\"stagger\""));
    }

    #[test]
    fn nothing_to_show_is_an_error() {
        let options =
            StatsOptions::from_query("hide=stars,commits,prs,issues,contribs&hide_rank=true")
                .unwrap();
        assert_eq!(
            render_stats(&data(), CardOptions::default(), &options),
            Err(StatsError::NothingToShow)
        );
    }

    #[test]
    fn the_title_can_be_replaced_or_hidden() {
        let custom = card("custom_title=Hello%20%3Cworld%3E");
        assert!(custom.contains("Hello &lt;world&gt;") && !custom.contains("GitHub Stats</text>"));
        let hidden = card("hide_title=true");
        assert!(!hidden.contains("data-testid=\"header\""));
        assert!(hidden.contains("height=\"165\""), "{hidden}");
    }

    #[test]
    fn names_ending_in_s_take_no_extra_s() {
        let mut named = data();
        named.name = "Chris".to_owned();
        let options = StatsOptions::default();
        let svg = render_stats(&named, CardOptions::default(), &options).unwrap();
        assert!(svg.contains("Chris&#39; GitHub Stats"), "{svg}");
    }

    #[test]
    fn dynamic_text_is_escaped() {
        let mut named = data();
        named.name = "<script>&".to_owned();
        let svg = render_stats(&named, CardOptions::default(), &StatsOptions::default()).unwrap();
        assert!(!svg.contains("<script>"));
        assert!(svg.contains("&lt;script&gt;&amp;"));
    }

    #[test]
    fn colors_replace_the_theme() {
        let svg = card(
            "title_color=ff0000&text_color=00ff00&icon_color=0000ff&bg_color=111111&border_color=222222&ring_color=333333",
        );
        for color in [
            "#ff0000", "#00ff00", "#0000ff", "#111111", "#222222", "#333333",
        ] {
            assert!(svg.contains(color), "{color}");
        }
        // the ring follows the title when it is not set
        let follow = card("title_color=ff0000");
        assert!(follow.contains("stroke: #ff0000"));
    }

    #[test]
    fn gradients_and_borders() {
        let svg = card("theme=ambient-gradient");
        assert!(svg.contains("<linearGradient id=\"gradient\" gradientTransform=\"rotate(35)\""));
        assert!(svg.contains("fill=\"url(#gradient)\""));
        assert!(svg.contains("stroke-opacity=\"1\""));
        assert!(card("hide_border=true").contains("stroke-opacity=\"0\""));
    }

    #[test]
    fn animation_can_be_turned_off() {
        let options = StatsOptions::default();
        let off = CardOptions {
            animate: false,
            ..CardOptions::default()
        };
        let svg = render_stats(&data(), off, &options).unwrap();
        assert!(
            svg.contains(
                "* { animation-duration: 0s !important; animation-delay: 0s !important; }"
            )
        );
        assert!(!card("").contains(
            "animation-duration: 0s !important; animation-delay: 0s !important; }</style>"
        ));
    }

    #[test]
    fn the_ring_ends_at_the_percentile() {
        // percentile 12.34 fills 87.66 percent of the circle: the offset is 12.34 percent of it
        let svg = card("");
        let expected = num(circle_offset(100.0 - 12.34));
        assert!(
            svg.contains(&format!("to {{ stroke-dashoffset: {expected}; }}")),
            "{expected}"
        );
        assert!(svg.contains(&format!("from {{ stroke-dashoffset: {}; }}", num(CIRCLE))));
    }

    #[test]
    fn every_theme_draws_a_card() {
        use crate::card::stats::theme::STATS_THEMES;
        for theme in STATS_THEMES {
            let svg = card(&format!("theme={}", theme.id));
            assert!(svg.starts_with("<svg"), "{}", theme.id);
            assert!(svg.contains(&format!("theme: {}", theme.id)));
        }
    }
}
