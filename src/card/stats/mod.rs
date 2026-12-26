//! The stats card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`STATS_THEMES`], 75 of them)
//! - `options.rs`: the options read from a query ([`StatsOptions`])
//! - `data.rs`: what GitHub says about a user ([`UserStats`]) and the numbers of
//!   one card ([`StatsData`]), with the GraphQL requests that fetch them
//! - `rank.rs`: the rank from `S` to `C` ([`calculate_rank`])
//! - `icons.rs`: the icons in front of the stats
//! - `render.rs`: the SVG ([`render_stats`])
//!
//! - `server.rs`: the routes, the query and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/stats`
//!
//! The data comes from `Collector::user_stats` in `src/collector.rs`; the
//! server around it is `src/server/main.rs`.

mod data;
mod icons;
mod locale;
mod options;
mod rank;
mod render;
mod theme;

pub use data::{
    MAX_REPOSITORY_PAGES, REPOSITORIES_QUERY, RepoStars, RepositoriesPage, StatsData, USER_QUERY,
    UserStats, parse_repositories_page,
};
pub use locale::{STATS_LOCALES, StatsLocale, parse_stats_locale};
pub use options::{
    DEFAULT_LINE_HEIGHT, MAX_WIDTH as STATS_MAX_WIDTH, NumberFormat, RankIcon, Stat, StatsColors,
    StatsOptions,
};
pub use rank::{Rank, RankInput, calculate_rank};
pub use render::{StatsError, render_stats};
pub use theme::{STATS_THEMES, StatsTheme};
