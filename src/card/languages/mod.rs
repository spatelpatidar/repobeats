//! The languages card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`LANGUAGE_THEMES`], 73 of them)
//! - `options.rs`: the options read from a query ([`LanguagesOptions`])
//! - `render.rs`: the SVG ([`render_languages`])
//! - `locale.rs`: the words of the card ([`LanguagesLocale`], `locale=`)
//! - `server.rs`: the routes, the query and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/languages`
//!
//! The data comes from `Collector::languages` and `Collector::user_languages`
//! in `src/collector.rs`; the server around it is `src/server/main.rs`.

mod locale;
mod options;
mod render;
mod theme;

pub use locale::{LANGUAGE_LOCALES, LanguagesLocale};
pub use options::{
    ColorOverrides, LanguageLayout, LanguagesOptions, MAX_LANGUAGES, MAX_WIDTH, MIN_WIDTH,
    StatsFormat,
};
pub use render::{LanguagesSubject, render_languages};
pub use theme::{LANGUAGE_THEMES, LanguageTheme};
