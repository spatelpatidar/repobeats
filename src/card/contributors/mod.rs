//! The contributors card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`CONTRIBUTORS_THEMES`], 7 of them)
//! - `options.rs`: how `theme` is read ([`parse_theme`])
//! - `render.rs`: the SVG ([`render_contributors`])
//!
//! The data comes from the collector in `src/collector.rs`. The card is drawn
//! by the CLI and the GitHub Action (`src/main.rs`), not by the server. The
//! panel, fonts and helpers it shares with the other repository cards are in
//! `../render.rs` and `../render/helpers.rs`.

mod options;
mod render;
mod theme;

pub use options::{parse_theme, theme_ids};
pub use render::render_contributors;
pub use theme::{CONTRIBUTORS_THEMES, ContributorsTheme};
