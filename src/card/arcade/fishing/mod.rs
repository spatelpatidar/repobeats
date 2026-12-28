//! Every active day is a fish, as big and as bright as its colour level, swimming
//! where the day sits in the calendar. A fisherman on a ship looks into the water
//! with binoculars and sails to the spot with the most and biggest fish. The ship
//! drops anchor, takes a few of the biggest with its line, weighs anchor and moves
//! on to the next best spot. Days without contributions are plankton. When every
//! fish is caught the sea fills up again.
mod fish;

use self::fish::{fish, size};
use super::options::ArcadeOptions;
use super::rng::Rng;
use super::scene::{Scene, Track, xy};
use std::fmt::Write;

const SURFACE: f64 = 126.0; // y of the water line
const BOTTOM: f64 = 312.0;
const ROD: (f64, f64) = (40.0, -24.0); // where the line leaves the ship
const SAIL: f64 = 380.0; // pixels per second at speed 1
const DOWN: f64 = 800.0;
const UP: f64 = 1000.0;
const SPOT: usize = 4; // weeks in one fishing spot
const HAUL: usize = 6; // most fish taken before the boat moves on
const LOOK: f64 = 0.35; // seconds looking each way through the binoculars
const HALF: f64 = 38.0; // half the length of the ship
const CHAIN: f64 = -30.0; // where the anchor chain leaves the ship
const SEABED: f64 = BOTTOM - SURFACE - 12.0; // how deep the anchor goes
const ANCHOR: f64 = 0.3; // seconds to drop or weigh the anchor
const SWELL: f64 = 96.0; // length of the wave the ship rides
const SWELL_TIME: f64 = 3.2; // about how long one such wave takes to pass

