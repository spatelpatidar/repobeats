//! Draws the trophies as one SVG, laid out like github-profile-trophy.

use std::fmt::Write as _;

use chrono::{DateTime, Utc};

use crate::card::options::CardOptions;

use super::{
    data::TrophyData,
    icons::{CUP_PATHS, LAUREL_PATHS, LAUREL_TRANSFORM},
    list::{Trophy, TrophyRank, select_trophies},
    options::{PANEL_SIZE, TrophyOptions},
    theme::TrophyTheme,
};

const FONT: &str = "Segoe UI,Helvetica,Arial,sans-serif,Apple Color Emoji,Segoe UI Emoji";
const BAR_WIDTH: f64 = 80.0;

/// The trophy card of `data` as of `now`. Of the shared card options only
/// `animate` applies: a trophy has a fixed size and its own themes.
pub fn render_trophy(
    data: &TrophyData,
    now: DateTime<Utc>,
    card: CardOptions,
    options: &TrophyOptions,
) -> String {
    let mut trophies = select_trophies(&data.stats(now), options);
    let count = trophies.len() as u32;
    let columns = options.columns.unwrap_or(count);
    let rows = if columns == 0 {
        0
    } else {
        count.div_ceil(columns).min(options.rows)
    };
    trophies.truncate((columns * rows) as usize);
    let extent = |cells: u32, margin: u32| match cells {
        0 => 0,
        cells => PANEL_SIZE * cells + margin * (cells - 1),
    };
    let width = extent(columns, options.margin_width);
    let height = extent(rows, options.margin_height);

    let mut svg = format!(
        r#"<svg width="{width}" height="{height}" viewBox="0 0 {width} {height}" fill="none" xmlns="http://www.w3.org/2000/svg">"#
    );
    if card.animate {
        svg.push_str(
            "<style>@media (prefers-reduced-motion: reduce) { * { animation-duration: 0s !important; } }</style>",
        );
    }
    for (index, trophy) in trophies.iter().enumerate() {
        let index = index as u32;
        let x = (PANEL_SIZE + options.margin_width) * (index % columns);
        let y = (PANEL_SIZE + options.margin_height) * (index / columns);
        panel(&mut svg, trophy, (x, y), card.animate, options);
    }
    svg.push_str("</svg>");
    svg
}

fn panel(
    svg: &mut String,
    trophy: &Trophy,
    (x, y): (u32, u32),
    animate: bool,
    options: &TrophyOptions,
) {
    let theme = options.theme;
    let size = PANEL_SIZE;
    let inner = size - 1;
    let frame = u8::from(!options.no_frame);
    let fill = u8::from(!options.no_background);
    let _ = write!(
        svg,
        r##"<svg x="{x}" y="{y}" width="{size}" height="{size}" viewBox="0 0 {size} {size}" fill="none" xmlns="http://www.w3.org/2000/svg"><rect x="0.5" y="0.5" rx="4.5" width="{inner}" height="{inner}" stroke="#e1e4e8" fill="{background}" stroke-opacity="{frame}" fill-opacity="{fill}"/>"##,
        background = theme.background,
    );
    cup(svg, trophy.rank, theme);
    for (baseline, font_size, color, text) in [
        (18, "13", theme.title, trophy.title),
        (85, "10.5", theme.text, trophy.message),
        (97, "10", theme.text, trophy.detail.as_str()),
    ] {
        let _ = write!(
            svg,
            r#"<text x="50%" y="{baseline}" text-anchor="middle" font-family="{FONT}" font-weight="bold" font-size="{font_size}" fill="{color}">{text}</text>"#
        );
    }
    progress_bar(svg, trophy, theme.next_rank_bar, animate);
    svg.push_str("</svg>");
}

