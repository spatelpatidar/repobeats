//! `card: metrics_followup`, a port of the follow-up plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT): how many
//! issues and pull requests are open, closed or merged, on the repositories of a
//! user or among what the user opened.
//!
//! - `data.rs`: the counts
//! - `icons.rs`, `options.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/followup` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod icons;
mod options;
mod render;

pub use data::{MetricsFollowupData, MetricsFollowupStatus, MetricsIssueCounts, MetricsPullCounts};
pub use options::{MetricsFollowupOptions, MetricsFollowupSection};
pub use render::render_metrics_followup;
