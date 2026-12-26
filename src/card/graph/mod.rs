//! The graph card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the graph's own themes ([`GRAPH_THEMES`], 38 of them)
//! - `options.rs`: the options read from a query ([`GraphOptions`])
//! - `render.rs`: the SVG ([`render_graph`])
//! - `locale.rs`: the words and date formats ([`GraphLocale`], `locale=`)
//! - `server.rs`: the routes, the query and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/`
//!
//! The data comes from `Collector::contributions` in `src/collector.rs` and
//! the server around it is `src/server/main.rs`.

mod locale;
mod options;
mod render;
mod theme;

pub use locale::{GRAPH_LOCALES, GraphLocale};
pub use options::{Background, GraphColors, GraphOptions, GraphRange, LabelMode};
pub use render::{GraphError, graph_dates, render_error as render_graph_error, render_graph};
pub use theme::{GRAPH_THEMES, GraphTheme};
