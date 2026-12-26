//! The code forest: the calendar is an isometric field and every active day
//! grows a plant. The more contributions a day has, the taller the plant and the
//! more fruit it carries. The sky is a day sky on a light theme and a night sky
//! on a dark one (`auto` and the GitHub themes follow the viewer's system).
//!
//! The plants are relative to the profile ([`Scale`]): the busiest day of the
//! year is a giant whether it has 20 contributions or 200.
use super::options::ArcadeOptions;
use super::rng::Rng;
use super::scene::{Cell, ROWS, Scene, escape};
use super::theme::{ArcadeTheme, Palette};
use std::fmt::Write;

const WIDTH: f64 = 1100.0;
const HEIGHT: f64 = 640.0;
/// One week to the right, and one weekday to the front.
const COL: (f64, f64) = (17.2, 4.6);
const ROW: (f64, f64) = (-11.0, 19.0);
/// The back left corner of the field, and of its first tile.
const FIELD: (f64, f64) = (147.5, 125.6);
const TILE: (f64, f64) = (150.3, 136.2);
/// How far the field reaches to the front, in weekdays.
const DEPTH: f64 = 7.8;

/// A plant: its name and the radius of its shadow.
struct Plant {
    name: &'static str,
    shadow: f64,
}

/// From the smallest to the biggest.
const PLANTS: [Plant; 6] = [
    Plant {
        name: "Sprout",
        shadow: 5.0,
    },
    Plant {
        name: "Bush",
        shadow: 7.0,
    },
    Plant {
        name: "Pine",
        shadow: 9.0,
    },
    Plant {
        name: "Fruit tree",
        shadow: 11.0,
    },
    Plant {
        name: "Big tree",
        shadow: 14.0,
    },
    Plant {
        name: "Giant",
        shadow: 17.0,
    },
];

/// The share of the active days, in percent, below each step to a bigger plant.
const STEPS: [usize; 5] = [30, 55, 75, 90, 97];

/// Which plant a day gets, judged against the other days of the same profile.
struct Scale {
    cuts: [u32; 5],
    busiest: u32,
}

impl Scale {
    fn new(counts: impl Iterator<Item = u32>) -> Self {
        let mut active: Vec<u32> = counts.filter(|&c| c > 0).collect();
        active.sort_unstable();
        // percentiles, so one huge day does not turn all the others into sprouts
        // the biggest count among the days below the step
        let at = |p: usize| {
            let below = (active.len() * p / 100).saturating_sub(1);
            active.get(below).copied().unwrap_or(0)
        };
        Scale {
            cuts: STEPS.map(at),
            busiest: active.last().copied().unwrap_or(0),
        }
    }

    /// The plant of a day, counted from 1; `None` for a day without contributions.
    /// The busiest day gets the biggest one. A day never gets a plant bigger than
    /// its count, so a year of one or two contributions a day grows no trees.
    fn plant(&self, count: u32) -> Option<usize> {
        if count == 0 {
            return None;
        }
        let by_share = if count >= self.busiest {
            PLANTS.len()
        } else {
            1 + self.cuts.iter().filter(|&&cut| count > cut).count()
        };
        Some(by_share.min(count as usize))
    }

    /// Giants also differ among themselves: up to a quarter taller, at the busiest day.
    fn height(&self, count: u32) -> f64 {
        let from = self.cuts[4];
        if self.plant(count) != Some(PLANTS.len()) || self.busiest <= from {
            return 1.0;
        }
        1.0 + 0.25 * f64::from(count.saturating_sub(from)) / f64::from(self.busiest - from)
    }

    /// The fewest contributions that grow this plant, if any count does.
    fn from(&self, kind: usize) -> Option<u32> {
        (1..=self.busiest).find(|&count| self.plant(count) == Some(kind))
    }
}

fn trunk(out: &mut String, w: f64, h: f64) {
    let _ = write!(
        out,
        r#"<path d="M{:.1} 0L{:.1} -{h}H{:.1}L{:.1} 0Z" fill="url(#trunk)"/>"#,
        -w,
        -w * 0.7,
        w * 0.7,
        w
    );
}

