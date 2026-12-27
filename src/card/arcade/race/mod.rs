//! Seven cars, one per weekday, race along the calendar from the first week to the
//! last. The seven rows of the calendar are the lanes and every active day is a
//! boost pad: the more contributions that day, the faster the car crosses it. A car that goes
//! through a lot of busy days wins, so the winner is the weekday with the most
//! contributions. Nothing is random, so `seed` does not change this game.
//!
//! The lanes differ by a few percent at best, which is a photo finish on a
//! screen, so the lane with the most contributions is given a head start in
//! proportion to how far ahead of the others it is.
use super::options::ArcadeOptions;
use super::scene::{ROWS, Scene, Track, xy};
use std::fmt::Write;

const STEP: f64 = 0.2; // seconds to cross an empty cell at speed 1
const DAYS: [&str; ROWS] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const CARS: [&str; ROWS] = [
    "#ef4444", "#fb923c", "#3b82f6", "#a855f7", "#facc15", "#22d3ee", "#ec4899",
];
/// Where the cars start and stop, in columns of the calendar.
const GRID_AT: f64 = -1.0;
const FINISH_AT: f64 = 0.2;
const STOP_AT: f64 = 1.8;
/// How much slower the weakest lane is than the strongest, as a share of the race.
const SPREAD: f64 = 0.16;

/// Seconds a car needs for a cell: a boost pad is faster the more contributions its day
/// has. It follows the real count, not the colour level, so 16 contributions are always
/// a little faster than 15. The count is taken on a log scale against the busiest
/// day of the year, so one huge day does not make every other day look empty.
fn cross(count: u32, busiest: u32, step: f64) -> f64 {
    let boost = if busiest == 0 {
        0.0
    } else {
        f64::from(count).ln_1p() / f64::from(busiest).ln_1p()
    };
    step * (1.3 - 0.8 * boost)
}

pub fn render(s: &Scene, options: &ArcadeOptions) -> String {
    let step = STEP / options.speed;
    let cols = s.cols;
    let mut counts = vec![[0u32; ROWS]; cols];
    for c in &s.cells {
        counts[c.col][c.row] = c.count;
    }
    let busiest = s.cells.iter().map(|c| c.count).max().unwrap_or(0);

    // the score of a lane: all the contributions of its weekday
    let score: Vec<f64> = (0..ROWS)
        .map(|row| counts.iter().map(|col| f64::from(col[row])).sum())
        .collect();
    let (low, high) = score
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    // 1 for the strongest lane, 1 + SPREAD for the weakest
    let drag: Vec<f64> = score
        .iter()
        .map(|&v| {
            1.0 + SPREAD
                * if high > low {
                    (high - v) / (high - low)
                } else {
                    0.0
                }
        })
        .collect();

    let lights = 1.0 / options.speed;
    // when each car enters each column, and when it crosses the line
    let mut enter = vec![vec![0.0; cols + 1]; ROWS];
    let mut finish = [0.0; ROWS];
    for row in 0..ROWS {
        let mut t = lights + 0.6 * step;
        for col in 0..cols {
            enter[row][col] = t;
            t += cross(counts[col][row], busiest, step) * drag[row];
        }
        enter[row][cols] = t;
        finish[row] = t + 0.31 * step * drag[row];
    }
    let last = finish.iter().copied().fold(0.0, f64::max);
    let first = finish.iter().copied().fold(f64::MAX, f64::min);
    let winners: Vec<usize> = (0..ROWS).filter(|&r| finish[r] - first < 1e-9).collect();
    let dur = last + 1.7 * step + 3.0;
    let reset = dur - 0.6;

    let road = road(s);
    let grid = s.grid_with(false, |i, _| {
        // a pad dims once the car has driven over it, and lights up again for the next race
        let c = &s.cells[i];
        let used = enter[c.row][c.col] + cross(c.count, busiest, step) * drag[c.row] / 2.0;
        let mut t = Track::new("1");
        t.at(used, "1");
        t.at(used + 0.2, ".3");
        t.at(reset - 0.6, ".3");
        t.at(reset, "1");
        t.attr("opacity", dur, false)
    });

    let mut body = String::new();
    for row in 0..ROWS {
        let at = |p: f64| xy(s.pos(p, row as f64));
        let mut track = Track::new(at(GRID_AT));
        track.at(lights, at(GRID_AT));
        for (col, &t) in enter[row].iter().enumerate() {
            track.at(t, at(col as f64 - 0.5));
        }
        track.at(
            enter[row][cols] + 2.0 * step,
            at(cols as f64 - 1.0 + STOP_AT),
        );
        let _ = write!(body, "{}", car(CARS[row], &track.translate(dur)));
    }

    let label = if winners.len() == 1 {
        format!("1st: {}", DAYS[winners[0]])
    } else {
        "photo finish".to_string()
    };
    let (x, y) = s.pos(cols as f64 + STOP_AT, -1.8);
    let mut shown = Track::new("0");
    shown.at(first, "0");
    shown.at(first, "1");
    shown.at(reset - 0.6, "1");
    shown.at(reset, "0");
    let _ = write!(
        body,
        r#"<text class="t" x="{x:.1}" y="{y:.1}" text-anchor="end" opacity="0">{label}{}</text>"#,
        shown.attr("opacity", dur, false)
    );

    s.page(
        "every active day is a boost pad, the busiest weekday wins the race",
        &format!("{road}{grid}"),
        &body,
    )
}

