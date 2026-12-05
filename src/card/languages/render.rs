//! The languages card.
//!
//! Its look, sizes and layouts follow the top-languages card of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (MIT): a flat card, 300 pixels wide by default, with the title at the top
//! left and one of five layouts under it. The card draws itself from its own
//! theme (`LanguageTheme`) and does not use the palette of the other cards.
//!
//! All dynamic text goes through `esc`.

use std::f64::consts::PI;
use std::fmt::Write as _;

use crate::{
    card::{CardOptions, ColorScheme, LanguageLayout, LanguagesOptions, Rgb, StatsFormat},
    domain::RepositoryName,
};

const PADDING: f64 = 25.0;
const DEFAULT_LANG_COLOR: &str = "#858585";
const COMPACT_BASE_HEIGHT: f64 = 90.0;

/// Who a languages card is about.
#[derive(Clone, Copy, Debug)]
pub enum LanguagesSubject<'a> {
    /// The languages of one repository.
    Repository(&'a RepositoryName),
    /// The languages across the repositories a user owns.
    User { login: &'a str, repositories: usize },
}

impl<'a> From<&'a RepositoryName> for LanguagesSubject<'a> {
    fn from(repository: &'a RepositoryName) -> Self {
        Self::Repository(repository)
    }
}

impl LanguagesSubject<'_> {
    /// What a screen reader is told the card shows.
    fn description(&self) -> String {
        match self {
            Self::Repository(repository) => format!("Languages used in {repository}"),
            Self::User {
                login,
                repositories,
            } => {
                let noun = if *repositories == 1 {
                    "repository"
                } else {
                    "repositories"
                };
                format!("Languages used by {login} across {repositories} {noun}")
            }
        }
    }
}

/// The colors a card is drawn with, as CSS text.
struct Colors {
    title: String,
    text: String,
    background: String,
    /// The `<defs>` of a gradient background, empty otherwise.
    defs: String,
    border: String,
}

fn hex(color: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", color.0, color.1, color.2)
}

impl Colors {
    /// The theme, or the `colors` list when one is given, then the colors set
    /// one by one (`title_color`, ...).
    fn resolve(options: &CardOptions, card: &LanguagesOptions) -> Self {
        let mut colors = match &options.colors {
            Some(scheme) => Self::from_scheme(scheme),
            None => Self {
                title: card.theme.title.to_owned(),
                text: card.theme.text.to_owned(),
                background: card.theme.background.to_owned(),
                defs: String::new(),
                border: card.theme.border.to_owned(),
            },
        };
        let set = &card.colors;
        if let Some(color) = set.title {
            colors.title = hex(color);
        }
        if let Some(color) = set.text {
            colors.text = hex(color);
        }
        if let Some(fill) = set.background {
            let (paint, defs) = fill.paint("gradient");
            colors.background = paint;
            colors.defs = defs;
        }
        if let Some(color) = set.border {
            colors.border = hex(color);
        }
        colors
    }

    fn from_scheme(scheme: &ColorScheme) -> Self {
        Self {
            title: hex(scheme.primary),
            text: hex(scheme.text),
            background: scheme
                .background
                .map_or_else(|| "transparent".to_owned(), hex),
            defs: String::new(),
            border: scheme.text.rgba(0.25),
        }
    }
}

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

// -------------------------------------------------------------- measuring

