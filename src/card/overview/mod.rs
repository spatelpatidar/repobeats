//! The overview card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`OVERVIEW_THEMES`])
//! - `locale.rs`: the words of the card (`locale=`)
//! - `options.rs`: how `theme` is read ([`parse_theme`])
//! - `render.rs`: the SVG ([`render_overview`])
//! - `server.rs`: the routes, the card and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/overview`
//!
//! The data comes from `Collector::overview` in `src/collector.rs`; the
//! server around it is `src/server/main.rs`. The panel, fonts and
//! helpers it shares with the activity and contributors cards are in
//! `../render.rs` and `../render/helpers.rs`.

mod locale;
mod options;
mod render;
mod theme;

pub use locale::{OVERVIEW_LOCALES, OverviewLocale, parse_overview_locale};
pub use options::{parse_theme, theme_ids};
pub use render::render_overview;
pub use theme::{OVERVIEW_THEMES, OverviewTheme};
