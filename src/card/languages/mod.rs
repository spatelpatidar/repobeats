//! The languages card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`LANGUAGE_THEMES`], 73 of them)
//! - `options.rs`: the options read from a query ([`LanguagesOptions`])
//! - `render.rs`: the SVG ([`render_languages`])
//!
//! The data comes from `Collector::languages` and `Collector::user_languages`
//! in `src/collector.rs` and the HTTP side from `src/server.rs` and
//! `web/languages.html`.

mod options;
mod render;
mod theme;

pub use options::{
    ColorOverrides, LanguageLayout, LanguagesOptions, MAX_LANGUAGES, MAX_WIDTH, MIN_WIDTH,
    StatsFormat,
};
pub use render::{LanguagesSubject, render_languages};
pub use theme::{LANGUAGE_THEMES, LanguageTheme};