/// Width of `text` in pixels at `font_size`, from the character widths of a
/// proportional sans font. It sizes the gap between the two columns of the
/// compact layout.
fn measure_text(text: &str, font_size: f64) -> f64 {
    #[rustfmt::skip]
    const WIDTHS: &[f64] = &[
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.2796875, 0.2765625,
        0.3546875, 0.5546875, 0.5546875, 0.8890625, 0.665625, 0.190625,
        0.3328125, 0.3328125, 0.3890625, 0.5828125, 0.2765625, 0.3328125,
        0.2765625, 0.3015625, 0.5546875, 0.5546875, 0.5546875, 0.5546875,
        0.5546875, 0.5546875, 0.5546875, 0.5546875, 0.5546875, 0.5546875,
        0.2765625, 0.2765625, 0.584375, 0.5828125, 0.584375, 0.5546875,
        1.0140625, 0.665625, 0.665625, 0.721875, 0.721875, 0.665625,
        0.609375, 0.7765625, 0.721875, 0.2765625, 0.5, 0.665625,
        0.5546875, 0.8328125, 0.721875, 0.7765625, 0.665625, 0.7765625,
        0.721875, 0.665625, 0.609375, 0.721875, 0.665625, 0.94375,
        0.665625, 0.665625, 0.609375, 0.2765625, 0.3546875, 0.2765625,
        0.4765625, 0.5546875, 0.3328125, 0.5546875, 0.5546875, 0.5,
        0.5546875, 0.5546875, 0.2765625, 0.5546875, 0.5546875, 0.221875,
        0.240625, 0.5, 0.221875, 0.8328125, 0.5546875, 0.5546875,
        0.5546875, 0.5546875, 0.3328125, 0.5, 0.2765625, 0.5546875,
        0.5, 0.721875, 0.5, 0.5, 0.5, 0.3546875, 0.259375, 0.353125, 0.5890625,
    ];
    const AVERAGE: f64 = 0.527_927_631_578_947_1;
    text.chars()
        .map(|c| WIDTHS.get(c as usize).copied().unwrap_or(AVERAGE))
        .sum::<f64>()
        * font_size
}

// ------------------------------------------------------------------ colors

fn language_color(name: &str) -> &'static str {
    match name {
        "Rust" => "#dea584",
        "Python" => "#3572A5",
        "JavaScript" => "#f1e05a",
        "TypeScript" => "#3178c6",
        "Go" => "#00ADD8",
        "Java" => "#b07219",
        "Kotlin" => "#A97BFF",
        "Swift" => "#F05138",
        "C" => "#555555",
        "C++" => "#f34b7d",
        "C#" => "#178600",
        "Ruby" => "#701516",
        "PHP" => "#4F5D95",
        "HTML" => "#e34c26",
        "CSS" => "#563d7c",
        "SCSS" => "#c6538c",
        "Shell" => "#89e051",
        "Dockerfile" => "#384d54",
        "Makefile" => "#427819",
        "Dart" => "#00B4AB",
        "Vue" => "#41b883",
        "Svelte" => "#ff3e00",
        "Lua" => "#000080",
        "Scala" => "#c22d40",
        "Elixir" => "#6e4a7e",
        "Haskell" => "#5e5086",
        "Jupyter Notebook" => "#DA5B0B",
        "Nix" => "#7e7eff",
        "HCL" => "#844FBA",
        "PLpgSQL" | "SQL" => "#e38c00",
        "Protocol Buffer" => "#4a90e2",
        "Other" => "#8b949e",
        other => {
            const FALLBACK: [&str; 8] = [
                "#e57373", "#64b5f6", "#81c784", "#ffb74d", "#ba68c8", "#4db6ac", "#f06292",
                "#a1887f",
            ];
            FALLBACK[other.bytes().map(usize::from).sum::<usize>() % FALLBACK.len()]
        }
    }
}

// ----------------------------------------------------------------- layout

struct Lang<'a> {
    name: &'a str,
    size: u64,
    color: &'static str,
}

/// The text next to a language: its share of the shown languages, or its size.
fn display_value(lang: &Lang<'_>, total: u64, format: StatsFormat) -> String {
    match format {
        StatsFormat::Percentages => format!("{:.2}%", share(lang.size, total)),
        StatsFormat::Bytes => format_bytes(lang.size),
    }
}

fn share(size: u64, total: u64) -> f64 {
    size as f64 * 100.0 / total as f64
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KB", "MB", "GB", "TB", "PB", "EB"];
    if bytes == 0 {
        return "0 B".to_owned();
    }
    let index = ((bytes as f64).ln() / 1024f64.ln()).floor() as usize;
    let index = index.min(UNITS.len() - 1);
    format!(
        "{:.1} {}",
        bytes as f64 / 1024f64.powi(index as i32),
        UNITS[index]
    )
}

/// Staggered fade-in, as the items of the card appear one after another.
fn stagger(delay: usize) -> String {
    format!("class=\"stagger\" style=\"animation-delay: {delay}ms\"")
}

