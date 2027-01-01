//! `card: metrics_contributors`, a port of the contributors plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT): who
//! authored the commits of a repository, or of a range of it.
//!
//! - `data.rs`: from commits to contributors and categories
//! - `glob.rs`: the file patterns of the categories
//! - `options.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/contributors` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod glob;
mod options;
mod render;

pub use data::{
    MetricsCategory, MetricsContributor, MetricsContributorsData, MetricsContributorsTally,
};
pub use glob::glob_match;
pub use options::{Category, MAX_LIMIT, MetricsContributorsOptions, Section};
pub use render::render_metrics_contributors;
