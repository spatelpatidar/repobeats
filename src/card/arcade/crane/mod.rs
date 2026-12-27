//! A crane places one container per active day. Order is random, but lower rows
//! always go in before the rows above them.
//!
//! With `pick=single` it carries one block at a time instead: a day is built from
//! single blocks stacked one by one, and each block takes the day one colour level
//! higher, like the profile calendar gets darker with more contributions.
//!
//! This file holds what both views share: the order of the days and the trips of
//! the crane. Each view only draws them.
//!
//! - `2d/`: the flat view (`view=flat`)
//! - `3d/`: the isometric view (`view=3d`)
use super::options::{ArcadeFill, ArcadeOptions, ArcadePick, ArcadeView};
use super::rng::Rng;
use super::scene::Scene;

// Rust module names cannot start with a digit, so the folders keep their
// `2d`/`3d` names and the modules are called `flat` and `iso`.
#[path = "2d/mod.rs"]
mod flat;
#[path = "3d/mod.rs"]
mod iso;

/// Draws the crane card in the view the options ask for.
pub fn render(scene: &Scene, options: &ArcadeOptions) -> String {
    let order = order(scene, options);
    let steps = steps(scene, options, &order);
    let single = options.pick == ArcadePick::Single;
    // single blocks are many short trips, so they move at a calmer pace
    let pace = if single {
        options.speed * 0.6
    } else {
        options.speed
    };
    match options.view {
        ArcadeView::Flat => flat::render(scene, pace, &steps, single),
        ArcadeView::Iso => iso::render(scene, pace, &steps, single),
    }
}

/// The days with containers, in the order the crane places them.
pub fn order(s: &Scene, options: &ArcadeOptions) -> Vec<usize> {
    let mut rng = Rng::new(options.seed);
    let mut order: Vec<usize> = (0..s.cells.len())
        .filter(|&i| s.cells[i].level > 0)
        .collect();
    rng.shuffle(&mut order);
    // the random place of each week in the queue
    let mut cols: Vec<usize> = (0..s.cols).collect();
    rng.shuffle(&mut cols);
    match options.fill {
        ArcadeFill::Layers => order.sort_by_key(|&i| 7 - s.cells[i].row), // stable: random within a row
        ArcadeFill::Columns => order.sort_by_key(|&i| (cols[s.cells[i].col], 7 - s.cells[i].row)),
        ArcadeFill::Weeks => {} // stays shuffled: any week, any day
    }
    order
}

/// One trip of the crane: one container, or one block of a day.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// The day it goes on.
    pub cell: usize,
    /// The colour level of the day once this step is placed.
    pub level: usize,
    /// The level of the day before this step (0 for an empty slot).
    pub from: usize,
}

/// With more trips than this, `pick=single` carries bigger pieces, or a year of
/// busy days makes an SVG too heavy for GitHub.
const MAX_TRIPS: usize = 800;

