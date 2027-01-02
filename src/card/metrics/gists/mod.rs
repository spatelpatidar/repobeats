//! `card: metrics_gists`, a port of the gists plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT): the gists
//! of a user with their files, comments, stargazers and forks.
//!
//! - `data.rs`: from GitHub's answers to the numbers
//! - `icons.rs`, `options.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/gists` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod icons;
mod options;
mod render;

pub use data::MetricsGistsData;
pub use options::MetricsGistsOptions;
pub use render::render_metrics_gists;
