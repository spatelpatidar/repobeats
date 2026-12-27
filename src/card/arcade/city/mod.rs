//! The pixel city: every week is a street and every day a lot on an isometric
//! block. An active day builds a tower with one floor per contribution, an idle
//! day stays an empty lot.
//!
//! A tower stops at [`MAX_FLOORS`], or a day with hundreds of contributions
//! would leave the card. Such a tower gets its exact number written above it.
//! The colors are relative to the profile ([`Ranks`]).
use super::options::ArcadeOptions;
use super::rank::Ranks;
use super::rng::Rng;
use super::scene::{Cell, ROWS, Scene, escape};
use std::fmt::Write;

pub const MAX_FLOORS: u32 = 40;
/// More numbers than this and they hide the city.
const MAX_NUMBERS: usize = 10;

const WIDTH: f64 = 1100.0;
const HEIGHT: f64 = 644.0;
/// The city is drawn on a 1600 wide canvas, scaled and moved down to make room
/// for the title.
const SCALE: f64 = WIDTH / 1600.0;
const DOWN: f64 = 82.0;

/// The left corner of the first lot, one week to the right and one day forward.
const ORIGIN: (f64, f64) = (93.0, 532.0);
const WEEK: (f64, f64) = (23.4, -6.5);
const DAY: (f64, f64) = (21.0, 17.0);
const FLOOR: f64 = 4.4;

/// The shares of the active days, in percent, below each step to a brighter tower.
const STEPS: [usize; 3] = [30, 60, 85];

