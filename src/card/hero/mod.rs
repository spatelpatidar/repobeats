//! The hero card: a person's profile photo as a mosaic of cells that follows
//! the real image, their name as a dot-matrix banner, a short description and
//! their city. Everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`HERO_THEMES`])
//! - `options.rs`: the options read from a query ([`HeroOptions`])
//! - `data.rs`: what GitHub says about a user ([`HeroData`])
//! - `portrait.rs`: the photo as colored cells ([`Portrait`])
//! - `font.rs`: the 5x7 dot-matrix letters of the banner
//! - `render.rs`: the SVG ([`render_hero`])
//! - `server.rs`: the routes, the card and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/hero`
//!
//! The data is fetched by `Collector::hero` in `src/collector.rs`; the server
//! around it is `src/server/main.rs`.

mod data;
mod font;
mod options;
mod portrait;
mod render;
mod theme;

pub use data::HeroData;
pub use options::{DEFAULT_CELLS, HeroOptions, MAX_CELLS, MIN_CELLS};
pub use portrait::{Portrait, PortraitColor, PortraitError};
pub use render::render_hero;
pub use theme::{HERO_THEMES, HeroTheme, find_theme as find_hero_theme};
