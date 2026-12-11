//! The graph card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the graph's own themes ([`GRAPH_THEMES`], 34 of them)
//! - `options.rs`: the options read from a query ([`GraphOptions`])
//! - `render.rs`: the SVG ([`render_graph`])
//!
//! The data comes from `Collector::contributions` in `src/collector.rs` and
//! the HTTP side from `src/server.rs` and `web/index.html`.

mod options;
mod render;
mod theme;

pub use options::{Background, GraphColors, GraphOptions, GraphRange, LabelMode};
pub use render::{GraphError, graph_dates, render_error as render_graph_error, render_graph};
pub use theme::{GRAPH_THEMES, GraphTheme};
