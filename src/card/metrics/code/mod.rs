//! `card: metrics_code`, a port of the code plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT): a snippet
//! from a recent commit of a GitHub user.
//!
//! The card shows source code, so it is careful: only public repositories unless
//! asked otherwise, and no file that looks like it holds a secret.
//!
//! - `data.rs`: from events and commits to the snippet
//! - `safety.rs`: what is never shown
//! - `options.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/code` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod options;
mod render;
mod safety;

pub use data::{
    LineKind, MetricsCodeData, MetricsCodeLine, MetricsCodePush, MetricsCodeSnippet, daily_seed,
};
pub use options::{MAX_DAYS, MAX_LINES, MetricsCodeOptions, Visibility};
pub use render::render_metrics_code;
pub(crate) use {data::language, safety::skip_file};
