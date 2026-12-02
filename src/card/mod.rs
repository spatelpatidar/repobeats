mod colors;
mod graph;
mod languages;
mod options;
mod overview;
mod render;
mod streak;

pub use colors::{COLOR_ROLES, ColorError, ColorScheme, Rgb};
pub use graph::{
    Background, GRAPH_THEMES, GraphColors, GraphError, GraphOptions, GraphRange, GraphTheme,
    LabelMode, graph_dates, render_graph, render_graph_error,
};
pub use languages::{
    ColorOverrides, LANGUAGE_THEMES, LanguageLayout, LanguageTheme, LanguagesOptions,
    LanguagesSubject, MAX_LANGUAGES, MAX_WIDTH, MIN_WIDTH, StatsFormat, render_languages,
};
pub use options::{
    CardKind, CardOptions, CardSize, CardTheme, PeriodDays, PeriodDaysError, card_theme_ids,
    graph_only_themes, parse_card_theme,
};
pub use overview::{
    OVERVIEW_THEMES, OverviewTheme, parse_theme as parse_overview_theme, render_overview,
    theme_ids as overview_theme_ids,
};
pub use render::{
    CardRenderError, CardRenderer, SvgCardRenderer, card_theme_colors, render, render_contributors,
    shared_theme_colors,
};
pub use streak::{
    DEFAULT_HEIGHT, DEFAULT_WIDTH, STREAK_THEMES, Streak, StreakColors, StreakMode, StreakOptions,
    StreakStats, StreakTheme, compute_streak, counted_days, render_streak,
};
