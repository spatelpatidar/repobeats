mod colors;
mod graph;
mod language_theme;
mod languages_options;
mod options;
mod render;
mod streak;

pub use colors::{COLOR_ROLES, ColorError, ColorScheme, Rgb};
pub use graph::{
    Background, GRAPH_THEMES, GraphColors, GraphError, GraphOptions, GraphRange, GraphTheme,
    LabelMode, graph_dates, render_graph, render_graph_error,
};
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
    CardRenderError, CardRenderer, LanguagesSubject, SvgCardRenderer, card_theme_colors, render,
    render_contributors, render_languages, render_overview, shared_theme_colors,
};
pub use streak::{
    DEFAULT_HEIGHT, DEFAULT_WIDTH, STREAK_THEMES, Streak, StreakColors, StreakMode, StreakOptions,
    StreakStats, StreakTheme, compute_streak, counted_days, render_streak,
};