/// The trips of the crane. With `pick=multiple` there is one per day. With
/// `pick=single` a day gets one trip per block, one for each level up to its own,
/// and the trips are mixed like containers loaded onto a ship: each time the crane
/// takes a day that is ready for its next block, at random, so no day is built in
/// one go. A day's blocks still go on in order, lowest first. A day never gets
/// more blocks than it has contributions, and its last block always lands on the
/// real level, so the finished card matches the calendar.
///
/// The mix stays inside the row the crane is working on (`fill=layers`), so the
/// bottom row is finished before the first block of the row above it. With
/// `fill=columns` each day is its own group, because a column is stacked bottom
/// up one day at a time. With `fill=weeks` the blocks of the whole year are mixed.
pub fn steps(s: &Scene, options: &ArcadeOptions, order: &[usize]) -> Vec<Step> {
    if options.pick == ArcadePick::Multiple {
        return order
            .iter()
            .map(|&cell| Step {
                cell,
                level: s.cells[cell].level,
                from: 0,
            })
            .collect();
    }
    // The days that may be mixed together. `order` is sorted by this, so the days
    // of the group being worked on are always at the front of `open`.
    let group = |cell: usize| match options.fill {
        ArcadeFill::Layers => s.cells[cell].row,
        ArcadeFill::Columns => cell,
        ArcadeFill::Weeks => 0, // one group: the whole year
    };
    let blocks = |i: usize| s.cells[i].level.min(s.cells[i].count as usize).max(1);
    let most = if order.iter().map(|&i| blocks(i)).sum::<usize>() > MAX_TRIPS {
        (MAX_TRIPS / order.len()).max(1)
    } else {
        usize::MAX
    };
    // (day, blocks still to place, level of the day so far)
    let mut open: Vec<(usize, usize, usize)> =
        order.iter().map(|&i| (i, blocks(i).min(most), 0)).collect();
    let mut rng = Rng::new(options.seed ^ 0x5A17);
    let mut steps = Vec::new();
    while !open.is_empty() {
        let front = group(open[0].0);
        let ready = open.iter().take_while(|d| group(d.0) == front).count();
        let at = rng.below(ready);
        let (cell, left, from) = open[at];
        let c = &s.cells[cell];
        // the last block lands on the real level, the others climb one by one
        let level = if left == 1 { c.level } else { from + 1 };
        steps.push(Step { cell, level, from });
        if left == 1 {
            // not swap_remove: the order of the rows must stay as it is
            open.remove(at);
        } else {
            open[at] = (cell, left - 1, level);
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::CardOptions;
    use crate::model::ContributionCalendar;
    use chrono::{Days, NaiveDate};

    /// A busy year, so every row of every week has something to place.
    fn scene(options: &ArcadeOptions) -> Scene {
        let first = NaiveDate::from_ymd_opt(2025, 3, 2).unwrap(); // a Sunday
        let calendar = ContributionCalendar {
            login: "octocat".into(),
            name: None,
            days: (0..364u64)
                .map(|i| (first + Days::new(i), 1 + ((i * 7) % 23) as u32))
                .collect(),
        };
        Scene::new(&calendar, CardOptions::default(), options)
    }

    fn plan(query: &str) -> (Scene, Vec<Step>) {
        let options = ArcadeOptions::from_query(query).unwrap();
        let scene = scene(&options);
        let order = order(&scene, &options);
        let steps = steps(&scene, &options, &order);
        (scene, steps)
    }

    #[test]
    fn layers_fill_the_bottom_row_before_any_row_above_it() {
        for pick in ["multiple", "single"] {
            for seed in 1..6 {
                let (s, steps) = plan(&format!("game=crane&pick={pick}&seed={seed}"));
                let rows: Vec<usize> = steps.iter().map(|st| s.cells[st.cell].row).collect();
                // row 6 is the bottom of the calendar, so rows may only go 6, 5, ... 0
                assert!(
                    rows.windows(2).all(|w| w[0] >= w[1]),
                    "pick={pick} seed={seed}: a higher row went in before a lower one"
                );
                assert_eq!(
                    rows[0], 6,
                    "pick={pick} seed={seed}: must start at the bottom"
                );
            }
        }
    }

    #[test]
    fn columns_stack_one_week_at_a_time_from_the_bottom() {
        for pick in ["multiple", "single"] {
            let (s, steps) = plan(&format!("game=crane&fill=columns&pick={pick}&seed=2"));
            let at: Vec<(usize, usize)> = steps
                .iter()
                .map(|st| (s.cells[st.cell].col, s.cells[st.cell].row))
                .collect();
            let mut seen_cols = Vec::new();
            for w in at.windows(2) {
                if w[0].0 == w[1].0 {
                    assert!(w[0].1 >= w[1].1, "pick={pick}: a column must go bottom up");
                } else {
                    assert!(
                        !seen_cols.contains(&w[1].0),
                        "pick={pick}: a week was left and come back to"
                    );
                }
                if seen_cols.last() != Some(&w[0].0) {
                    seen_cols.push(w[0].0);
                }
            }
        }
    }

    #[test]
    fn weeks_place_anywhere_without_finishing_a_week_first() {
        for pick in ["multiple", "single"] {
            let (s, steps) = plan(&format!("game=crane&fill=weeks&pick={pick}&seed=2"));
            let mut weeks: Vec<usize> = steps.iter().map(|st| s.cells[st.cell].col).collect();
            weeks.dedup();
            let runs = weeks.len();
            weeks.sort_unstable();
            weeks.dedup();
            assert!(
                runs > weeks.len() * 3,
                "pick={pick}: the crane must keep moving between weeks"
            );
        }
    }

    #[test]
    fn every_day_ends_on_its_real_level_and_climbs_one_block_at_a_time() {
        for fill in ["layers", "columns", "weeks"] {
            let (s, steps) = plan(&format!("game=crane&pick=single&fill={fill}&seed=4"));
            let mut level = vec![0usize; s.cells.len()];
            for st in &steps {
                assert_eq!(st.from, level[st.cell], "{fill}: blocks go on in order");
                assert!(st.level > st.from);
                level[st.cell] = st.level;
            }
            for (i, c) in s.cells.iter().enumerate() {
                assert_eq!(
                    level[i], c.level,
                    "{fill}: the card must match the calendar"
                );
            }
        }
    }
}