pub fn render(s: &Scene, options: &ArcadeOptions) -> String {
    let mut rng = Rng::new(options.seed);
    let pace = options.speed;

    let order = order(s, &mut rng);

    let sea_left = s.pos(-1.6, 0.0).0;
    let sea_right = s.pos(s.cols as f64 + 0.6, 0.0).0;
    let home = sea_left + HALF;

    let (rx, ry) = ROD;
    let mut ship = Track::new(xy((home, SURFACE)));
    // the end of the fishing line, and the hook hanging on it
    let mut lean = Track::new(format!("{rx:.1}"));
    let mut cable = Track::new("0");
    let mut hook = Track::new(format!("{rx:.1},0"));
    let mut chain = Track::new("0");
    let mut anchor = Track::new(format!("{CHAIN:.1},0"));
    let mut loads: Vec<Track> = (0..6).map(|_| Track::new("0")).collect();
    // binoculars to the left and to the right
    let mut looks = [Track::new("0"), Track::new("0")];
    let mut spot = None;
    let mut caught = vec![0.0; s.cells.len()];
    let mut t = 0.8 / pace;
    let mut here = home;
    let mut route = vec![(0.0, home)];

    // moves the anchor between the hull and the seabed
    let mut drop_anchor = |t: &mut f64, from: f64, to: f64| {
        chain.at(*t, format!("{from:.1}"));
        anchor.at(*t, format!("{CHAIN:.1},{from:.1}"));
        *t += ANCHOR / pace;
        chain.at(*t, format!("{to:.1}"));
        anchor.at(*t, format!("{CHAIN:.1},{to:.1}"));
    };

    for &i in &order {
        let c = &s.cells[i];
        let (fx, fy) = s.pos(c.col as f64, c.row as f64);
        let depth = fy - SURFACE;
        let next = c.col / SPOT;
        if spot != Some(next) {
            if spot.is_some() {
                drop_anchor(&mut t, SEABED, 0.0);
            }
            spot = Some(next);
            // the rod hangs over the middle of the spot
            let middle = s.pos((next * SPOT) as f64 + (SPOT - 1) as f64 / 2.0, 0.0).0;
            let to = (middle - rx).min(sea_right - HALF).max(sea_left + HALF);
            ship.at(t, ship.last());
            route.push((t, here));
            // look the wrong way first, then the way the fish are
            let right = usize::from(to >= here);
            for side in [1 - right, right] {
                looks[side].at(t, "0");
                looks[side].at(t, "1");
                t += LOOK / pace;
                looks[side].at(t, "1");
                looks[side].at(t, "0");
            }
            ship.at(t, ship.last());
            route.push((t, here));
            t += ((to - here).abs() / SAIL + 0.03) / pace;
            ship.at(t, xy((to, SURFACE)));
            route.push((t, to));
            here = to;
            drop_anchor(&mut t, 0.0, SEABED);
        }
        // the ship stays at anchor, the line reaches out to the fish
        let reach = fx - here;
        lean.at(t, lean.last());
        cable.at(t, cable.last());
        hook.at(t, hook.last());
        t += (0.08 + depth / DOWN) / pace;
        lean.at(t, format!("{reach:.1}"));
        cable.at(t, format!("{depth:.1}"));
        hook.at(t, format!("{reach:.1},{depth:.1}"));
        // the fish bites and is pulled up with the hook
        caught[i] = t;
        loads[c.level].at(t, "0");
        loads[c.level].at(t, "1");
        t += 0.06 / pace;
        lean.at(t, lean.last());
        cable.at(t, cable.last());
        hook.at(t, hook.last());
        t += (0.08 + depth / UP) / pace;
        lean.at(t, format!("{rx:.1}"));
        cable.at(t, "0");
        hook.at(t, format!("{rx:.1},0"));
        loads[c.level].at(t, "1");
        loads[c.level].at(t, "0");
    }
    if spot.is_some() {
        drop_anchor(&mut t, SEABED, 0.0);
    }
    ship.at(t, ship.last());
    route.push((t, here));
    // with nothing to catch the ship just sails across the sea and back
    if order.is_empty() {
        t = 6.0 / pace;
        ship.at(t, xy((sea_right - HALF, SURFACE)));
        route.push((t, sea_right - HALF));
    }
    t += 1.2 / pace;
    ship.at(t, xy((home, SURFACE)));
    route.push((t, home));

    let end = t;
    // to the precision it is written with, so ship and wave stay in step
    let dur = ((end + 4.0) * 100.0).round() / 100.0;
    // a whole number of waves in one loop
    let period = dur / (dur / SWELL_TIME).round();
    let (sea, school) = sea_and_fish(s, &mut rng, &caught, end, dur, period);
    let float = Float::new(&route, period, dur);

    let mut hooked = String::new();
    for (level, track) in loads.iter().enumerate().skip(1) {
        let _ = write!(
            hooked,
            r#"<g opacity="0" transform="translate(0,{:.1}) rotate(-90)">{}{}</g>"#,
            6.0 * size(level),
            fish(level),
            track.attr("opacity", dur, true)
        );
    }
    let _ = write!(
        hooked,
        r##"<path d="M0,-3V3Q0,6 -3,5" fill="none" style="stroke:var(--hero)" stroke-width="1.6" stroke-linecap="round"/>"##
    );
    let fisherman = fisherman(&looks, dur);
    let body = format!(
        r##"<g><g><line x1="{CHAIN}" y1="-6" x2="{CHAIN}" y2="0" style="stroke:var(--muted)" stroke-width="1.6" stroke-dasharray="3 2">{}{}{}</line><g><g fill="none" style="stroke:var(--muted)" stroke-width="2.2" stroke-linecap="round"><circle cy="-2" r="2.4"/><path d="M0,0V11M-4,3H4M-8,6Q-6,12 0,12Q6,12 8,6"/></g>{}</g><g>{}<g>{}{fisherman}<path d="M26,-9L{rx},{ry}" style="stroke:var(--muted)" stroke-width="2.2" stroke-linecap="round"/>{}</g></g><line x1="{rx}" y1="{ry}" x2="{rx}" y2="0" style="stroke:var(--text)" stroke-width="1">{}{}{}{}</line><g>{hooked}{}</g></g>{}</g>"##,
        chain.attr("y2", dur, false),
        float.chain.0.attr("x1", dur, false),
        float.chain.1.attr("y1", dur, false),
        anchor.translate(dur),
        float.bob.translate(dur),
        hull(),
        float.tilt.tilt(dur),
        float.rod.0.attr("x1", dur, false),
        float.rod.1.attr("y1", dur, false),
        lean.attr("x2", dur, false),
        cable.attr("y2", dur, false),
        hook.translate(dur),
        ship.translate(dur),
    );

    s.page(
        "every active day is a fish, the ship catches them all and the sea fills up again",
        &format!("{sea}{school}"),
        &body,
    )
}

