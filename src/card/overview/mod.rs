//! The overview card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`OVERVIEW_THEMES`], 7 of them)
//! - `options.rs`: how `theme` is read ([`parse_theme`])
//! - `render.rs`: the SVG ([`render_overview`])
//!
//! The data comes from `Collector::overview` in `src/collector.rs` and the
//! HTTP side from `src/server.rs` and `web/overview.html`. The panel, fonts and
//! helpers it shares with the activity and contributors cards are in
//! `../render.rs` and `../render/helpers.rs`.

mod options;
mod render;
mod theme;

pub use options::{parse_theme, theme_ids};
pub use render::render_overview;
pub use theme::{OVERVIEW_THEMES, OverviewTheme};
