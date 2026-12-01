mod colors;
mod graph_options;
mod graph_theme;
mod language_theme;
mod languages_options;
mod options;
mod render;
mod streak;

pub use colors::{COLOR_ROLES, ColorError, ColorScheme, Rgb};
pub use graph_options::{Background, GraphColors, GraphOptions, GraphRange, LabelMode};
pub use graph_theme::{GRAPH_THEMES, GraphTheme};
pub use language_theme::{LANGUAGE_THEMES, LanguageTheme};
pub use languages_options::{
    ColorOverrides, LanguageLayout, LanguagesOptions, MAX_LANGUAGES, MAX_WIDTH, MIN_WIDTH,
    StatsFormat,
};
pub use options::{
    CardKind, CardOptions, CardSize, CardTheme, PeriodDays, PeriodDaysError, card_theme_ids,
    graph_only_themes, parse_card_theme,
};
pub use render::{
    CardRenderError, CardRenderer, GraphError, LanguagesSubject, SvgCardRenderer,
    card_theme_colors, graph_dates, render, render_contributors, render_graph, render_graph_error,
    render_languages, render_overview, shared_theme_colors,
};
pub use streak::{
    DEFAULT_HEIGHT, DEFAULT_WIDTH, STREAK_THEMES, Streak, StreakColors, StreakMode, StreakOptions,
    StreakStats, StreakTheme, compute_streak, counted_days, render_streak,
};