/// The height of the wave at `x` after `t` seconds, down being positive.
fn swell(x: f64, t: f64, period: f64) -> f64 {
    let a = std::f64::consts::TAU * (x / SWELL - t / period);
    3.5 * a.sin() + 1.5 * (2.0 * a + 1.3).sin()
}

/// How the wave moves the ship over one loop.
struct Float {
    bob: Track,
    tilt: Track,
    /// x and y of the tip of the rod, where the fishing line starts
    rod: (Track, Track),
    /// x and y of the point where the anchor chain leaves the hull
    chain: (Track, Track),
}

impl Float {
    /// `route` holds the time and x of the ship at every turn of its journey.
    fn new(route: &[(f64, f64)], period: f64, dur: f64) -> Self {
        let mut leg = 0;
        let mut frame = |t: f64| {
            while leg + 1 < route.len() && route[leg + 1].0 <= t {
                leg += 1;
            }
            let (t0, x0) = route[leg];
            let x = route.get(leg + 1).map_or(x0, |&(t1, x1)| {
                x0 + (x1 - x0) * ((t - t0) / (t1 - t0)).clamp(0.0, 1.0)
            });
            let y = swell(x, t, period);
            let slope = swell(x + 30.0, t, period) - swell(x - 30.0, t, period);
            let angle = (slope / 60.0).atan();
            // a point of the ship after it has tilted and risen
            let moved = |(px, py): (f64, f64)| {
                (
                    px * angle.cos() - py * angle.sin(),
                    px * angle.sin() + py * angle.cos() + y,
                )
            };
            (y, angle.to_degrees(), moved(ROD), moved((CHAIN, -6.0)))
        };
        let number = |v: f64| format!("{v:.1}");

        let (y, angle, rod, chain) = frame(0.0);
        let mut float = Float {
            bob: Track::new(xy((0.0, y))),
            tilt: Track::new(number(angle)),
            rod: (Track::new(number(rod.0)), Track::new(number(rod.1))),
            chain: (Track::new(number(chain.0)), Track::new(number(chain.1))),
        };
        // eight points to a wave are enough for a smooth ride
        let steps = (dur / period).round() as usize * 8;
        for k in 1..=steps {
            let t = dur * k as f64 / steps as f64;
            let (y, angle, rod, chain) = frame(t);
            float.bob.at(t, xy((0.0, y)));
            float.tilt.at(t, number(angle));
            float.rod.0.at(t, number(rod.0));
            float.rod.1.at(t, number(rod.1));
            float.chain.0.at(t, number(chain.0));
            float.chain.1.at(t, number(chain.1));
        }
        float
    }
}

/// The ship: hull, bridge, funnel and mast, centred on the water line.
fn hull() -> &'static str {
    r##"<line x1="-20" y1="-9" x2="-20" y2="-42" style="stroke:var(--muted)" stroke-width="1.5"/><path d="M-20,-42L-31,-38L-20,-34Z" style="fill:var(--accent)"/><path d="M-14,-9V-24H14V-9Z" style="fill:var(--text)"/><path d="M-10,-20h5v5h-5zM-2,-20h5v5h-5zM6,-20h5v5h-5z" fill="#38bdf8"/><path d="M15,-9V-22H23V-9Z" fill="#dc2626"/><path d="M15,-22H23V-19H15Z" fill="#111827"/><path d="M-38,-9H38L29,6H-31Z" fill="#475569"/><path d="M-33,0H33L29,6H-31Z" fill="#b91c1c"/>"##
}

