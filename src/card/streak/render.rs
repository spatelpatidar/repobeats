//! The streak card: total contributions, current streak and longest streak.
//!
//! The layout, sizes, fire icon and animation timings follow the card of
//! [github-readme-streak-stats](https://github.com/DenverCoder1/github-readme-streak-stats)
//! (MIT). The card draws itself from its own theme ([`super::StreakTheme`]).
//!
//! All dynamic text goes through `esc`.

use std::fmt::Write as _;

use chrono::{Datelike, NaiveDate};

use super::{
    options::StreakOptions,
    stats::{Streak, StreakMode, StreakStats},
    theme::StreakTheme,
};
use crate::card::CardOptions;

const FONT: &str = "\"Segoe UI\", Ubuntu, sans-serif";

/// The path of the flame above the current streak, centered on x = 0.
const FIRE: &str = "M 1.5 0.67 C 1.5 0.67 2.24 3.32 2.24 5.47 C 2.24 7.53 0.89 9.2 -1.17 9.2 C -3.23 9.2 -4.79 7.53 -4.79 5.47 L -4.76 5.11 C -6.78 7.51 -8 10.62 -8 13.99 C -8 18.41 -4.42 22 0 22 C 4.42 22 8 18.41 8 13.99 C 8 8.6 5.41 3.79 1.5 0.67 Z M -0.29 19 C -2.07 19 -3.51 17.6 -3.51 15.86 C -3.51 14.24 -2.46 13.1 -0.7 12.74 C 1.07 12.38 2.9 11.53 3.92 10.16 C 4.31 11.45 4.51 12.81 4.51 14.2 C 4.51 16.85 2.36 19 -0.29 19 Z";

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

// ---------------------------------------------------------------- numbers

/// `1234567` as `1,234,567`.
fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// `1,234` or, with `short`, `1.2K`, `3.4M`, ... rounded to one decimal.
fn format_number(value: u64, short: bool) -> String {
    if !short || value < 1_000 {
        return grouped(value);
    }
    const UNITS: [&str; 5] = ["", "K", "M", "B", "T"];
    let mut scaled = value as f64;
    let mut unit = 0;
    while scaled >= 1_000.0 && unit < UNITS.len() - 1 {
        scaled /= 1_000.0;
        unit += 1;
    }
    let rounded = (scaled * 10.0).round() / 10.0;
    let text = format!("{rounded:.1}");
    format!(
        "{}{}",
        text.trim_end_matches('0').trim_end_matches('.'),
        UNITS[unit]
    )
}

// ------------------------------------------------------------------ dates

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// Formats `date` with a PHP style format string: `d D j l N S w z F m M n t L
/// Y y`, with `\x` for a literal letter. Other characters stay as they are.
fn php_date(date: NaiveDate, format: &str) -> String {
    let mut out = String::new();
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            'd' => out.push_str(&format!("{:02}", date.day())),
            'D' => out.push_str(&DAYS[date.weekday().num_days_from_sunday() as usize][..3]),
            'j' => out.push_str(&date.day().to_string()),
            'l' => out.push_str(DAYS[date.weekday().num_days_from_sunday() as usize]),
            'N' => out.push_str(&date.weekday().number_from_monday().to_string()),
            'w' => out.push_str(&date.weekday().num_days_from_sunday().to_string()),
            'z' => out.push_str(&date.ordinal0().to_string()),
            'S' => out.push_str(match (date.day(), date.day() % 10) {
                (11..=13, _) => "th",
                (_, 1) => "st",
                (_, 2) => "nd",
                (_, 3) => "rd",
                _ => "th",
            }),
            'F' => out.push_str(MONTHS[date.month0() as usize]),
            'm' => out.push_str(&format!("{:02}", date.month())),
            'M' => out.push_str(&MONTHS[date.month0() as usize][..3]),
            'n' => out.push_str(&date.month().to_string()),
            'Y' => out.push_str(&date.year().to_string()),
            'y' => out.push_str(&format!("{:02}", date.year().rem_euclid(100))),
            other => out.push(other),
        }
    }
    out
}