/// The bar under the score: how close the next rank is.
fn progress_bar(svg: &mut String, trophy: &Trophy, color: &str, animate: bool) {
    let title = trophy.title;
    let filled = BAR_WIDTH * trophy.progress;
    if animate {
        let _ = write!(
            svg,
            "<style>@keyframes {title}RankAnimation {{ from {{ width: 0px; }} to {{ width: {filled}px; }} }} #{title}-rank-progress {{ animation: {title}RankAnimation 1s forwards ease-in-out; }}</style>"
        );
    }
    let _ = write!(
        svg,
        r#"<rect x="15" y="101" rx="1" width="{BAR_WIDTH}" height="3.2" opacity="0.3" fill="{color}"/><rect id="{title}-rank-progress" x="15" y="101" rx="1" width="{filled}" height="3.2" fill="{color}"/>"#
    );
}

/// The cup of a rank: laurel behind the A and S ranks, one small cup beside
/// a double rank (`AA`, `SS`) and two beside a triple one.
fn cup(svg: &mut String, rank: TrophyRank, theme: &TrophyTheme) {
    use TrophyRank::{A, Aa, Aaa, B, C, S, Secret, Ss, Sss, Unknown};

    let (base, shadow, letter_color, middle) = match rank {
        Sss | Ss | S => (
            theme.s_rank_base,
            theme.s_rank_shadow,
            theme.s_rank_text,
            70,
        ),
        Aaa | Aa | A => (
            theme.a_rank_base,
            theme.a_rank_shadow,
            theme.a_rank_text,
            70,
        ),
        B => (
            theme.b_rank_base,
            theme.b_rank_shadow,
            theme.b_rank_text,
            70,
        ),
        Secret | C | Unknown => (
            theme.default_rank_base,
            theme.default_rank_shadow,
            theme.default_rank_text,
            50,
        ),
    };
    let (stops, letter_color) = if rank == Secret {
        (
            [
                (0, theme.secret_rank_1),
                (50, theme.secret_rank_2),
                (100, theme.secret_rank_3),
            ],
            theme.secret_rank_text,
        )
    } else {
        ([(0, base), (middle, base), (100, shadow)], letter_color)
    };

    if matches!(rank, Sss | Ss | S | Aaa | Aa | A) {
        let _ = write!(
            svg,
            r#"<svg width="90pt" height="90pt" viewBox="0 0 100 100" preserveAspectRatio="xMidYMid meet"><g transform="{LAUREL_TRANSFORM}" fill="{laurel}" stroke="none">"#,
            laurel = theme.laurel,
        );
        for path in LAUREL_PATHS {
            let _ = write!(svg, r#"<path d="{path}"/>"#);
        }
        svg.push_str("</g></svg>");
    }

    let letter = &rank.name()[..1];
    let drawing = format!(
        r#"{CUP_PATHS}<circle cx="8" cy="6" r="4" fill="{circle}"/><text x="6" y="8" font-family="Courier, Monospace" font-size="7" fill="{letter_color}">{letter}</text>"#,
        circle = theme.icon_circle,
    );
    let sides: &[u32] = match rank {
        Aa | Ss => &[68],
        Aaa | Sss => &[7, 68],
        _ => &[],
    };
    for x in sides {
        let _ = write!(
            svg,
            r#"<svg x="{x}" y="35" width="65" height="65" viewBox="0 0 30 30" fill="{base}">{drawing}</svg>"#
        );
    }

    // `?` is not a valid id.
    let id = match rank {
        Unknown => "rank-unknown".to_owned(),
        rank => format!("rank-{}", rank.name()),
    };
    let _ = write!(
        svg,
        r#"<defs><linearGradient id="{id}" gradientTransform="rotate(45)">"#
    );
    for (offset, color) in stops {
        let _ = write!(svg, r#"<stop offset="{offset}%" stop-color="{color}"/>"#);
    }
    let _ = write!(
        svg,
        r#"</linearGradient></defs><svg x="28" y="20" width="100" height="100" viewBox="0 0 30 30" fill="url(#{id})">{drawing}</svg>"#
    );
}