/// The fisherman on deck. `looks` show him with binoculars to the left or right.
fn fisherman(looks: &[Track; 2], dur: f64) -> String {
    let mut out = String::from(
        r##"<g transform="translate(-1,-24)"><path d="M-4,0L-3,-8Q0,-11 3,-8L4,0Z" fill="#f5b301"/><circle cy="-13" r="3.4" fill="#f1c27d"/><path d="M-5,-15H5M-3,-15Q0,-21 3,-15Z" fill="#c2410c" stroke="#c2410c" stroke-width="1.2"/>"##,
    );
    for (track, way) in looks.iter().zip([-1, 1]) {
        let _ = write!(
            out,
            r##"<g class="binoculars" opacity="0" transform="scale({way},1) rotate(38 0 -13)"><path d="M1,-7L4,-12" stroke="#f5b301" stroke-width="2.4" stroke-linecap="round"/><path d="M2,-15H10V-11H2Z" fill="#94a3b8"/><circle cx="11" cy="-13" r="2.6" fill="#bae6fd" stroke="#475569"/><path d="M15,-13L84,-28M15,-13H96M15,-13L84,2" fill="none" style="stroke:var(--accent)" stroke-width="1" stroke-dasharray="3 3"/>{}</g>"##,
            track.attr("opacity", dur, true)
        );
    }
    out + "</g>"
}

/// The days in the order they are caught. The boat always goes to the richest
/// spot other than the one it is leaving, where a big fish counts for much more
/// than a small one.
fn order(s: &Scene, rng: &mut Rng) -> Vec<usize> {
    let mut spots: Vec<Vec<usize>> = vec![Vec::new(); s.cols.div_ceil(SPOT)];
    for (i, c) in s.cells.iter().enumerate() {
        if c.level > 0 {
            spots[c.col / SPOT].push(i);
        }
    }
    for spot in &mut spots {
        rng.shuffle(spot);
        spot.sort_by_key(|&i| s.cells[i].level); // the biggest is popped first
    }

    let mut order = Vec::new();
    let mut here = usize::MAX;
    loop {
        let worth = |n: usize| -> usize { spots[n].iter().map(|&i| s.cells[i].level.pow(2)).sum() };
        let full = || (0..spots.len()).filter(|&n| !spots[n].is_empty());
        let Some(next) = full()
            .filter(|&n| n != here)
            .max_by_key(|&n| worth(n))
            .or_else(|| full().next())
        else {
            break;
        };
        for _ in 0..HAUL {
            order.extend(spots[next].pop());
        }
        here = next;
    }
    order
}