/// A date as shown on the card. Dates in the year of `today` leave the year
/// out. With a custom `format`, the text in `[...]` is dropped for those dates
/// and kept (without the brackets) for the others.
fn format_date(date: NaiveDate, format: Option<&str>, today: NaiveDate) -> String {
    let this_year = date.year() == today.year();
    match format {
        Some(format) if this_year => {
            let mut kept = String::new();
            let mut depth = 0;
            for c in format.chars() {
                match c {
                    '[' => depth += 1,
                    ']' if depth > 0 => depth -= 1,
                    c if depth == 0 => kept.push(c),
                    _ => {}
                }
            }
            php_date(date, &kept)
        }
        Some(format) => php_date(date, &format.replace(['[', ']'], "")),
        None if this_year => php_date(date, "M j"),
        None => php_date(date, "M j, Y"),
    }
}

/// `Mar 1 - Mar 5`, or just `Mar 1` when the streak is a single day.
fn range(streak: &Streak, format: Option<&str>, today: NaiveDate) -> String {
    let start = format_date(streak.start, format, today);
    let end = format_date(streak.end, format, today);
    if start == end {
        start
    } else {
        format!("{start} - {end}")
    }
}

// ------------------------------------------------------------------- text

/// Breaks `text` at spaces so no line is longer than `width` characters. A
/// word longer than `width` stays whole on its own line.
fn word_wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if line.is_empty() {
            line = word.to_owned();
        } else if line.chars().count() + 1 + word.chars().count() <= width {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Escaped text for a `<text>`. When it is longer than `max_chars` it is split
/// in two lines (at ` - ` if there is one, else at a space), each its own
/// `<tspan>`; `first_dy` moves the first line up.
fn split_lines(text: &str, max_chars: usize, first_dy: i32) -> String {
    let lines: Vec<String> = if max_chars > 0 && text.chars().count() > max_chars {
        if text.contains(" - ") {
            text.splitn(2, " - ")
                .enumerate()
                .map(|(index, part)| {
                    if index == 0 {
                        part.to_owned()
                    } else {
                        format!("- {part}")
                    }
                })
                .collect()
        } else {
            word_wrap(text, max_chars)
        }
    } else {
        vec![text.to_owned()]
    };
    match lines.as_slice() {
        [only] => esc(only),
        [first, rest @ ..] => format!(
            "<tspan x='0' dy='{first_dy}'>{}</tspan><tspan x='0' dy='16'>{}</tspan>",
            esc(first),
            esc(&rest.join(" "))
        ),
        [] => String::new(),
    }
}

// ----------------------------------------------------------------- colors

/// The colors a card is drawn with, as CSS text. `background` is `url(#gradient)`
/// when the theme or the query asks for a gradient.
struct Colors {
    background: String,
    gradient: String,
    border: String,
    stroke: String,
    ring: String,
    fire: String,
    curr_streak_num: String,
    side_nums: String,
    curr_streak_label: String,
    side_labels: String,
    dates: String,
    exclude_days_label: String,
}

impl Colors {
    fn resolve(theme: &StreakTheme, options: &StreakOptions) -> Self {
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
                "<linearGradient id='gradient' gradientTransform='rotate({})' gradientUnits='userSpaceOnUse'>",
                esc(&angle)
            );
            for (index, stop) in stops.iter().enumerate() {
                let offset = index as f64 * 100.0 / (stops.len().saturating_sub(1).max(1)) as f64;
                let _ = write!(
                    markup,
                    "<stop offset='{}%' stop-color='#{}' />",
                    num(offset),
                    esc(stop)
                );
            }
            markup.push_str("</linearGradient>");
            ("url(#gradient)".to_owned(), markup)
        } else {
            (background, String::new())
        };
        let border = if options.hide_border {
            "transparent".to_owned()
        } else {
            pick(&set.border, theme.border)
        };
        Self {
            background,
            gradient,
            border,
            stroke: pick(&set.stroke, theme.stroke),
            ring: pick(&set.ring, theme.ring),
            fire: pick(&set.fire, theme.fire),
            curr_streak_num: pick(&set.curr_streak_num, theme.curr_streak_num),
            side_nums: pick(&set.side_nums, theme.side_nums),
            curr_streak_label: pick(&set.curr_streak_label, theme.curr_streak_label),
            side_labels: pick(&set.side_labels, theme.side_labels),
            dates: pick(&set.dates, theme.dates),
            exclude_days_label: pick(&set.exclude_days_label, theme.exclude_days_label),
        }
    }
}

