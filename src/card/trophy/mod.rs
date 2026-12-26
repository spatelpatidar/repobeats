//! The trophy card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`TROPHY_THEMES`])
//! - `options.rs`: the options read from a query ([`TrophyOptions`])
//! - `data.rs`: what GitHub says about a user ([`TrophyData`]) and the numbers
//!   the trophies are awarded for ([`TrophyStats`]), with the GraphQL request
//! - `list.rs`: the ranks, the trophies and which of them are shown
//! - `icons.rs`: the cup and the laurel
//! - `render.rs`: the SVG ([`render_trophy`])
//!
//! - `server.rs`: the routes, the card and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/trophy`
//!
//! The data is fetched by `Collector::trophy` in `src/collector.rs`; the server
//! around it is `src/server/main.rs`.
//!
//! The card is a port of
//! [github-profile-trophy](https://github.com/ryo-ma/github-profile-trophy)
//! (MIT, (c) ryo-ma).

mod data;
mod icons;
mod list;
mod locale;
mod options;
mod render;
mod theme;

pub use data::{TROPHY_QUERY, TrophyData, TrophyRepository, TrophyStats};
pub use list::{Trophy, TrophyRank, select_trophies};
pub use locale::{TROPHY_LOCALES, TrophyLocale, parse_trophy_locale};
pub use options::{DEFAULT_COLUMNS, DEFAULT_ROWS, MAX_GRID, MAX_MARGIN, PANEL_SIZE, TrophyOptions};
pub use render::render_trophy;
pub use theme::{TROPHY_THEMES, TrophyTheme, find_theme as find_trophy_theme};
