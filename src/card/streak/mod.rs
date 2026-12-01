//! The streak card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`STREAK_THEMES`])
//! - `options.rs`: the options read from a query ([`StreakOptions`])
//! - `stats.rs`: the streak numbers from daily contribution counts ([`StreakStats`])
//! - `render.rs`: the SVG ([`render_streak`])
//!
//! The data comes from `Collector::streak_contributions` in `src/collector.rs`
//! and the HTTP side from `src/server.rs` and `web/streak.html`.

mod options;
mod render;
mod stats;
mod theme;

pub use options::{DEFAULT_HEIGHT, DEFAULT_WIDTH, StreakColors, StreakOptions};
pub use render::render_streak;
pub use stats::{Streak, StreakMode, StreakStats, counted_days};
pub use theme::{STREAK_THEMES, StreakTheme};

use chrono::{Datelike, NaiveDate};

/// The streak numbers for `days` as `options` asks: only the years from
/// `starting_year`, in the mode and with the excluded weekdays it names.
/// `None` when no day is left.
pub fn compute_streak(
    days: &[(NaiveDate, u32)],
    today: NaiveDate,
    options: &StreakOptions,
) -> Option<StreakStats> {
    let kept: Vec<(NaiveDate, u32)> = days
        .iter()
        .copied()
        .filter(|(date, _)| options.starting_year.is_none_or(|year| date.year() >= year))
        .collect();
    StreakStats::compute(&kept, today, options.mode, &options.exclude_days)
}