/// Left wall, right wall, roof and windows.
type Paint = [&'static str; 4];
const PAINTS: [[Paint; 3]; 4] = [
    [
        ["#2b3448", "#424f6b", "#7c8aa8", "#9fb8ff"],
        ["#26374f", "#3a5271", "#6d86a8", "#5fd4ff"],
        ["#2b3448", "#424f6b", "#7c8aa8", "#9fb8ff"],
    ],
    [
        ["#1c4a5c", "#2c7288", "#8ad6e0", "#6dffe6"],
        ["#1e3f66", "#2f6296", "#8cc4ee", "#7ae7ff"],
        ["#3a4559", "#5a6a86", "#b9c8de", "#8fd0ff"],
    ],
    [
        ["#2a2f66", "#474fa6", "#bcc2ff", "#b58cff"],
        ["#17386b", "#2a63b0", "#a9d4ff", "#46f0ff"],
        ["#3d4a63", "#66799c", "#e3eeff", "#5ab8ff"],
    ],
    [
        ["#123a78", "#2874cf", "#d4ecff", "#3df6ff"],
        ["#2b2466", "#5243b0", "#d9d0ff", "#ff6ad5"],
        ["#4a5874", "#8598bb", "#ffffff", "#54d6ff"],
    ],
];

/// A full tower of [`MAX_FLOORS`], standing on (0, 0). A shorter building is the
/// same tower sunk into the ground and clipped, with its roof on top.
fn tower(out: &mut String, id: &str, paint: Paint, rng: &mut Rng) {
    let [left, right, _, glass] = paint;
    let h = FLOOR * f64::from(MAX_FLOORS);
    let _ = write!(
        out,
        r##"<g id="{id}"><path d="M0 0L14.3 11.5v-{h}L0 -{h}Z" fill="{left}"/><path d="M14.3 11.5L30.2 7.1v-{h}l-15.9 4.4Z" fill="{right}"/><path d="M16.2 11l3.5 -1v-{h}l-3.5 1Z" fill="#fff" opacity=".1"/>"##
    );
    let mut lines = String::new();
    let (mut lit, mut dim, mut twinkle) = (String::new(), String::new(), String::new());
    for floor in 0..MAX_FLOORS {
        let up = FLOOR * f64::from(floor);
        let _ = write!(lines, "M0 {:.1}l14.3 11.5l15.9 -4.4", -up - FLOOR);
        for window in [
            format!("M1.7 {:.1}l10.9 8.8v-2.2l-10.9 -8.8Z", 0.2 - up),
            format!("M16.2 {:.1}l12.1 -3.3v-2.2l-12.1 3.3Z", 9.8 - up),
        ] {
            match rng.below(20) {
                0..=3 => dim.push_str(&window),
                4 => twinkle.push_str(&window),
                _ => lit.push_str(&window),
            }
        }
    }
    let _ = write!(
        out,
        r##"<path d="{lines}" fill="none" stroke="#0b1220"/><path d="{dim}" fill="#0d1626" opacity=".6"/><path d="{lit}" fill="{glass}"/><path class="tw" d="{twinkle}" fill="{glass}"/></g>"##
    );
}

/// A building of `floors` floors on the lot at (0, 0), without its clip.
fn building(out: &mut String, level: usize, variant: usize, floors: u32) {
    let [_, _, roof, glass] = PAINTS[level - 1][variant];
    let top = FLOOR * f64::from(floors);
    let sunk = FLOOR * f64::from(MAX_FLOORS) - top;
    let _ = write!(
        out,
        r##"<use href="#t{level}-{variant}" y="{sunk:.1}"/><path d="M0 {:.1}l14.3 11.5l15.9 -4.4l-14.3 -11.5Z" fill="{roof}" stroke="{glass}"/>"##,
        -top
    );
    // the brightest towers carry an antenna
    if level == PAINTS.len() {
        let _ = write!(
            out,
            r##"<path d="M15.1 {:.1}v-16" stroke="#e8f2ff" stroke-width="1.2"/><circle class="bk" cx="15.1" cy="{:.1}" r="5" fill="{glass}" opacity=".35"/><circle cx="15.1" cy="{:.1}" r="1.8" fill="{glass}"/>"##,
            3.5 - top,
            -12.5 - top,
            -12.5 - top
        );
    }
}

/// The left corner of a lot on the canvas.
fn lot(col: usize, row: usize) -> (f64, f64) {
    let (col, row) = (col as f64, row.min(ROWS - 1) as f64);
    (
        ORIGIN.0 + col * WEEK.0 + row * DAY.0,
        ORIGIN.1 + col * WEEK.1 + row * DAY.1,
    )
}

fn css(options: &ArcadeOptions) -> String {
    let mut s = options.theme.css();
    s.push_str("text.cyh{font-size:22px;font-weight:700}text.cys{font-size:13px}text.cyl{font-size:13px;fill:#e6edf5}text.cym{font-size:17px;font-weight:700;fill:#9aa8b8}text.cyn{font-size:18px;font-weight:700;fill:#fff;stroke:#0c1118;stroke-width:4px;paint-order:stroke}");
    let _ = write!(
        s,
        ".tw{{animation:tw {:.2}s ease-in-out infinite}}@keyframes tw{{50%{{opacity:.1}}}}.bk{{animation:bk {:.2}s ease-in-out infinite}}@keyframes bk{{50%{{opacity:.08}}}}.up{{animation:up .4s backwards}}@keyframes up{{from{{opacity:0}}}}@media (prefers-reduced-motion:reduce){{*{{animation:none!important}}}}",
        4.0 / options.speed,
        1.8 / options.speed
    );
    s
}

/// The night sky, the two saucers and the block the city stands on.
fn ground(rng: &mut Rng, speed: f64, animate: bool) -> String {
    let mut s = String::new();
    for _ in 0..110 {
        let _ = write!(
            s,
            r##"<circle cx="{}" cy="{}" r="{:.1}" fill="#cfe0ff" opacity=".{}"{}/>"##,
            30 + rng.below(1540),
            rng.below(420),
            0.6 + rng.below(9) as f64 / 10.0,
            25 + rng.below(50),
            if rng.below(4) == 0 {
                r#" class="tw""#
            } else {
                ""
            }
        );
    }
    if animate {
        for (from, to, dur, size, lamp) in [
            ("-90 205", "1690 190", 26.0, 1.15, "#ffd77a"),
            ("1690 150", "-90 135", 34.0, 0.7, "#ff8ad8"),
        ] {
            let _ = write!(
                s,
                r##"<g><animateTransform attributeName="transform" type="translate" values="{from};{to}" dur="{:.1}s" repeatCount="indefinite"/><g transform="scale({size})"><path d="M-20 -2C-20 -30 20 -30 20 -2Z" fill="#9fe8ff" opacity=".55"/><ellipse cy="-10" rx="8" ry="9" fill="#7ee36b"/><ellipse cy="3" rx="44" ry="12" fill="#8f9bb3"/><ellipse rx="44" ry="10" fill="#c3cde0"/><g fill="{lamp}"><circle class="bk" cx="-33" cy="3" r="2.8"/><circle cx="-17" cy="6" r="2.8"/><circle class="bk" cy="7" r="2.8"/><circle cx="17" cy="6" r="2.8"/><circle class="bk" cx="33" cy="3" r="2.8"/></g></g></g>"##,
                dur / speed
            );
        }
    }
    s.push_str(r##"<path d="M76.5 557.3L238.2 704.2L1494.7 355.2L1333 208.3Z" fill="#000" opacity=".35"/><path d="M76.5 531.3L238.2 662.2v18L76.5 549.3Z" fill="#2b333f"/><path d="M238.2 662.2L1494.7 313.2v18L238.2 680.2Z" fill="#3a4453"/><path d="M76.5 531.3L1333 182.3L1494.7 313.2L238.2 662.2Z" fill="#303947"/>"##);
    // the lit streets between the weekdays
    for street in 0..8 {
        let step = f64::from(street);
        let _ = write!(
            s,
            r##"<path d="M{:.1} {:.1}l1256.6 -349.1" stroke="#3fc9e8" stroke-width=".9" opacity=".45"/>"##,
            83.8 + step * DAY.0,
            537.3 + step * DAY.1
        );
    }
    if animate {
        for (from, to, dur, color) in [
            ("76 531", "1333 182", 7.0, "#59f0ff"),
            ("1495 313", "238 662", 9.0, "#ff6ad5"),
            ("231 656", "1487 307", 11.0, "#ffd77a"),
        ] {
            let _ = write!(
                s,
                r#"<g><animateTransform attributeName="transform" type="translate" values="{from};{to}" dur="{:.1}s" repeatCount="indefinite"/><circle r="6" fill="{color}" opacity=".3"/><circle r="2.6" fill="{color}"/></g>"#,
                dur / speed
            );
        }
    }
    s
}

/// The exact numbers of the towers that hit the limit: the [`MAX_NUMBERS`]
/// biggest, leaving out one that would cover another. Every tower also has its
/// number as a tooltip.
fn numbers(cells: &[&Cell]) -> Vec<(f64, f64, u32)> {
    let mut capped: Vec<&&Cell> = cells.iter().filter(|c| c.count > MAX_FLOORS).collect();
    capped.sort_by_key(|c| std::cmp::Reverse(c.count));
    let half = |count: u32| (count.to_string().len() as f64 * 11.0 + 6.0) / 2.0;
    let mut placed: Vec<(f64, f64, u32)> = Vec::new();
    for c in capped {
        let (x, y) = lot(c.col, c.row);
        let (x, y) = (x + 15.0, y - FLOOR * f64::from(MAX_FLOORS) - 22.0);
        // some air around each number, so a row of equal days stays readable
        let free = placed.iter().all(|&(px, py, n)| {
            (px - x).abs() >= half(n) + half(c.count) + 40.0 || (py - y).abs() >= 40.0
        });
        if free {
            placed.push((x, y, c.count));
        }
        if placed.len() == MAX_NUMBERS {
            break;
        }
    }
    placed
}

fn labels(cells: &[Cell]) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut s = String::new();
    let mut last = ("", -9i64);
    for c in cells {
        let month: usize = c.date[5..7].parse().unwrap_or(1);
        let name = MONTHS[month - 1];
        if name == last.0 || (c.row != 0 && c.col != 0) || c.col as i64 - last.1 < 3 {
            continue;
        }
        let (x, y) = lot(c.col, 0);
        let _ = write!(
            s,
            r#"<text class="cym" x="{:.0}" y="{:.0}" text-anchor="middle">{name}</text>"#,
            x + 218.0,
            y + 154.0
        );
        last = (name, c.col as i64);
    }
    for (row, name) in [(1, "Mon"), (3, "Wed"), (5, "Fri")] {
        let (x, y) = lot(0, row);
        let _ = write!(
            s,
            r#"<text class="cym" x="{:.0}" y="{:.0}" text-anchor="middle">{name}</text>"#,
            x - 26.0,
            y + 28.0
        );
    }
    s
}

/// What the colors mean, with the profile's own numbers.
fn legend(ranks: &Ranks) -> String {
    // the card's text is monospace at 13px
    const CHAR: f64 = 7.8;
    const GAP: f64 = 24.0;
    const ICON: f64 = 22.0;
    let note = format!("1 floor = 1 contribution, up to {MAX_FLOORS}");
    let label = |text: &str| text.len() as f64 * CHAR;
    let levels: Vec<(usize, String)> = (1..=PAINTS.len())
        .filter_map(|level| Some((level, format!("{}+", ranks.from(level)?))))
        .collect();
    let width = 20.0
        + label("Empty lot")
        + levels
            .iter()
            .map(|(_, text)| GAP + ICON + 6.0 + label(text))
            .sum::<f64>()
        + GAP
        + label(&note);
    let left = (WIDTH - width) / 2.0;
    let mut s = format!(
        r##"<rect x="{:.0}" y="586" width="{:.0}" height="46" rx="23" fill="#1c2633" stroke="#3f4d5e"/><path d="M{left:.0} 609l7 -4l7 4l-7 4Z" fill="#1b222e" stroke="#8a94a6"/><text class="cyl" x="{:.0}" y="614">Empty lot</text>"##,
        left - 24.0,
        width + 48.0,
        left + 20.0
    );
    let mut x = left + 20.0 + label("Empty lot");
    for (level, text) in &levels {
        x += GAP;
        let floors = 1 + *level as u32;
        let _ = write!(
            s,
            r#"<g transform="translate({x:.0} 616) scale(.65)" clip-path="url(#lot)">"#
        );
        building(&mut s, *level, 0, floors);
        x += ICON + 6.0;
        let _ = write!(
            s,
            r#"</g><text class="cyl" x="{x:.0}" y="614">{text}</text>"#
        );
        x += label(text);
    }
    let _ = write!(
        s,
        r#"<text class="cyl" x="{:.0}" y="614">{note}</text>"#,
        x + GAP
    );
    s
}

pub fn render(s: &Scene, options: &ArcadeOptions, login: &str, animate: bool) -> String {
    let mut rng = Rng::new(options.seed);
    let speed = options.speed;
    let ranks = Ranks::new(s.cells.iter().map(|c| c.count), &STEPS);
    let active = s.cells.iter().filter(|c| c.count > 0).count();
    let busiest = ranks.busiest();
    let title = format!("{}'s code city", escape(login));
    let summary = format!(
        "{} contributions · {active} active days · busiest day {busiest}",
        s.total
    );
    let shown = s.shown_width();

    let mut defs = String::from(
        r##"<radialGradient id="night" cx=".55" cy=".45" r=".75"><stop offset="0" stop-color="#1d2838"/><stop offset="1" stop-color="#0c1118"/></radialGradient><clipPath id="lot"><path d="M-1 0L14.3 12.3L31.2 7.6V-220H-1Z"/></clipPath>"##,
    );
    for (level, paints) in PAINTS.iter().enumerate() {
        for (variant, &paint) in paints.iter().enumerate() {
            tower(
                &mut defs,
                &format!("t{}-{variant}", level + 1),
                paint,
                &mut rng,
            );
        }
    }

    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{shown:.0}" height="{:.0}" viewBox="0 0 {WIDTH:.0} {HEIGHT:.0}" role="img" aria-label="{title}: {summary}"><style>{}</style><defs>{defs}</defs><clipPath id="sky"><rect x="14" y="62" width="1072" height="514" rx="12"/></clipPath><rect class="bg" width="{WIDTH:.0}" height="{HEIGHT:.0}" rx="14"/><text class="t cyh" x="20" y="30">{title}</text><text class="m cys" x="20" y="50">{summary}</text><g clip-path="url(#sky)"><rect x="14" y="62" width="1072" height="514" fill="url(#night)"/><g transform="translate(0 {DOWN}) scale({SCALE})">{}"##,
        (HEIGHT * shown / WIDTH).round(),
        css(options),
        ground(&mut rng, speed, animate),
    );

    // back to front, so a tower covers the lots behind it
    let mut order: Vec<&Cell> = s.cells.iter().collect();
    order.sort_by(|a, b| lot(a.col, a.row).1.total_cmp(&lot(b.col, b.row).1));
    for c in &order {
        let (x, y) = lot(c.col, c.row);
        let paint = if c.count == 0 {
            r##"fill="#1b222e" stroke="#5d687b" stroke-width=".8""##
        } else {
            r##"fill="#4b5669""##
        };
        let _ = write!(
            out,
            r#"<path d="M{x:.1} {y:.1}l19.2 -5.3l17.2 14l-19.2 5.3Z" {paint}/>"#
        );
    }
    for c in &order {
        let variant = rng.below(PAINTS[0].len());
        let Some(level) = ranks.level(c.count) else {
            continue;
        };
        let floors = c.count.min(MAX_FLOORS);
        let (x, y) = lot(c.col, c.row);
        let _ = write!(
            out,
            r#"<g transform="translate({x:.1} {y:.1})" clip-path="url(#lot)"><title>{} contributions on {}</title><g>"#,
            c.count, c.date
        );
        building(&mut out, level, variant, floors);
        if animate {
            // the city is built from the first week to the last
            let wait = (0.2 + c.col as f64 * 0.06) / speed;
            let rise = 0.9 / speed;
            let drop = FLOOR * f64::from(floors) + 32.0;
            let _ = write!(
                out,
                r#"<animateTransform attributeName="transform" type="translate" values="0 {drop:.0};0 {drop:.0};0 0" keyTimes="0;{:.3};1" calcMode="spline" keySplines="0 0 1 1;.2 .8 .3 1" dur="{:.2}s" fill="freeze"/>"#,
                wait / (wait + rise),
                wait + rise
            );
        }
        out.push_str("</g></g>");
    }
    out.push_str(&labels(&s.cells));
    let built = (0.2 + s.cols as f64 * 0.06 + 0.9) / speed;
    for (x, y, count) in numbers(&order) {
        let class = if animate { " up" } else { "" };
        let _ = write!(
            out,
            r#"<text class="cyn{class}" style="animation-delay:{built:.2}s" x="{x:.0}" y="{y:.0}" text-anchor="middle">{count}</text>"#
        );
    }
    out.push_str("</g></g>");
    out.push_str(&legend(&ranks));
    if !options.hide_border {
        let _ = write!(
            out,
            r#"<rect x=".5" y=".5" width="{:.0}" height="{:.0}" rx="14" fill="none" style="stroke:var(--muted);stroke-opacity:.35"/>"#,
            WIDTH - 1.0,
            HEIGHT - 1.0
        );
    }
    out.push_str("</svg>");
    out
}