/// The asphalt with its lane marks, the red and white kerbs and the finish line.
fn road(s: &Scene) -> String {
    let cols = s.cols as f64;
    let (x0, x1) = (
        s.pos(GRID_AT - 0.2, 0.0).0,
        s.pos(cols - 1.0 + STOP_AT + 0.9, 0.0).0,
    );
    let (top, bottom) = (s.pos(0.0, 0.0).1 - 10.0, s.pos(0.0, 6.0).1 + 10.0);
    let mut out = format!(
        r#"<rect x="{x0:.1}" y="{:.1}" width="{:.1}" height="{:.1}" style="fill:var(--muted);opacity:.16"/>"#,
        top,
        x1 - x0,
        bottom - top
    );
    for row in 0..ROWS - 1 {
        let y = s.pos(0.0, row as f64 + 0.5).1;
        let _ = write!(
            out,
            r#"<line x1="{x0:.1}" y1="{y:.1}" x2="{x1:.1}" y2="{y:.1}" stroke-width="1.5" stroke-dasharray="7 7" style="stroke:var(--muted);opacity:.55"/>"#
        );
    }
    for (y, flip) in [(top - 2.0, 0), (bottom + 2.0, 10)] {
        let _ = write!(
            out,
            r##"<line x1="{x0:.1}" y1="{y:.1}" x2="{x1:.1}" y2="{y:.1}" stroke="#e11d48" stroke-width="4" stroke-dasharray="10 10"/><line x1="{x0:.1}" y1="{y:.1}" x2="{x1:.1}" y2="{y:.1}" stroke="#f5f5f5" stroke-width="4" stroke-dasharray="10 10" stroke-dashoffset="-{flip}"/>"##
        );
    }
    // the chequered finish line: two columns of squares across all seven lanes
    let fx = s.pos(cols - 1.0 + FINISH_AT + 0.5, 0.0).0;
    let (mut y, mut n) = (top - 4.0, 0);
    while y < bottom + 4.0 {
        for k in 0..2 {
            let dark = (n + k) % 2 == 0;
            let _ = write!(
                out,
                r##"<rect x="{:.1}" y="{y:.1}" width="4.5" height="4.5" fill="{}"/>"##,
                fx + k as f64 * 4.5,
                if dark { "#111" } else { "#f5f5f5" }
            );
        }
        y += 4.5;
        n += 1;
    }
    out
}

fn car(color: &str, motion: &str) -> String {
    format!(
        r##"<g><rect x="-12" y="-8" width="6" height="2.6" rx="1" fill="#111"/><rect x="5" y="-8" width="6" height="2.6" rx="1" fill="#111"/><rect x="-12" y="5.4" width="6" height="2.6" rx="1" fill="#111"/><rect x="5" y="5.4" width="6" height="2.6" rx="1" fill="#111"/><rect x="-13" y="-5.5" width="26" height="11" rx="4.5" fill="{color}"/><rect x="-3.5" y="-4" width="8" height="8" rx="2" fill="#0b1020" opacity=".75"/><rect x="10" y="-4.6" width="2.6" height="2.4" rx="1" fill="#fff7a8"/><rect x="10" y="2.2" width="2.6" height="2.4" rx="1" fill="#fff7a8"/>{motion}</g>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_contributions_always_means_a_faster_cell() {
        let busiest = 300;
        let times: Vec<f64> = (0..=busiest).map(|n| cross(n, busiest, 0.2)).collect();
        assert!(times.windows(2).all(|w| w[1] < w[0]), "16 must beat 15");
        assert!(cross(16, busiest, 0.2) < cross(15, busiest, 0.2));
        // an empty day is the slowest, the busiest day the fastest
        assert!((times[0] - 0.2 * 1.3).abs() < 1e-9);
        assert!((times[300] - 0.2 * 0.5).abs() < 1e-9);
        // no activity at all must not divide by zero
        assert!((cross(0, 0, 0.2) - 0.26).abs() < 1e-9);
    }
}