fn circles(out: &mut String, fill: &str, list: &[(f64, f64, f64)]) {
    let _ = write!(out, r#"<g fill="url(#{fill})">"#);
    for (x, y, r) in list {
        let _ = write!(out, r#"<circle cx="{x}" cy="{y}" r="{r}"/>"#);
    }
    out.push_str("</g>");
}

fn apples(out: &mut String, at: &[(f64, f64)], r: f64) {
    let list: Vec<_> = at.iter().map(|&(x, y)| (x, y, r)).collect();
    circles(out, "apple", &list);
}

/// The plants, drawn once and reused for every day.
fn plants() -> String {
    let mut s = String::from(
        r##"<g id="p1"><path d="M0 0V-7" stroke="#6da83a" stroke-width="1.8"/><ellipse cx="-3.5" cy="-8" rx="4" ry="2.4" transform="rotate(30 -3.5 -8)" fill="url(#bush)"/><ellipse cx="3.5" cy="-10" rx="4" ry="2.4" transform="rotate(-30 3.5 -10)" fill="url(#bush)"/></g>"##,
    );
    s.push_str(r#"<g id="p2">"#);
    circles(
        &mut s,
        "bush",
        &[
            (-4.5, -5.0, 5.5),
            (4.5, -5.0, 5.5),
            (0.0, -10.0, 6.5),
            (0.0, -4.0, 5.5),
        ],
    );
    s.push_str(r##"</g><g id="p3"><rect x="-2" y="-8" width="4" height="8" fill="url(#trunk)"/><path d="M0 -21L10 -6Q0 -1 -10 -6Z" fill="url(#pine)"/><path d="M0 -27L8.5 -13Q0 -8 -8.5 -13Z" fill="url(#pine)"/><path d="M0 -34L6.5 -20Q0 -15 -6.5 -20Z" fill="url(#pine)"/></g>"##);

    s.push_str(r#"<g id="p4">"#);
    trunk(&mut s, 2.5, 18.0);
    circles(
        &mut s,
        "leaf",
        &[
            (-7.0, -21.0, 8.0),
            (7.0, -22.0, 8.0),
            (0.0, -30.0, 10.0),
            (0.0, -21.0, 9.0),
        ],
    );
    apples(&mut s, &[(-6.0, -23.0), (5.0, -31.0), (6.0, -19.0)], 2.6);

    s.push_str(r#"</g><g id="p5">"#);
    trunk(&mut s, 3.2, 24.0);
    circles(
        &mut s,
        "leaf",
        &[
            (-10.0, -27.0, 10.0),
            (10.0, -28.0, 10.0),
            (-5.0, -38.0, 10.0),
            (6.0, -39.0, 10.0),
            (0.0, -28.0, 12.0),
            (0.0, -45.0, 9.0),
        ],
    );
    apples(
        &mut s,
        &[
            (-13.0, -27.0),
            (-6.0, -40.0),
            (2.0, -49.0),
            (9.0, -39.0),
            (13.0, -27.0),
            (-3.0, -29.0),
            (5.0, -22.0),
        ],
        2.8,
    );

    s.push_str(r#"</g><g id="p6">"#);
    trunk(&mut s, 4.2, 30.0);
    circles(
        &mut s,
        "leaf",
        &[
            (-14.0, -32.0, 11.0),
            (14.0, -33.0, 11.0),
            (-9.0, -44.0, 12.0),
            (10.0, -45.0, 12.0),
            (0.0, -33.0, 14.0),
            (-1.0, -55.0, 12.0),
            (0.0, -63.0, 7.0),
        ],
    );
    apples(
        &mut s,
        &[
            (-19.0, -32.0),
            (-12.0, -45.0),
            (-6.0, -57.0),
            (1.0, -66.0),
            (6.0, -54.0),
            (14.0, -46.0),
            (19.0, -32.0),
            (9.0, -34.0),
            (-9.0, -30.0),
            (0.0, -42.0),
            (-2.0, -25.0),
            (7.0, -24.0),
            (-14.0, -37.0),
        ],
        3.0,
    );
    s.push_str("</g>");
    s
}

fn is_dark(palette: &Palette) -> bool {
    let channel = |at: usize| {
        u32::from_str_radix(palette.bg.get(at..at + 2).unwrap_or("ff"), 16).unwrap_or(255)
    };
    channel(1) * 299 + channel(3) * 587 + channel(5) * 114 < 128_000
}

const NIGHT: [&str; 11] = [
    "#sky-top{stop-color:#070d26}",
    "#sky-low{stop-color:#2a3b6b}",
    "#sun{display:none}",
    "#moon{display:inline}",
    "#stars{display:inline}",
    "#land{filter:brightness(.68) saturate(.85)}",
    "text.fm{fill:#fff}",
    ".cl{opacity:.18}",
    "text.f1{fill:#f2f6ff}",
    "text.f2{fill:#b8c6e8}",
    ".bird{stroke:#9fb0d8}",
];

fn css(theme: &ArcadeTheme, speed: f64) -> String {
    let mut s = theme.css();
    s.push_str(
        "#sky-top{stop-color:#86c8ee}#sky-low{stop-color:#eef8e8}#moon,#stars{display:none}",
    );
    s.push_str("text.f1{font-size:24px;font-weight:700;fill:#123b2a}text.f2{font-size:14px;fill:#2b5b47}text.fm{font-size:12px;font-weight:600;fill:#23412f}");
    let _ = write!(
        s,
        ".grow{{animation:grow .9s cubic-bezier(.3,1.5,.5,1) backwards}}@keyframes grow{{from{{transform:scale(0)}}}}.sway{{animation:sway {:.2}s ease-in-out infinite alternate}}@keyframes sway{{from{{transform:skewX(-2.5deg)}}to{{transform:skewX(2.5deg)}}}}.wing{{transform-box:fill-box;transform-origin:center;animation:wing {:.2}s ease-in-out infinite alternate}}@keyframes wing{{to{{transform:scaleY(-.5)}}}}@media (prefers-reduced-motion:reduce){{*{{animation:none!important}}}}",
        3.0 / speed,
        0.6 / speed
    );
    let night = NIGHT.concat();
    if is_dark(&theme.palette) {
        s.push_str(&night);
    } else if theme.dark.as_ref().is_some_and(is_dark) {
        let _ = write!(s, "@media (prefers-color-scheme:dark){{{night}}}");
    }
    s
}

/// The longest run of days with contributions.
fn longest_streak(cells: &[Cell]) -> usize {
    let mut best = 0;
    let mut run = 0;
    for cell in cells {
        run = if cell.count > 0 { run + 1 } else { 0 };
        best = best.max(run);
    }
    best
}

fn sky(rng: &mut Rng) -> String {
    let mut s = String::from(r##"<g id="stars" fill="#fff">"##);
    for _ in 0..80 {
        let _ = write!(
            s,
            r#"<circle cx="{}" cy="{}" r="{:.1}" opacity="{:.2}"/>"#,
            20 + rng.below(1060),
            10 + rng.below(200),
            0.7 + rng.below(11) as f64 / 10.0,
            0.35 + rng.below(60) as f64 / 100.0
        );
    }
    s.push_str(r##"</g><g id="sun" transform="translate(1010 70)"><circle r="44" fill="#ffe58a" opacity=".45"/><circle r="28" fill="#ffd84d"/></g><g id="moon" transform="translate(1010 70)"><circle r="42" fill="#dfe8ff" opacity=".14"/><circle r="25" fill="#eef2ff"/><circle cx="-8" cy="-6" r="5" fill="#cfd8ee"/><circle cx="7" cy="8" r="6.5" fill="#cfd8ee"/><circle cx="10" cy="-10" r="3" fill="#cfd8ee"/></g>"##);
    for (x, y, scale) in [(520, 60, 1.0), (780, 120, 0.7)] {
        let _ = write!(
            s,
            r##"<g transform="translate({x} {y}) scale({scale})" class="cl" fill="#fff" opacity=".85"><ellipse rx="44" ry="15"/><circle cx="-12" cy="-10" r="17"/><circle cx="16" cy="-8" r="13"/></g>"##
        );
    }
    s
}

/// The slab of earth the forest stands on, `cols` weeks wide.
fn field(cols: usize) -> String {
    let w = (COL.0 * cols as f64, COL.1 * cols as f64);
    let d = (ROW.0 * DEPTH, ROW.1 * DEPTH);
    let back_left = FIELD;
    let back_right = (FIELD.0 + w.0, FIELD.1 + w.1);
    let front_left = (FIELD.0 + d.0, FIELD.1 + d.1);
    let front_right = (back_right.0 + d.0, back_right.1 + d.1);
    let side = |a: (f64, f64), b: (f64, f64), top: f64, deep: f64, fill: &str| {
        format!(
            r#"<path d="M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z" fill="{fill}"/>"#,
            a.0,
            a.1 + top,
            b.0,
            b.1 + top,
            b.0,
            b.1 + top + deep,
            a.0,
            a.1 + top + deep
        )
    };
    let mut s = format!(
        r##"<path d="M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z" fill="#000" opacity=".12"/>"##,
        front_left.0,
        front_left.1 + 34.0,
        front_right.0,
        front_right.1 + 34.0,
        front_right.0,
        front_right.1 + 48.0,
        front_left.0,
        front_left.1 + 48.0
    );
    s.push_str(&side(front_left, front_right, 0.0, 30.0, "#8a5a36"));
    s.push_str(&side(front_left, front_right, 0.0, 7.0, "#5b9e45"));
    s.push_str(&side(back_right, front_right, 0.0, 30.0, "#6d452a"));
    s.push_str(&side(back_right, front_right, 0.0, 7.0, "#47823a"));
    let _ = write!(
        s,
        r##"<path d="M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z" fill="#7fbf5f"/>"##,
        back_left.0,
        back_left.1,
        back_right.0,
        back_right.1,
        front_right.0,
        front_right.1,
        front_left.0,
        front_left.1
    );
    s
}

fn months(cells: &[Cell]) -> String {
    const NAMES: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut s = String::new();
    let mut last = ("", -9i64);
    for c in cells {
        let month: usize = c.date[5..7].parse().unwrap_or(1);
        let name = NAMES[month - 1];
        if name == last.0 || (c.row != 0 && c.col != 0) || c.col as i64 - last.1 < 3 {
            continue;
        }
        let _ = write!(
            s,
            r#"<text class="fm" x="{:.0}" y="{:.0}">{name}</text>"#,
            103.0 + c.col as f64 * COL.0,
            335.0 + c.col as f64 * COL.1
        );
        last = (name, c.col as i64);
    }
    s
}

fn birds(speed: f64) -> String {
    let mut s = String::from(r#"<g class="actor">"#);
    for (y, size, dur, begin) in [
        (95, 1.0, 32.0, 29.3),
        (112, 0.85, 27.0, 4.0),
        (88, 1.0, 29.0, 9.5),
        (135, 0.75, 34.0, 15.0),
        (104, 0.9, 30.0, 20.0),
        (78, 0.8, 36.0, 26.0),
    ] {
        let _ = write!(
            s,
            r##"<g><animateTransform attributeName="transform" type="translate" from="-40 {y}" to="1140 {}" dur="{:.2}s" begin="-{:.2}s" repeatCount="indefinite"/><g transform="scale({size})"><path class="wing bird" d="M-11 -5Q-5 -8 0 0Q5 -8 11 -5" fill="none" stroke="#24475a" stroke-width="2.4" stroke-linecap="round"/></g></g>"##,
            y - 30,
            dur / speed,
            begin / speed
        );
    }
    s.push_str("</g>");
    s
}

/// What each plant means, in the colors of the theme: a centred row of icons
/// and labels, spaced by the length of each label.
fn legend(scale: &Scale) -> String {
    // the card's text is monospace at 13px
    const CHAR: f64 = 7.8;
    const GAP: f64 = 18.0;
    // half the width of each icon, and its scale
    const ICONS: [(f64, f64); 6] = [
        (8.0, 1.0),
        (10.0, 1.0),
        (10.0, 1.0),
        (12.0, 0.8),
        (12.0, 0.55),
        (14.0, 0.55),
    ];
    let label = |text: &str| text.len() as f64 * CHAR;
    let texts: Vec<String> = PLANTS
        .iter()
        .enumerate()
        .map(|(i, p)| match scale.from(i + 1) {
            Some(from) => format!("{} {from}+", p.name),
            None => p.name.to_owned(),
        })
        .collect();
    let width = 28.0
        + 6.0
        + label("No activity")
        + texts
            .iter()
            .zip(ICONS)
            .map(|(text, (half, _))| GAP + 2.0 * half + 5.0 + label(text))
            .sum::<f64>();
    let left = (WIDTH - width) / 2.0;
    let mut s = format!(
        r##"<rect class="bg" x="{:.0}" y="588" width="{:.0}" height="44" rx="22" opacity=".9"/><path d="M{left:.0} 612l14 -6l12 6l-14 6z" fill="#b99a6b"/><text class="t" x="{:.0}" y="615">No activity</text>"##,
        left - 22.0,
        width + 44.0,
        left + 34.0
    );
    let mut x = left + 34.0 + label("No activity");
    for (i, (text, (half, size))) in texts.iter().zip(ICONS).enumerate() {
        x += GAP;
        let _ = write!(
            s,
            r##"<use href="#p{}" transform="translate({:.0} 624) scale({size})"/><text class="t" x="{:.0}" y="615">{text}</text>"##,
            i + 1,
            x + half,
            x + 2.0 * half + 5.0
        );
        x += 2.0 * half + 5.0 + label(text);
    }
    s
}

pub fn render(s: &Scene, options: &ArcadeOptions, login: &str, animate: bool) -> String {
    let mut rng = Rng::new(options.seed);
    let speed = options.speed;
    let active = s.cells.iter().filter(|c| c.count > 0).count();
    let title = format!("{}'s code forest", escape(login));
    let summary = format!(
        "{} contributions · {active} active days · longest streak {} days",
        s.total,
        longest_streak(&s.cells)
    );
    let shown = s.shown_width();
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{shown:.0}" height="{:.0}" viewBox="0 0 {WIDTH:.0} {HEIGHT:.0}" role="img" aria-label="{title}: {summary}"><style>{}</style><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop id="sky-top" offset="0"/><stop id="sky-low" offset="1"/></linearGradient><radialGradient id="bush" cx=".35" cy=".3" r=".75"><stop offset="0" stop-color="#c4f27a"/><stop offset="1" stop-color="#3f8f2f"/></radialGradient><radialGradient id="leaf" cx=".35" cy=".3" r=".75"><stop offset="0" stop-color="#8fe47a"/><stop offset="1" stop-color="#176b32"/></radialGradient><radialGradient id="apple" cx=".35" cy=".3" r=".75"><stop offset="0" stop-color="#ff9a8a"/><stop offset="1" stop-color="#b51f2e"/></radialGradient><linearGradient id="pine" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#58c97a"/><stop offset=".45" stop-color="#259455"/><stop offset="1" stop-color="#0d4a2c"/></linearGradient><linearGradient id="trunk" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#c99560"/><stop offset=".45" stop-color="#96663c"/><stop offset="1" stop-color="#5a3a20"/></linearGradient>{}</defs><clipPath id="frame"><rect width="{WIDTH:.0}" height="{HEIGHT:.0}" rx="18"/></clipPath><g clip-path="url(#frame)"><rect width="{WIDTH:.0}" height="{HEIGHT:.0}" fill="url(#sky)"/>{}<text class="f1" x="34" y="46">{title}</text><text class="f2" x="34" y="70">{summary}</text><g id="land">{}"##,
        (HEIGHT * shown / WIDTH).round(),
        css(options.theme, speed),
        plants(),
        sky(&mut rng),
        field(s.cols),
    );

    // back to front, so a tree covers the ones behind it
    let ground = |c: &Cell| {
        let (col, row) = (c.col as f64, c.row.min(ROWS - 1) as f64);
        (
            TILE.0 + col * COL.0 + row * ROW.0,
            TILE.1 + col * COL.1 + row * ROW.1,
        )
    };
    let mut order: Vec<&Cell> = s.cells.iter().collect();
    order.sort_by(|a, b| ground(a).1.total_cmp(&ground(b).1));

    for c in &order {
        let (x, y) = ground(c);
        let tones: &[&str] = if c.count == 0 {
            &["#b99a6b", "#b99a6b", "#8fbf5a"]
        } else {
            &["#63a84a", "#78b552", "#529b43"]
        };
        let _ = write!(
            out,
            r#"<path d="M{x:.1} {y:.1}l15.5 4.1l-9.9 17.1l-15.5 -4.1z" fill="{}"/>"#,
            tones[rng.below(tones.len())]
        );
    }
    out.push_str(&months(&s.cells));

    let scale = Scale::new(s.cells.iter().map(|c| c.count));
    for c in &order {
        let (x, y) = ground(c);
        let size = 0.9 + rng.below(21) as f64 / 100.0;
        let Some(kind) = scale.plant(c.count) else {
            continue;
        };
        let shadow = PLANTS[kind - 1].shadow;
        let _ = write!(
            out,
            r##"<g transform="translate({:.1} {:.1})"><title>{} contributions on {}</title><ellipse cx="6" cy="1" rx="{shadow}" ry="{:.1}" fill="#123b12" opacity=".28"/>"##,
            x + 2.2,
            y + 11.6,
            c.count,
            c.date,
            shadow / 3.0
        );
        let tree = format!(
            r##"<use href="#p{kind}" transform="scale({:.2})"/>"##,
            size * scale.height(c.count)
        );
        if animate {
            let delay = (0.2 + c.col as f64 * 0.06) / speed;
            let _ = write!(
                out,
                r#"<g class="grow" style="animation-delay:{delay:.2}s"><g class="sway" style="animation-delay:-{:.2}s">{tree}</g></g></g>"#,
                (c.col + c.row) as f64 * 0.17 % 6.0 / speed
            );
        } else {
            out.push_str(&tree);
            out.push_str("</g>");
        }
    }
    out.push_str("</g>");
    if animate {
        out.push_str(&birds(speed));
    }
    out.push_str(&legend(&scale));
    out.push_str("</g>");
    if !options.hide_border {
        let _ = write!(
            out,
            r#"<rect x=".5" y=".5" width="{:.0}" height="{:.0}" rx="18" fill="none" style="stroke:var(--muted);stroke-opacity:.35"/>"#,
            WIDTH - 1.0,
            HEIGHT - 1.0
        );
    }
    out.push_str("</svg>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_busiest_day_is_a_giant_whatever_its_count() {
        for busiest in [6, 20, 200] {
            let scale = Scale::new((1..=busiest).chain([0, 0]));
            assert_eq!(scale.plant(busiest), Some(6), "{busiest}");
            assert_eq!(scale.plant(1), Some(1), "{busiest}");
            assert_eq!(scale.plant(0), None);
        }
    }

    #[test]
    fn a_quiet_year_grows_no_giant() {
        let scale = Scale::new([1, 1, 1, 2].into_iter());
        assert_eq!(scale.plant(2), Some(2));
        assert_eq!(scale.plant(1), Some(1));
        assert_eq!(scale.from(3), None);
    }

    #[test]
    fn one_huge_day_does_not_shrink_the_others() {
        let scale = Scale::new((1..=100).map(|i| i % 10 + 1).chain([500]));
        assert!(scale.plant(10) >= Some(5));
        assert!(scale.height(500) > scale.height(10));
    }
}
