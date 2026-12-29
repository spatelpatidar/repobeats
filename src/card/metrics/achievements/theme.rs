//! The colors of the card: the themes of the overview card, so `theme=dracula`
//! looks the same on both. The colors of the badges come from the rank.

pub use crate::card::parse_overview_theme as parse_achievements_theme;
pub use crate::card::{OVERVIEW_THEMES as ACHIEVEMENTS_THEMES, OverviewTheme as AchievementsTheme};