/// The water with its waves, and a fish (or a speck of plankton) for every day.
fn sea_and_fish(
    s: &Scene,
    rng: &mut Rng,
    caught: &[f64],
    end: f64,
    dur: f64,
    period: f64,
) -> (String, String) {
    let (left, right) = (s.pos(-1.6, 0.0).0, s.pos(s.cols as f64 + 0.6, 0.0).0);
    let mut sea = format!(
        r##"<defs><linearGradient id="sea" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2f8cff" stop-opacity=".30"/><stop offset="1" stop-color="#0b3a7a" stop-opacity=".48"/></linearGradient><clipPath id="sea-clip"><rect x="{left:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8"/></clipPath></defs>"##,
        SURFACE - 12.0,
        right - left,
        BOTTOM - SURFACE + 12.0,
    );

    // a line across the sea, one wave longer on each side so it can slide
    let line = |length: f64, height: &dyn Fn(f64) -> f64| {
        let mut x = left - length;
        let mut path = format!("M{x:.1},{:.1}", SURFACE + height(x));
        while x < right + length {
            x += length / 16.0;
            let _ = write!(path, "L{x:.1},{:.1}", SURFACE + height(x));
        }
        (path, x)
    };
    // sliding by one wave length loops without a jump
    let slide = |by: f64, time: f64| {
        format!(
            r#"<animateTransform attributeName="transform" type="translate" values="0,0;{by},0" dur="{time:.6}s" repeatCount="indefinite"/>"#
        )
    };
    // a long low swell behind, running the other way
    let (back, _) = line(144.0, &|x| {
        4.0 * (std::f64::consts::TAU * x / 144.0).sin() - 3.0
    });
    // the wave the ship rides, which is also the top of the water
    let (front, last) = line(SWELL, &|x| swell(x, 0.0, period));
    // short broken foam
    let (foam, _) = line(32.0, &|x| {
        1.3 * (std::f64::consts::TAU * x / 32.0).sin() + 3.0
    });
    let _ = write!(
        sea,
        r##"<g clip-path="url(#sea-clip)"><path d="{back}" fill="none" stroke="#3b82c4" stroke-width="1.5" opacity=".6">{}</path><path d="{front}L{last:.1},{BOTTOM}L{:.1},{BOTTOM}Z" fill="url(#sea)">{}</path><path d="{front}" fill="none" stroke="#7cc4ff" stroke-width="2" opacity=".9">{}</path><path d="{foam}" fill="none" stroke="#e0f2fe" stroke-width="1" stroke-linecap="round" stroke-dasharray="5 19" opacity=".55">{}</path></g>"##,
        slide(-144.0, period * 1.7),
        left - SWELL,
        slide(SWELL, period),
        slide(SWELL, period),
        slide(32.0, period * 0.6),
    );

    // `school` because `fish` is the function drawing one
    let mut school = fish::defs();
    for (i, c) in s.cells.iter().enumerate() {
        let (x, y) = s.pos(c.col as f64, c.row as f64);
        if c.level == 0 {
            let _ = write!(
                school,
                r#"<circle class="l0" cx="{x:.1}" cy="{y:.1}" r="1.4" opacity=".7"/>"#
            );
            continue;
        }
        let flip = if rng.below(2) == 0 {
            ""
        } else {
            " scale(-1,1)"
        };
        let swim = 2.2 + rng.below(20) as f64 / 10.0;
        let from = -(rng.below(30) as f64) / 10.0;
        let mut gone = Track::new("1");
        gone.at(caught[i], "1");
        gone.at(caught[i], "0");
        gone.at(end + 1.5, "0");
        gone.at(end + 3.0, "1");
        let _ = write!(
            school,
            r#"<g class="blk" transform="translate({x:.1},{y:.1}){flip}">{}{}</g>"#,
            fish(c.level),
            // the animated group is the fish itself, so the swim is added around it
            format_args!(
                r#"<animateTransform attributeName="transform" type="translate" additive="sum" values="0,0;2.5,-1;0,0;-2.5,1;0,0" dur="{swim:.1}s" begin="{from:.1}s" repeatCount="indefinite"/>{}"#,
                gone.attr("opacity", dur, false)
            )
        );
    }
    (sea, school)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::CardOptions;
    use crate::model::ContributionCalendar;
    use chrono::{Days, NaiveDate};

    /// A quiet year with one busy month in the middle.
    fn scene() -> Scene {
        let first = NaiveDate::from_ymd_opt(2025, 3, 2).unwrap(); // a Sunday
        let calendar = ContributionCalendar {
            login: "octocat".into(),
            name: None,
            days: (0..364u64)
                .map(|i| {
                    let count = if (168..196).contains(&i) { 20 } else { 1 };
                    (first + Days::new(i), count)
                })
                .collect(),
        };
        Scene::new(&calendar, CardOptions::default(), &ArcadeOptions::default())
    }

    #[test]
    fn the_boat_starts_where_the_big_fish_are_and_moves_on() {
        let s = scene();
        let order = order(&s, &mut Rng::new(7));
        let spots: Vec<usize> = order.iter().map(|&i| s.cells[i].col / SPOT).collect();
        assert_eq!(spots[0], 24 / SPOT, "must start at the busy month");
        assert!(spots[..HAUL].iter().all(|&n| n == spots[0]));
        assert_ne!(spots[HAUL], spots[0], "must not clear one spot in one go");
    }

    #[test]
    fn every_fish_is_caught_once() {
        let s = scene();
        let mut order = order(&s, &mut Rng::new(7));
        order.sort_unstable();
        let active: Vec<usize> = (0..s.cells.len())
            .filter(|&i| s.cells[i].level > 0)
            .collect();
        assert_eq!(order, active);
    }
}
