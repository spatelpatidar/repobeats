//! `card: metrics_achievements`, a port of the achievements plugin of
//! [lowlighter/metrics](https://github.com/lowlighter/metrics) (MIT). Only user
//! accounts are supported.
//!
//! - `data.rs` and `queries/`: what is asked of GitHub
//! - `rules.rs`: ranks, wording and filters
//! - `icons.rs`: the badge icons
//! - `options.rs`, `theme.rs`, `render.rs`
//! - `server.rs`: the route `/metrics/achievements` and its options (part of
//!   `repobeats-server`, not of the library)

mod data;
mod icons;
mod options;
mod render;
mod rules;
mod theme;

pub use data::{
    AchievementsData, OCTOCAT_QUERY, ORGANIZATIONS_QUERY, PACKAGES_QUERY, PROFILE_QUERY,
    PROJECTS_QUERY, RANKING_QUERY, Ranking, SPONSORS_QUERY,
};
pub use options::{AchievementsOptions, Display, MAX_LIMIT};
pub use render::render_metrics_achievements;
pub use rules::{ACHIEVEMENT_IDS, Achievement, Rank, achievements, rank, select};
pub use theme::{ACHIEVEMENTS_THEMES, AchievementsTheme, parse_achievements_theme};
