//! The aquarium: the calendar is the sand floor of a tank, the year running from
//! left to right. A day without contributions is empty sand; active days are,
//! from the quietest to the busiest, bubbles, water plants, coral and fish.
//! A fish swims above its day, the higher the more contributions it had.
//!
//! Which of the four a day gets is relative to the profile ([`Ranks`]), so the
//! busiest day is a fish whether it has 20 contributions or 200.
use super::options::ArcadeOptions;
use super::rank::Ranks;
use super::rng::Rng;
use super::scene::{Cell, ROWS, Scene, escape};
use std::fmt::Write;

const WIDTH: f64 = 1100.0;
const HEIGHT: f64 = 710.0;
/// The tank is drawn on a 1800 wide canvas and scaled to the card.
const SCALE: f64 = WIDTH / 1800.0;

/// The share of the active days, in percent, below plants, coral and fish.
const STEPS: [usize; 3] = [25, 60, 88];
const NAMES: [&str; 4] = ["Bubbles", "Plant", "Coral", "Fish"];

/// The floor row of Sunday, and the distance to the next weekday.
const FLOOR: (f64, f64) = (818.0, 25.6);
/// The height of the quietest and of the busiest fish.
const DEPTHS: (f64, f64) = (640.0, 244.0);

/// The light and the dark tone of each coral color.
const CORALS: [(&str, &str); 6] = [
    ("#ffb3a0", "#b8342f"),
    ("#ffd9a0", "#c4721a"),
    ("#f3b0e8", "#8a2f8f"),
    ("#fff0a0", "#b08a10"),
    ("#ff9ec0", "#a81e5c"),
    ("#c9b0ff", "#4c35a8"),
];

const ROUND_BODY: &str = "M-26 0C-18 -18 8 -18 19 0C8 18 -18 18 -26 0Z";
const TALL_BODY: &str = "M-24 0C-16 -24 10 -22 18 0C10 22 -16 24 -24 0Z";
const SLIM_BODY: &str = "M-28 0C-18 -14 8 -15 20 0C8 15 -18 14 -28 0Z";

struct Fish {
    body: &'static str,
    light: &'static str,
    dark: &'static str,
    fin: &'static str,
    /// Drawn on the body, clipped to it.
    marks: &'static str,
}

const FISH: [Fish; 6] = [
    Fish {
        body: ROUND_BODY,
        light: "#ffb347",
        dark: "#e4550a",
        fin: "#ff8c1a",
        marks: r##"<path d="M-8 -20Q-2 0 -8 20M8 -20Q14 0 8 20" stroke="#fff" stroke-width="6" fill="none"/>"##,
    },
    Fish {
        body: ROUND_BODY,
        light: "#5fc8ff",
        dark: "#0a48c8",
        fin: "#ffd21f",
        marks: r##"<path d="M-12 -6Q4 -16 17 0Q2 -2 -2 8Q-6 -4 -12 -6Z" fill="#061a3a"/>"##,
    },
    Fish {
        body: TALL_BODY,
        light: "#fff6b0",
        dark: "#f2b705",
        fin: "#ffcf0f",
        marks: "",
    },
    Fish {
        body: TALL_BODY,
        light: "#ffffff",
        dark: "#cfd8df",
        fin: "#ffd21f",
        marks: r##"<path d="M-9 -20Q-3 0 -9 20M3 -20Q9 0 3 20M14 -20Q20 0 14 20" stroke="#141c28" stroke-width="6" fill="none"/>"##,
    },
    Fish {
        body: ROUND_BODY,
        light: "#ff7a66",
        dark: "#b3122a",
        fin: "#e8432f",
        marks: "",
    },
    Fish {
        body: SLIM_BODY,
        light: "#f4b0ff",
        dark: "#7a35c0",
        fin: "#ff5fa8",
        marks: "",
    },
];

