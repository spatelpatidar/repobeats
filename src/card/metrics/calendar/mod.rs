//! `card: metrics_calendar`, a port of the calendar plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT): the
//! contribution calendar of a GitHub user, one row of weeks per year.
//!
//! - `data.rs`: the years and their totals
//! - `options.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/calendar` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod options;
mod render;

pub use data::{MetricsCalendarData, MetricsCalendarYear};
pub use options::{MAX_YEARS, MetricsCalendarOptions, Scale};
pub use render::render_metrics_calendar;