/// `items` one under the other, `gap` pixels apart.
fn column(items: Vec<String>, gap: f64) -> String {
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            format!(
                "<g transform=\"translate(0, {})\">{item}</g>",
                num(index as f64 * gap)
            )
        })
        .collect()
}

/// A colored dot and the language's name, with its value unless hidden.
fn compact_item(
    lang: &Lang<'_>,
    total: u64,
    show_value: bool,
    format: StatsFormat,
    index: usize,
) -> String {
    let value = if show_value {
        format!(" {}", display_value(lang, total, format))
    } else {
        String::new()
    };
    format!(
        "<g {}><circle cx=\"5\" cy=\"6\" r=\"5\" fill=\"{}\" /><text data-testid=\"lang-name\" x=\"15\" y=\"10\" class=\"lang-name\">{}{}</text></g>",
        stagger((index + 3) * 150),
        lang.color,
        esc(lang.name),
        esc(&value),
    )
}

/// The languages in two columns: the first holds half of them, rounded up.
fn two_columns(langs: &[Lang<'_>], total: u64, show_value: bool, format: StatsFormat) -> String {
    let split = langs.len().div_ceil(2);
    let columns = [&langs[..split], &langs[split..]];
    let longest = langs.iter().max_by_key(|lang| lang.name.chars().count());
    let widest = longest.map_or(0.0, |lang| {
        measure_text(
            &format!("{} {:.2}%", lang.name, share(lang.size, total)),
            11.0,
        )
    });
    let gap = (20.0 + widest).max(150.0);
    let mut out = String::new();
    for (index, items) in columns.iter().enumerate() {
        let nodes = items
            .iter()
            .enumerate()
            .map(|(item, lang)| compact_item(lang, total, show_value, format, item))
            .collect();
        let _ = write!(
            out,
            "<g transform=\"translate({}, 0)\">{}</g>",
            num(index as f64 * gap),
            column(nodes, 25.0)
        );
    }
    out
}

/// One row per language: the name, a bar and the value.
fn normal_layout(langs: &[Lang<'_>], width: f64, total: u64, format: StatsFormat) -> String {
    let progress_width = width - 95.0;
    let items = langs
        .iter()
        .enumerate()
        .map(|(index, lang)| {
            let delay = (index + 3) * 150;
            let percent = share(lang.size, total).clamp(2.0, 100.0);
            format!(
                "<g {}><text data-testid=\"lang-name\" x=\"2\" y=\"15\" class=\"lang-name\">{}</text>\
                 <text x=\"{}\" y=\"34\" class=\"lang-name\">{}</text>\
                 <svg width=\"{}\" x=\"0\" y=\"25\"><rect rx=\"5\" ry=\"5\" x=\"0\" y=\"0\" width=\"{}\" height=\"8\" fill=\"#ddd\"></rect>\
                 <svg data-testid=\"lang-progress\" width=\"{}%\"><rect height=\"8\" fill=\"{}\" rx=\"5\" ry=\"5\" x=\"0\" y=\"0\" class=\"lang-progress\" style=\"animation-delay: {}ms;\" /></svg></svg></g>",
                stagger(delay),
                esc(lang.name),
                num(width - 85.0),
                esc(&display_value(lang, total, format)),
                num(progress_width),
                num(progress_width),
                num(percent),
                lang.color,
                delay + 300,
            )
        })
        .collect();
    column(items, 40.0)
}

/// A stacked bar and the languages in two columns under it.
fn compact_layout(
    langs: &[Lang<'_>],
    width: f64,
    total: u64,
    hide_progress: bool,
    format: StatsFormat,
) -> String {
    let bar_width = width - 50.0;
    let mut bar = String::new();
    if !hide_progress {
        let mut offset = 0.0;
        for lang in langs {
            let part = (share(lang.size, total) / 100.0 * bar_width * 100.0).round() / 100.0;
            // A thin share still shows as a sliver, as under the next one.
            let drawn = if part < 10.0 { part + 10.0 } else { part };
            let _ = write!(
                bar,
                "<rect mask=\"url(#rect-mask)\" data-testid=\"lang-progress\" x=\"{}\" y=\"0\" width=\"{}\" height=\"8\" fill=\"{}\" />",
                num(offset),
                num(drawn),
                lang.color
            );
            offset += part;
        }
        bar = format!(
            "<mask id=\"rect-mask\"><rect x=\"0\" y=\"0\" width=\"{}\" height=\"8\" fill=\"white\" rx=\"5\"/></mask><g {}>{bar}</g>",
            num(bar_width),
            stagger(450)
        );
    }
    format!(
        "{bar}<g transform=\"translate(0, {})\">{}</g>",
        if hide_progress { 0 } else { 25 },
        two_columns(langs, total, !hide_progress, format)
    )
}

fn polar(center_x: f64, center_y: f64, radius: f64, degrees: f64) -> (f64, f64) {
    let radians = degrees * PI / 180.0;
    (
        center_x + radius * radians.cos(),
        center_y + radius * radians.sin(),
    )
}

/// A ring chart on the right and the languages on the left.
fn donut_layout(langs: &[Lang<'_>], width: f64, total: u64, format: StatsFormat) -> String {
    let center = width / 3.0;
    let radius = center - 60.0;
    let stroke_width = 12.0;
    let legend: Vec<String> = langs
        .iter()
        .enumerate()
        .map(|(index, lang)| compact_item(lang, total, true, format, index))
        .collect();
    let rings = if langs.len() == 1 {
        format!(
            "<circle cx=\"{c}\" cy=\"{c}\" r=\"{r}\" stroke=\"{}\" fill=\"none\" stroke-width=\"{stroke_width}\" data-testid=\"lang-donut\" size=\"100\"/>",
            langs[0].color,
            c = num(center),
            r = num(radius),
        )
    } else {
        // Shares rounded to 2 decimals, then scaled to fill the ring.
        let shares: Vec<f64> = langs
            .iter()
            .map(|lang| (share(lang.size, total) * 100.0).round() / 100.0)
            .collect();
        let sum: f64 = shares.iter().sum();
        let mut start = 0.0;
        let mut out = String::new();
        for (index, (lang, part)) in langs.iter().zip(&shares).enumerate() {
            let percent = ((part / sum) * 100.0 * 100.0).round() / 100.0;
            let end = 3.6 * percent + start;
            // Turned a quarter so the ring starts at the top.
            let (x1, y1) = polar(center, center, radius, end - 90.0);
            let (x2, y2) = polar(center, center, radius, start - 90.0);
            let large = if end - start <= 180.0 { 0 } else { 1 };
            let _ = write!(
                out,
                "<g {}><path data-testid=\"lang-donut\" size=\"{}\" d=\"M {} {} A {r} {r} 0 {large} 0 {} {}\" stroke=\"{}\" fill=\"none\" stroke-width=\"{stroke_width}\"></path></g>",
                stagger((index + 3) * 100 + 300),
                num(percent),
                num(x1),
                num(y1),
                num(x2),
                num(y2),
                lang.color,
                r = num(radius),
            );
            start = end;
        }
        out
    };
    let shift = -45.0 + (langs.len().saturating_sub(5)) as f64 * 16.0;
    format!(
        "<g transform=\"translate(0, 0)\"><g transform=\"translate(0, 0)\">{}</g>\
         <g transform=\"translate(125, {})\"><svg width=\"{}\" height=\"{}\">{rings}</svg></g></g>",
        column(legend, 32.0),
        num(shift),
        num(width),
        num(width),
    )
}

/// The ring or pie on top and the languages in two columns under it.
fn round_layout(
    langs: &[Lang<'_>],
    width: f64,
    total: u64,
    format: StatsFormat,
    pie: bool,
) -> String {
    let center_x = width / 2.0;
    let center_y = 100.0;
    let mut parts = String::new();
    let mut start = 0.0;
    for (index, lang) in langs.iter().enumerate() {
        let part = lang.size as f64 / total as f64;
        let delay = (index + 1) * 100;
        let percent = part * 100.0;
        if pie {
            if langs.len() == 1 {
                let _ = write!(
                    parts,
                    "<circle cx=\"{}\" cy=\"{center_y}\" r=\"90\" stroke=\"none\" fill=\"{}\" data-testid=\"lang-pie\" size=\"100\" />",
                    num(center_x),
                    lang.color
                );
                break;
            }
            let end = start + part * 360.0;
            // Starts at the top and goes clockwise.
            let (x1, y1) = polar(center_x, center_y, 90.0, start - 90.0);
            let (x2, y2) = polar(center_x, center_y, 90.0, end - 90.0);
            let large = if end - start > 180.0 { 1 } else { 0 };
            let _ = write!(
                parts,
                "<g {}><path data-testid=\"lang-pie\" size=\"{}\" d=\"M {} {center_y} L {} {} A 90 90 0 {large} 1 {} {} Z\" fill=\"{}\" /></g>",
                stagger(delay),
                num(percent),
                num(center_x),
                num(x1),
                num(y1),
                num(x2),
                num(y2),
                lang.color
            );
            start = end;
        } else {
            let radius = 80.0;
            let circumference = 2.0 * PI * radius;
            let length = circumference * part;
            let _ = write!(
                parts,
                "<g {}><circle cx=\"{}\" cy=\"{center_y}\" r=\"{radius}\" fill=\"transparent\" stroke=\"{}\" stroke-width=\"25\" stroke-dasharray=\"{} {}\" stroke-dashoffset=\"{}\" transform=\"rotate(-90 {} {center_y})\" size=\"{}\" data-testid=\"lang-donut\" /></g>",
                stagger(delay),
                num(center_x),
                lang.color,
                num(length),
                num(circumference - length),
                num(-start),
                num(center_x),
                num(percent),
            );
            start += length;
        }
    }
    let kind = if pie { "pie" } else { "donut" };
    format!(
        "<svg data-testid=\"lang-items\"><g transform=\"translate(0, 0)\"><svg data-testid=\"{kind}\">{parts}</svg></g>\
         <g transform=\"translate({PADDING}, 220)\"><svg data-testid=\"lang-names\">{}</svg></g></svg>",
        two_columns(langs, total, true, format)
    )
}

// ------------------------------------------------------------------- card

const STYLE: &str = "\
.header { font: 600 18px 'Segoe UI', Ubuntu, Sans-Serif; fill: {TITLE}; animation: fadeInAnimation 0.8s ease-in-out forwards; }\
@supports(-moz-appearance: auto) { .header { font-size: 15.5px; } }\
.stat { font: 600 14px 'Segoe UI', Ubuntu, \"Helvetica Neue\", Sans-Serif; fill: {TEXT}; }\
.bold { font-weight: 700; }\
.lang-name { font: 400 11px \"Segoe UI\", Ubuntu, Sans-Serif; fill: {TEXT}; }\
.stagger { opacity: 0; animation: fadeInAnimation 0.3s ease-in-out forwards; }\
.lang-progress { animation: growWidthAnimation 0.6s ease-in-out forwards; }\
@keyframes growWidthAnimation { from { width: 0; } to { width: 100%; } }\
@keyframes fadeInAnimation { from { opacity: 0; } to { opacity: 1; } }";

/// Language breakdown of a repository or of a whole profile, as the
/// top-languages card of github-readme-stats draws it. Shows the largest
/// languages (`langs_count`) and works out their shares among the languages
/// shown. Languages named in `hide` are left out first.
pub fn render_languages<'a>(
    subject: impl Into<LanguagesSubject<'a>>,
    languages: &[(String, u64)],
    options: CardOptions,
    card: &LanguagesOptions,
) -> String {
    let subject = subject.into();
    let colors = Colors::resolve(&options, card);
    let langs: Vec<Lang<'_>> = languages
        .iter()
        .filter(|(name, bytes)| *bytes > 0 && !card.hides(name))
        .take(card.shown())
        .map(|(name, size)| Lang {
            name,
            size: *size,
            color: match language_color(name) {
                "" => DEFAULT_LANG_COLOR,
                color => color,
            },
        })
        .collect();
    let total: u64 = langs.iter().map(|lang| lang.size).sum();
    let mut width = f64::from(card.width);
    let layout = if card.hide_progress {
        LanguageLayout::Bar
    } else {
        card.layout
    };
    let round = matches!(layout, LanguageLayout::Pie | LanguageLayout::DonutVertical);
    let count = langs.len() as f64;

    let (height, body) = if langs.is_empty() {
        let x = if round { PADDING } else { 0.0 };
        (
            COMPACT_BASE_HEIGHT,
            format!(
                "<text x=\"{x}\" y=\"11\" class=\"stat bold\" fill=\"{}\">No languages data.</text>",
                esc(&colors.text)
            ),
        )
    } else {
        match layout {
            LanguageLayout::Pie => (
                300.0 + (count / 2.0).round() * 25.0,
                round_layout(&langs, width, total, card.stats_format, true),
            ),
            LanguageLayout::DonutVertical => (
                300.0 + (count / 2.0).round() * 25.0,
                round_layout(&langs, width, total, card.stats_format, false),
            ),
            LanguageLayout::Bar => (
                COMPACT_BASE_HEIGHT
                    + (count / 2.0).round() * 25.0
                    + if card.hide_progress { -25.0 } else { 0.0 },
                compact_layout(&langs, width, total, card.hide_progress, card.stats_format),
            ),
            LanguageLayout::Donut => {
                width += 50.0;
                (
                    215.0 + (count - 5.0).max(0.0) * 32.0,
                    donut_layout(&langs, width, total, card.stats_format),
                )
            }
            LanguageLayout::List => (
                45.0 + (count + 1.0) * 40.0,
                normal_layout(&langs, width, total, card.stats_format),
            ),
        }
    };
    let height = if card.hide_title {
        height - 30.0
    } else {
        height
    };

    let title = card.title.as_deref().unwrap_or("Most Used Languages");
    let description = subject.description();
    let body_top = if card.hide_title { PADDING } else { 55.0 };
    let wrapped = if round && !langs.is_empty() {
        body
    } else {
        format!("<svg data-testid=\"lang-items\" x=\"{PADDING}\">{body}</svg>")
    };
    let mut svg = String::new();
    let _ = write!(
        svg,
        "<svg width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-labelledby=\"titleId descId\">",
        w = num(width),
        h = num(height),
    );
    let comment = match &options.colors {
        Some(scheme) => scheme.describe(),
        None => format!("repobeats languages theme: {}", card.theme.id),
    };
    let _ = write!(svg, "<!-- {} -->", comment.replace("--", "- -"));
    let _ = write!(
        svg,
        "<title id=\"titleId\">{}</title><desc id=\"descId\">{}</desc>",
        esc(title),
        esc(&description)
    );
    let reduced = "@media (prefers-reduced-motion: reduce) { * { animation-duration: 0s !important; animation-delay: 0s !important; } }";
    let still = if options.animate {
        ""
    } else {
        "* { animation-duration: 0s !important; animation-delay: 0s !important; }"
    };
    let style = STYLE
        .replace("{TITLE}", &colors.title)
        .replace("{TEXT}", &colors.text);
    let _ = write!(svg, "<style>{style}{reduced}{still}</style>");
    svg.push_str(&colors.defs);
    let _ = write!(
        svg,
        "<rect data-testid=\"card-bg\" x=\"0.5\" y=\"0.5\" rx=\"{}\" height=\"{}\" stroke=\"{}\" width=\"{}\" fill=\"{}\" stroke-opacity=\"{}\"/>",
        num(card.border_radius),
        num(height - 1.0),
        esc(&colors.border),
        num(width - 1.0),
        esc(&colors.background),
        if card.hide_border { 0 } else { 1 },
    );
    if !card.hide_title {
        let _ = write!(
            svg,
            "<g data-testid=\"card-title\" transform=\"translate({PADDING}, 35)\"><text x=\"0\" y=\"0\" class=\"header\" data-testid=\"header\">{}</text></g>",
            esc(title)
        );
    }
    let _ = write!(
        svg,
        "<g data-testid=\"main-card-body\" transform=\"translate(0, {body_top})\">{wrapped}</g></svg>"
    );
    svg
}