const BUBBLES: &str = r##"<g id="bubbles" fill="url(#bub)" fill-opacity=".75" stroke="#fff" stroke-width=".8"><circle cx="-4" cy="-8" r="7"/><circle cx="5" cy="-20" r="5"/><circle cx="-2" cy="-31" r="3.5"/><circle cx="6" cy="-39" r="2.5"/></g>"##;
const PLANT: &str = r#"<g id="plant"><path d="M-13 0Q-23 -29 -15 -52Q-14 -23 -5 0Z" fill="url(#g0)"/><path d="M-4 0Q10 -43 4 -78Q19 -35 4 0Z" fill="url(#g1)"/><path d="M5 0Q25 -33 15 -60Q34 -27 13 0Z" fill="url(#g2)"/><path d="M-7 0Q-7 -22 -5 -40Q2 -18 1 0Z" fill="url(#g0)"/></g>"#;

/// Coral number `shape` (of four) in color number `color`.
fn coral(out: &mut String, shape: usize, color: usize) {
    let (light, dark) = CORALS[color];
    let _ = write!(out, r#"<g id="coral{shape}-{color}">"#);
    match shape {
        // branches
        0 => {
            const ARMS: &str = "M0 0C0 -30 -4 -50 -2 -92M0 -28C-18 -36 -30 -52 -30 -76M-18 -44C-20 -58 -14 -68 -16 -82M0 -40C18 -46 28 -66 28 -88M16 -54C30 -56 36 -62 38 -72M-2 -66C8 -74 10 -82 12 -100";
            for (stroke, width) in [(dark, 10), (light, 4)] {
                let _ = write!(
                    out,
                    r#"<path d="{ARMS}" stroke="{stroke}" stroke-width="{width}" fill="none" stroke-linecap="round"/>"#
                );
            }
            for (x, y) in [
                (-2, -92),
                (-30, -76),
                (-16, -82),
                (28, -88),
                (38, -72),
                (12, -100),
            ] {
                let _ = write!(
                    out,
                    r#"<circle cx="{x}" cy="{y}" r="6" fill="url(#c{color})"/>"#
                );
            }
        }
        // shelves
        1 => {
            let _ = write!(out, r#"<path d="M-7 0L-4 -60H4L7 0Z" fill="{dark}"/>"#);
            for (x, y, half) in [(-30, -26, 15), (-36, -50, 12), (-18, -72, 14)] {
                let (wide, quarter) = (4 * half, half / 2);
                let _ = write!(
                    out,
                    r#"<path d="M{x} {y}c{half} 30 {} 30 {wide} 0z" fill="url(#c{color})"/><path d="M{x} {y}q{quarter} -12 {half} 0t{half} 0t{half} 0t{half} 0q-{} 12 -{wide} 0z" fill="{dark}" stroke="{light}" stroke-width="2.5"/>"#,
                    3 * half,
                    2 * half
                );
            }
        }
        // tubes
        2 => {
            for (tube, x, y, r) in [
                (
                    "M-22.5 0Q-29 -34 -24.5 -68H-7.5Q-11.7 -34 -9.5 0Z",
                    -16,
                    -68,
                    8.5,
                ),
                ("M7.5 0Q1 -40 5.5 -80H22.5Q18.3 -40 20.5 0Z", 14, -80, 8.5),
                ("M-8.5 0Q-16 -52 -10.5 -104H8.5Q4 -52 6.5 0Z", -1, -104, 9.5),
            ] {
                let _ = write!(
                    out,
                    r#"<path d="{tube}" fill="url(#c{color})"/><ellipse cx="{x}" cy="{y}" rx="{r}" ry="4.5" fill="{dark}" stroke="{light}" stroke-width="2.5"/>"#
                );
            }
        }
        // round heads
        _ => {
            let _ = write!(out, r#"<path d="M-9 0L-5 -40H5L9 0Z" fill="{dark}"/>"#);
            for (x, y, r) in [
                (-22, -48, 17),
                (22, -50, 17),
                (-11, -70, 19),
                (13, -72, 18),
                (0, -52, 21),
            ] {
                let _ = write!(
                    out,
                    r#"<circle cx="{x}" cy="{y}" r="{r}" fill="url(#c{color})"/>"#
                );
                for (dx, dy) in [(-6, 4), (2, -9), (7, 1), (-3, -3), (3, 9)] {
                    let _ = write!(
                        out,
                        r#"<circle cx="{}" cy="{}" r="2" fill="{light}"/>"#,
                        x + dx,
                        y + dy
                    );
                }
            }
        }
    }
    out.push_str("</g>");
}

fn gradient(out: &mut String, id: &str, light: &str, dark: &str) {
    let _ = write!(
        out,
        r#"<radialGradient id="{id}" cx=".38" cy=".3" r=".75"><stop offset="0" stop-color="{light}"/><stop offset="1" stop-color="{dark}"/></radialGradient>"#
    );
}

fn defs() -> String {
    let mut s = String::from(
        r##"<defs><linearGradient id="water" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6fd6ee"/><stop offset="1" stop-color="#06314f"/></linearGradient><linearGradient id="sand" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f4ead0"/><stop offset="1" stop-color="#b7a57c"/></linearGradient>"##,
    );
    gradient(&mut s, "rock", "#7d6a78", "#2b2438");
    gradient(&mut s, "bub", "#ffffff", "#56bfe6");
    for (i, (light, dark)) in CORALS.iter().enumerate() {
        gradient(&mut s, &format!("c{i}"), light, dark);
    }
    for (i, (light, dark)) in [
        ("#b8ff8a", "#1f7a35"),
        ("#7dffd0", "#0e7a68"),
        ("#e4ff7a", "#5e8a10"),
    ]
    .iter()
    .enumerate()
    {
        let _ = write!(
            s,
            r#"<linearGradient id="g{i}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{light}"/><stop offset="1" stop-color="{dark}"/></linearGradient>"#
        );
    }
    for (i, f) in FISH.iter().enumerate() {
        gradient(&mut s, &format!("f{i}"), f.light, f.dark);
        let Fish {
            body, fin, marks, ..
        } = f;
        let _ = write!(
            s,
            r##"<clipPath id="k{i}"><path d="{body}"/></clipPath><g id="fish{i}"><path d="M16 0L34 -14Q29 0 34 14ZM-10 -12Q4 -27 13 -9ZM-6 12Q4 24 9 9Z" fill="{fin}"/><path d="{body}" fill="url(#f{i})"/><g clip-path="url(#k{i})">{marks}</g><circle cx="-16" cy="-3" r="4" fill="#fff"/><circle cx="-17" cy="-3" r="2.3" fill="#08121f"/><path d="M-6 2Q4 4 0 10Q-7 8 -6 2Z" fill="{fin}" opacity=".85"/></g>"##
        );
    }
    s.push_str(BUBBLES);
    s.push_str(PLANT);
    for shape in 0..4 {
        for color in 0..CORALS.len() {
            coral(&mut s, shape, color);
        }
    }
    s.push_str(
        r#"<clipPath id="tank"><rect x="30" y="100" width="1740" height="890"/></clipPath></defs>"#,
    );
    s
}

fn css(options: &ArcadeOptions) -> String {
    let speed = options.speed;
    let mut s = options.theme.css();
    s.push_str("text.aqh{font-size:22px;font-weight:700}text.aqs{font-size:13px}text.aql{font-size:13px;fill:#e8f7ff}");
    let _ = write!(
        s,
        ".sway{{animation:sway {:.2}s ease-in-out infinite alternate}}@keyframes sway{{from{{transform:skewX(-6deg)}}to{{transform:skewX(6deg)}}}}.bob{{animation:bob {:.2}s ease-in-out infinite alternate}}@keyframes bob{{to{{transform:translateY(-7px)}}}}.rise{{animation:rise {:.2}s linear infinite}}@keyframes rise{{from{{transform:translateY(0);opacity:0}}8%{{opacity:.85}}to{{transform:translateY(-720px);opacity:0}}}}@media (prefers-reduced-motion:reduce){{*{{animation:none!important}}}}",
        3.6 / speed,
        2.6 / speed,
        9.0 / speed
    );
    s
}

/// Light rays, the surface, the rocks and the sand.
fn tank(rng: &mut Rng) -> String {
    let mut s = String::from(
        r##"<rect x="30" y="100" width="1740" height="890" fill="url(#water)"/><path d="M180 100h60l96 700h-156zM470 100h120l192 700h-312zM900 100h70l112 700h-182zM1250 100h140l224 700h-364zM1560 100h60l96 700h-156z" fill="#e8ffff" opacity=".07"/><path d="M30 100L150 175V800L30 990ZM1770 100L1650 175V800L1770 990Z" fill="#021c30" opacity=".35"/><path d="M30 100H1770L1650 175H150Z" fill="#bff6ff" opacity=".28"/>"##,
    );
    for _ in 0..60 {
        let wave = 10 + rng.below(35);
        let _ = write!(
            s,
            r##"<path d="M{} {}q{wave} {} {} 0" stroke="#fff" stroke-opacity=".{}" stroke-width="2" fill="none"/>"##,
            60 + rng.below(1600),
            105 + rng.below(75),
            if rng.below(2) == 0 { 5 } else { -5 },
            2 * wave,
            15 + rng.below(35)
        );
    }
    // piles of rocks at the back
    for pile in 0..11 {
        let centre = 190 + pile * 142 + rng.below(50);
        for _ in 0..6 {
            let _ = write!(
                s,
                r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="url(#rock)" opacity=".55"/>"#,
                centre + rng.below(120) - 60,
                736 + rng.below(32),
                30 + rng.below(28),
                16 + rng.below(20)
            );
        }
    }
    s.push_str(r#"<path d="M150 800H1650L1770 990H30Z" fill="url(#sand)"/>"#);
    for _ in 0..320 {
        let y = 806 + rng.below(178);
        let inset = 150 - (y - 800) * 120 / 190;
        let _ = write!(
            s,
            r#"<circle cx="{}" cy="{y}" r="{:.1}" fill="{}"/>"#,
            inset + rng.below(1800 - 2 * inset),
            1.0 + rng.below(14) as f64 / 10.0,
            ["#a9907a", "#c9b48a", "#8f7f5e", "#fff8e6"][rng.below(4)]
        );
    }
    s
}

/// How far into the year a week is, from 0 to 1.
fn across(col: usize, cols: usize) -> f64 {
    (col as f64 + 0.5) / cols.max(1) as f64
}

fn title_of(c: &Cell) -> String {
    format!("<title>{} contributions on {}</title>", c.count, c.date)
}

/// Everything standing on the sand, back to front, then the fish.
fn days(s: &Scene, ranks: &Ranks, rng: &mut Rng, speed: f64, animate: bool) -> String {
    let mut floor = String::new();
    let mut fish = Vec::new();
    let mut cells: Vec<&Cell> = s.cells.iter().collect();
    cells.sort_by_key(|c| (c.row, c.col));
    let from = ranks.from(NAMES.len()).unwrap_or(1);

    for c in cells {
        let row = c.row.min(ROWS - 1) as f64;
        let part = across(c.col, s.cols);
        // the floor is wider in front than at the back
        let x = 225.0 - 10.0 * row + part * (1350.0 + 20.0 * row) + rng.below(13) as f64 - 6.0;
        let y = FLOOR.0 + FLOOR.1 * row + rng.below(5) as f64 - 2.0;
        let size = 0.65 + 0.06 * row + rng.below(25) as f64 / 100.0;
        let delay = rng.below(35) as f64 / 10.0 / speed;
        let Some(level) = ranks.level(c.count) else {
            let _ = write!(
                floor,
                r##"<ellipse cx="{x:.0}" cy="{y:.0}" rx="6" ry="2.5" fill="#a8946c" opacity=".7">{}</ellipse>"##,
                title_of(c)
            );
            continue;
        };
        if level == NAMES.len() {
            fish.push((c, part, y, delay));
            continue;
        }
        let (shadow, class, shape) = match level {
            1 => (15.0, "bob", "bubbles".to_owned()),
            2 => (22.0, "sway", "plant".to_owned()),
            _ => (
                29.0,
                "",
                format!("coral{}-{}", rng.below(4), rng.below(CORALS.len())),
            ),
        };
        let _ = write!(
            floor,
            r##"<g transform="translate({x:.0} {y:.0}) scale({size:.2})">{}<ellipse rx="{shadow}" ry="{:.1}" fill="#4a3a20" opacity=".3"/>"##,
            title_of(c),
            shadow * 0.23
        );
        if animate && !class.is_empty() {
            let _ = write!(
                floor,
                r##"<g class="{class}" style="animation-delay:-{delay:.1}s"><use href="#{shape}"/></g></g>"##
            );
        } else {
            let _ = write!(floor, r##"<use href="#{shape}"/></g>"##);
        }
    }

    for (c, part, ground, delay) in fish {
        let height = if ranks.busiest() > from {
            f64::from(c.count.saturating_sub(from)) / f64::from(ranks.busiest() - from)
        } else {
            // every fish had the same number: a school, not one crowded line
            1.0 - c.row as f64 / ROWS as f64
        };
        let x = 225.0 + part * 1350.0;
        let y = DEPTHS.0 - (DEPTHS.0 - DEPTHS.1) * height;
        let drop = ground - y;
        let size = 0.9 + rng.below(21) as f64 / 100.0;
        let kind = rng.below(FISH.len());
        let _ = write!(
            floor,
            r##"<g transform="translate({x:.0} {y:.0})">{}<ellipse cy="{drop:.0}" rx="12" ry="3.5" fill="#4a3a20" opacity=".3"/><path d="M0 16V{drop:.0}" stroke="#e8ffff" stroke-opacity=".14" stroke-dasharray="2 6"/>"##,
            title_of(c)
        );
        if animate {
            // there and back, turning to face the way it swims
            let dur = (7.0 + rng.below(55) as f64 / 10.0) / speed;
            let begin = delay * 3.0;
            let _ = write!(
                floor,
                r##"<g><animateTransform attributeName="transform" type="translate" values="-30 0;30 0;-30 0" keyTimes="0;.5;1" calcMode="spline" keySplines=".4 0 .6 1;.4 0 .6 1" dur="{dur:.1}s" begin="-{begin:.1}s" repeatCount="indefinite"/><g class="bob"><g><animateTransform attributeName="transform" type="scale" calcMode="discrete" values="-{size:.2} {size:.2};{size:.2} {size:.2};{size:.2} {size:.2}" keyTimes="0;.5;1" dur="{dur:.1}s" begin="-{begin:.1}s" repeatCount="indefinite"/><use href="#fish{kind}"/></g></g></g></g>"##
            );
        } else {
            let _ = write!(
                floor,
                r##"<use href="#fish{kind}" transform="scale({size:.2})"/></g>"##
            );
        }
    }
    floor
}

fn months(s: &Scene) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut out = String::new();
    let mut last = ("", -9i64);
    for c in &s.cells {
        let month: usize = c.date[5..7].parse().unwrap_or(1);
        let name = MONTHS[month - 1];
        if name == last.0 || (c.row != 0 && c.col != 0) || c.col as i64 - last.1 < 3 {
            continue;
        }
        let _ = write!(
            out,
            r#"<text class="m aqs" x="{:.0}" y="640" text-anchor="middle">{name}</text>"#,
            (195.0 + across(c.col, s.cols) * 1410.0) * SCALE
        );
        last = (name, c.col as i64);
    }
    out
}

/// What each thing means, with the profile's own numbers.
fn legend(ranks: &Ranks) -> String {
    // the card's text is monospace at 13px
    const CHAR: f64 = 7.8;
    const GAP: f64 = 22.0;
    const NOTE: &str = "Higher fish = more contributions";
    // the width of each icon
    const ICONS: [f64; 4] = [12.0, 22.0, 22.0, 30.0];
    let label = |text: &str| text.len() as f64 * CHAR;
    let texts: Vec<String> = NAMES
        .iter()
        .enumerate()
        .map(|(i, name)| match ranks.from(i + 1) {
            Some(from) => format!("{name} {from}+"),
            None => (*name).to_owned(),
        })
        .collect();
    let width = 24.0
        + label("No activity")
        + texts
            .iter()
            .zip(ICONS)
            .map(|(text, icon)| GAP + icon + 6.0 + label(text))
            .sum::<f64>()
        + GAP
        + label(NOTE);
    let left = (WIDTH - width) / 2.0;
    let mut s = format!(
        r##"<rect x="{:.0}" y="653" width="{:.0}" height="44" rx="22" fill="#161b22"/><ellipse cx="{:.0}" cy="675" rx="9" ry="4" fill="#c2a56f"/><text class="aql" x="{:.0}" y="680">No activity</text>"##,
        left - 24.0,
        width + 48.0,
        left + 9.0,
        left + 24.0
    );
    let mut x = left + 24.0 + label("No activity");
    for (i, (text, icon)) in texts.iter().zip(ICONS).enumerate() {
        x += GAP;
        let centre = x + icon / 2.0;
        let _ = match i {
            0 => write!(
                s,
                r##"<use href="#bubbles" transform="translate({centre:.0} 687) scale(.55)"/>"##
            ),
            1 => write!(
                s,
                r##"<use href="#plant" transform="translate({centre:.0} 687) scale(.32)"/>"##
            ),
            2 => write!(
                s,
                r##"<use href="#coral0-0" transform="translate({centre:.0} 687) scale(.26)"/>"##
            ),
            _ => write!(
                s,
                r##"<use href="#fish0" transform="translate({centre:.0} 675) scale(.5)"/>"##
            ),
        };
        x += icon + 6.0;
        let _ = write!(s, r#"<text class="aql" x="{x:.0}" y="680">{text}</text>"#);
        x += label(text);
    }
    let _ = write!(
        s,
        r#"<text class="aql" x="{:.0}" y="680">{NOTE}</text>"#,
        x + GAP
    );
    s
}

pub fn render(s: &Scene, options: &ArcadeOptions, login: &str, animate: bool) -> String {
    let mut rng = Rng::new(options.seed);
    let speed = options.speed;
    let ranks = Ranks::new(s.cells.iter().map(|c| c.count), &STEPS);
    let active = s.cells.iter().filter(|c| c.count > 0).count();
    let title = format!("{}'s code reef", escape(login));
    let summary = format!("{} contributions · {active} active days", s.total);
    let shown = s.shown_width();
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{shown:.0}" height="{:.0}" viewBox="0 0 {WIDTH:.0} {HEIGHT:.0}" role="img" aria-label="{title}: {summary}"><style>{}</style>{}<rect class="bg" width="{WIDTH:.0}" height="{HEIGHT:.0}" rx="14"/><text class="t aqh" x="20" y="30">{title}</text><text class="m aqs" x="20" y="50">{summary}</text><g transform="scale({SCALE:.5})"><g clip-path="url(#tank)">{}{}"#,
        (HEIGHT * shown / WIDTH).round(),
        css(options),
        defs(),
        tank(&mut rng),
        days(s, &ranks, &mut rng, speed, animate),
    );
    if animate {
        for _ in 0..40 {
            let _ = write!(
                out,
                r##"<circle class="rise" style="animation-delay:-{:.1}s" cx="{}" cy="850" r="{:.1}" fill="#e8ffff" fill-opacity=".25" stroke="#fff"/>"##,
                rng.below(90) as f64 / 10.0 / speed,
                80 + rng.below(1640),
                1.5 + rng.below(30) as f64 / 10.0
            );
        }
    }
    // the glass of the tank
    out.push_str(r##"</g><path d="M30 100L150 175H1650L1770 100M150 175V800M1650 175V800M150 800L30 990M1650 800L1770 990" stroke="#d8fbff" stroke-opacity=".4" stroke-width="2.5" fill="none"/><path d="M55 130L75 145V870L55 905Z" fill="#fff" opacity=".12"/><rect x="30" y="100" width="1740" height="890" fill="none" stroke="#8fe6f0" stroke-width="10" stroke-opacity=".8"/><rect x="36" y="106" width="1728" height="878" fill="none" stroke="#fff" stroke-width="2" stroke-opacity=".7"/><rect x="20" y="993" width="1760" height="20" rx="4" fill="#1a222e"/></g>"##);
    out.push_str(&months(s));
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
