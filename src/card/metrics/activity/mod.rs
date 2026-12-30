//! `card: metrics_activity`, a port of the activity plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT): the recent
//! events of a GitHub user.
//!
//! GitHub trimmed its Events API in October 2025: a push no longer lists its
//! commits, and a pull request has no title or line counts. These are asked for
//! separately, only for the events the card shows.
//!
//! - `data.rs`: the events, filters and wording
//! - `icons.rs`: the icons
//! - `options.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/activity` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod icons;
mod options;
mod render;

pub use data::{Candidate, Detail, Icon, Line, MetricsActivityData, MetricsActivityEvent, Span};
pub use options::{EVENT_TYPES, MAX_DAYS, MAX_LIMIT, MetricsActivityOptions, Visibility};
pub use render::render_metrics_activity;
