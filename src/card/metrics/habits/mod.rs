//! `card: metrics_habits`, a port of the habits plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT): facts and
//! charts about the recent commits of a user.
//!
//! - `data.rs`: from pushes and commits to the facts and counts
//! - `icons.rs`, `options.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/habits` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod icons;
mod options;
mod render;

pub use data::{MetricsHabitsData, MetricsHabitsLanguage, MetricsHabitsPush, MetricsHabitsTally};
pub use options::{
    MAX_DAYS, MAX_FROM, MAX_LANGUAGES, MAX_UTC_OFFSET, MIN_UTC_OFFSET, MetricsHabitsOptions,
    Visibility,
};
pub use render::render_metrics_habits;
