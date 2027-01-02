//! `card: metrics_discussions`, a port of the discussions plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT): the
//! discussions a user started, their comments, answers and upvotes, and the
//! categories they post in.
//!
//! - `data.rs`: from GitHub's answers to the numbers
//! - `icons.rs`, `options.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/discussions` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod icons;
mod options;
mod render;

pub use data::{MetricsDiscussionCategory, MetricsDiscussionsData, MetricsDiscussionsTally};
pub use options::{MAX_CATEGORIES_LIMIT, MetricsDiscussionsOptions};
pub use render::render_metrics_discussions;
