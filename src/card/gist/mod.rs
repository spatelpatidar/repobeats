//! The gist card: one gist with its description, language, stars and forks.
//! Everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`GIST_THEMES`], 75 of them)
//! - `locale.rs`: the words of the card (`locale=`)
//! - `options.rs`: the options read from a query ([`GistOptions`])
//! - `data.rs`: what GitHub says about the gist ([`GistData`])
//! - `icons.rs`: the icons of the card
//! - `render.rs`: the SVG ([`render_gist`])
//!
//! - `server.rs`: the routes, the card and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/gist`
//!
//! The data is fetched by `Collector::gist` in `src/collector.rs`; the server around
//! it is `src/server/main.rs`. The card is the gist card of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (`/api/gist`, MIT, see `THIRD_PARTY_NOTICES.md`).

mod data;
mod icons;
mod locale;
mod options;
mod render;
mod theme;

pub use data::{GIST_COUNTS_QUERY, GistData, GistLanguage, parse_gist_id};
pub use locale::{GIST_LOCALES, GistLocale, parse_gist_locale};
pub use options::{GIST_CARD_WIDTH, GIST_MAX_DESCRIPTION_LINES, GistColors, GistOptions};
pub use render::render_gist;
pub use theme::{GIST_THEMES, GistTheme};