// ------------------------------------------------------------------- card

/// One line of text of a column: `translate(x, y)` then a `<text>` at `text_y`.
#[allow(clippy::too_many_arguments)]
fn column_text(
    x: f64,
    y: f64,
    text_y: u32,
    fill: &str,
    weight: u32,
    size: u32,
    animation: &str,
    content: &str,
    comment: &str,
) -> String {
    format!(
        "<!-- {comment} --><g transform='translate({}, {})'><text x='0' y='{text_y}' stroke-width='0' text-anchor='middle' fill='{}' stroke='none' font-family='{}' font-weight='{weight}' font-size='{size}px' font-style='normal'{animation}>{content}</text></g>",
        num(x),
        num(y),
        esc(fill),
        esc(FONT),
    )
}

/// The streak card of `login` drawn from `stats`. `today` decides which dates
/// show a year.
pub fn render_streak(
    login: &str,
    stats: &StreakStats,
    today: NaiveDate,
    card: CardOptions,
    options: &StreakOptions,
) -> String {
    let colors = Colors::resolve(&options.theme, options);
    let columns = options.columns();
    let width = f64::from(options.card_width());
    let height = f64::from(options.card_height());
    let column_width = if columns > 0 {
        width / f64::from(columns)
    } else {
        0.0
    };
    let height_offset = (height - 195.0) / 2.0;
    let format = options.date_format.as_deref();

    // Fade in one after the other, unless animation is off.
    let fade = |delay: &str| {
        if card.animate {
            format!(" style='opacity: 0; animation: fadein 0.5s linear forwards {delay}s'")
        } else {
            String::new()
        }
    };

    // x of the middle of each shown column, left to right
    let mut next_column = 0.0;
    let mut place = |shown: bool| {
        shown.then(|| {
            let x = column_width / 2.0 + column_width * next_column;
            next_column += 1.0;
            x
        })
    };
    let total_x = place(!options.hide_total_contributions);
    let current_x = place(!options.hide_current_streak);
    let longest_x = place(!options.hide_longest_streak);

    let short = options.short_numbers;
    let weekly = stats.mode == StreakMode::Weekly;
    let label_max = if columns > 0 {
        (width / f64::from(columns) / 7.5).floor() as usize
    } else {
        0
    };
    let date_max = if columns > 0 {
        (width / f64::from(columns) / 6.0).floor() as usize
    } else {
        0
    };
    let (current_label, longest_label) = if weekly {
        ("Week Streak", "Longest Week Streak")
    } else {
        ("Current Streak", "Longest Streak")
    };
    let top = 48.0 + height_offset;
    let label_y = 84.0 + height_offset;
    let dates_y = 114.0 + height_offset;

    let mut body = String::new();

    // The lines between the columns
    let mut bar = String::new();
    for index in 1..columns {
        let _ = write!(
            bar,
            "<line x1='{x}' y1='{}' x2='{x}' y2='{}' vector-effect='non-scaling-stroke' stroke-width='1' stroke='{}' stroke-linejoin='miter' stroke-linecap='square' stroke-miterlimit='3'/>",
            num(28.0 + height_offset / 2.0),
            num(170.0 + height_offset),
            esc(&colors.stroke),
            x = num(column_width * f64::from(index)),
        );
    }
    let _ = write!(body, "<g style='isolation: isolate'>{bar}</g>");

    if let Some(x) = total_x {
        let total_range = format!(
            "{} - Present",
            format_date(stats.first_contribution, format, today)
        );
        let _ = write!(
            body,
            "<g style='isolation: isolate'>{}{}{}</g>",
            column_text(
                x,
                top,
                32,
                &colors.side_nums,
                700,
                28,
                &fade("0.6"),
                &esc(&format_number(stats.total_contributions, short)),
                "Total Contributions big number"
            ),
            column_text(
                x,
                label_y,
                32,
                &colors.side_labels,
                400,
                14,
                &fade("0.7"),
                &split_lines("Total Contributions", label_max, -9),
                "Total Contributions label"
            ),
            column_text(
                x,
                dates_y,
                32,
                &colors.dates,
                400,
                12,
                &fade("0.8"),
                &split_lines(&total_range, date_max, 0),
                "Total Contributions range"
            ),
        );
    }

    if let Some(x) = current_x {
        let ring_animation = if card.animate {
            " style='opacity: 0; animation: fadein 0.5s linear forwards 0.4s'".to_owned()
        } else {
            String::new()
        };
        let number_animation = if card.animate {
            " style='animation: currstreak 0.6s linear forwards'".to_owned()
        } else {
            String::new()
        };
        let _ = write!(
            body,
            "<g style='isolation: isolate'>{label}{dates}<!-- Ring around number --><g mask='url(#mask_out_ring_behind_fire)'><circle cx='{x}' cy='{ring_y}' r='40' fill='none' stroke='{ring}' stroke-width='5'{ring_animation}></circle></g><!-- Fire icon --><g transform='translate({x}, {fire_y})' stroke-opacity='0'{fire_animation}><path d='M -12 -0.5 L 15 -0.5 L 15 23.5 L -12 23.5 L -12 -0.5 Z' fill='none'/><path d='{FIRE}' fill='{fire}' stroke-opacity='0'/></g>{number}</g>",
            label = column_text(
                x,
                108.0 + height_offset,
                32,
                &colors.curr_streak_label,
                700,
                14,
                &fade("0.9"),
                &split_lines(current_label, label_max, -9),
                "Current Streak label"
            ),
            dates = column_text(
                x,
                145.0 + height_offset,
                21,
                &colors.dates,
                400,
                12,
                &fade("0.9"),
                &split_lines(&range(&stats.current, format, today), date_max, 0),
                "Current Streak range"
            ),
            x = num(x),
            ring_y = num(71.0 + height_offset),
            ring = esc(&colors.ring),
            fire_y = num(19.5 + height_offset),
            fire_animation = fade("0.6"),
            fire = esc(&colors.fire),
            number = column_text(
                x,
                top,
                32,
                &colors.curr_streak_num,
                700,
                28,
                &number_animation,
                &esc(&format_number(u64::from(stats.current.length), short)),
                "Current Streak big number"
            ),
        );
    }

    if let Some(x) = longest_x {
        let _ = write!(
            body,
            "<g style='isolation: isolate'>{}{}{}</g>",
            column_text(
                x,
                top,
                32,
                &colors.side_nums,
                700,
                28,
                &fade("1.2"),
                &esc(&format_number(u64::from(stats.longest.length), short)),
                "Longest Streak big number"
            ),
            column_text(
                x,
                label_y,
                32,
                &colors.side_labels,
                400,
                14,
                &fade("1.3"),
                &split_lines(longest_label, label_max, -9),
                "Longest Streak label"
            ),
            column_text(
                x,
                dates_y,
                32,
                &colors.dates,
                400,
                12,
                &fade("1.4"),
                &split_lines(&range(&stats.longest, format, today), date_max, 0),
                "Longest Streak range"
            ),
        );
    }

    // A note in the corner when some weekdays do not break the streak
    if !stats.excluded_days.is_empty() && !weekly {
        let days = stats
            .excluded_days
            .iter()
            .map(|day| day.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let _ = write!(
            body,
            "<g style='isolation: isolate'><!-- Excluded Days --><g transform='translate(5,{})'><text stroke-width='0' fill='{}' stroke='none' font-family='{}' font-weight='400' font-size='10px' font-style='normal'{}>Excluding {}</text></g></g>",
            num(height - 8.0),
            esc(&colors.exclude_days_label),
            esc(FONT),
            fade("0.9"),
            esc(&days),
        );
    }

    let mask_x = current_x.unwrap_or(-999.0);
    let mut svg = String::new();
    let _ = write!(
        svg,
        "<svg xmlns='http://www.w3.org/2000/svg' xmlns:xlink='http://www.w3.org/1999/xlink' style='isolation: isolate' viewBox='0 0 {w} {h}' width='{w}px' height='{h}px' direction='ltr' role='img' aria-labelledby='titleId descId'>",
        w = num(width),
        h = num(height),
    );
    let _ = write!(svg, "<!-- repobeats streak theme: {} -->", options.theme.id);
    let description = format!(
        "{} contributions, a current streak of {} {unit} and a longest streak of {} {unit}",
        format_number(stats.total_contributions, false),
        stats.current.length,
        stats.longest.length,
        unit = if weekly { "weeks" } else { "days" },
    );
    let _ = write!(
        svg,
        "<title id='titleId'>GitHub streak stats of {}</title><desc id='descId'>{}</desc>",
        esc(login),
        esc(&description)
    );
    let _ = write!(
        svg,
        "<style>@keyframes currstreak {{ 0% {{ font-size: 3px; opacity: 0.2; }} 80% {{ font-size: 34px; opacity: 1; }} 100% {{ font-size: 28px; opacity: 1; }} }} @keyframes fadein {{ 0% {{ opacity: 0; }} 100% {{ opacity: 1; }} }} @media (prefers-reduced-motion: reduce) {{ * {{ animation-duration: 0s !important; animation-delay: 0s !important; }} }}</style>"
    );
    let _ = write!(
        svg,
        "<defs><clipPath id='outer_rectangle'><rect width='{w}' height='{h}' rx='{r}'/></clipPath><mask id='mask_out_ring_behind_fire'><rect width='{w}' height='{h}' fill='white'/><ellipse id='mask-ellipse' cx='{mx}' cy='32' rx='13' ry='18' fill='black'/></mask>{gradient}</defs>",
        w = num(width),
        h = num(height),
        r = num(options.border_radius),
        mx = num(mask_x),
        gradient = colors.gradient,
    );
    let _ = write!(
        svg,
        "<g clip-path='url(#outer_rectangle)'><g style='isolation: isolate'><rect stroke='{}' fill='{}' rx='{}' x='0.5' y='0.5' width='{}' height='{}'/></g>{body}</g></svg>",
        esc(&colors.border),
        esc(&colors.background),
        num(options.border_radius),
        num(width - 1.0),
        num(height - 1.0),
    );
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn numbers_are_grouped_and_shortened() {
        assert_eq!(format_number(0, false), "0");
        assert_eq!(format_number(1_234, false), "1,234");
        assert_eq!(format_number(1_234_567, false), "1,234,567");
        assert_eq!(format_number(999, true), "999");
        assert_eq!(format_number(1_000, true), "1K");
        assert_eq!(format_number(1_250, true), "1.3K");
        assert_eq!(format_number(12_340, true), "12.3K");
        assert_eq!(format_number(3_400_000, true), "3.4M");
    }

    #[test]
    fn php_style_dates() {
        let date = d("2026-03-01");
        assert_eq!(php_date(date, "M j, Y"), "Mar 1, 2026");
        assert_eq!(php_date(date, "d/m/y"), "01/03/26");
        assert_eq!(php_date(date, "l jS F"), "Sunday 1st March");
        assert_eq!(php_date(d("2026-03-22"), "jS"), "22nd");
        assert_eq!(php_date(d("2026-03-11"), "jS"), "11th");
        assert_eq!(php_date(date, "\\Y\\e\\a\\r Y"), "Year 2026");
        assert_eq!(php_date(date, "D"), "Sun");
    }

    #[test]
    fn the_year_is_left_out_for_this_year_only() {
        let today = d("2026-12-01");
        assert_eq!(format_date(d("2026-03-01"), None, today), "Mar 1");
        assert_eq!(format_date(d("2024-03-01"), None, today), "Mar 1, 2024");
        // Text in [] is for other years only
        assert_eq!(
            format_date(d("2026-03-01"), Some("j M[, Y]"), today),
            "1 Mar"
        );
        assert_eq!(
            format_date(d("2024-03-01"), Some("j M[, Y]"), today),
            "1 Mar, 2024"
        );
    }

    #[test]
    fn long_text_is_split_in_two_lines() {
        assert_eq!(split_lines("Current Streak", 22, -9), "Current Streak");
        assert_eq!(
            split_lines("Total Contributions", 10, -9),
            "<tspan x='0' dy='-9'>Total</tspan><tspan x='0' dy='16'>Contributions</tspan>"
        );
        assert_eq!(
            split_lines("Mar 1, 2016 - Present", 12, 0),
            "<tspan x='0' dy='0'>Mar 1, 2016</tspan><tspan x='0' dy='16'>- Present</tspan>"
        );
        assert_eq!(split_lines("A&B", 22, 0), "A&amp;B");
        assert_eq!(word_wrap("aaaaaaaaaa bb cc", 4), ["aaaaaaaaaa", "bb", "cc"]);
    }
}
