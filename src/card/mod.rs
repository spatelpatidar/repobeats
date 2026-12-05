mod activity;
mod colors;
mod contributors;
mod fill;
mod gist;
mod graph;
mod languages;
mod options;
mod overview;
mod pin;
mod render;
mod stats;
mod streak;
mod style;
mod trophy;

pub use activity::{
    ACTIVITY_THEMES, ActivityTheme, CardRenderError, CardRenderer, SvgCardRenderer,
    parse_theme as parse_activity_theme, render, theme_ids as activity_theme_ids,
};
pub use colors::{COLOR_ROLES, ColorError, ColorScheme, Rgb};
pub use contributors::{
    CONTRIBUTORS_THEMES, ContributorsTheme, parse_theme as parse_contributors_theme,
    render_contributors, theme_ids as contributors_theme_ids,
};
pub use fill::{FILL_HINT, Fill, Gradient, MAX_GRADIENT_STOPS};
pub use gist::{
    GIST_CARD_WIDTH, GIST_COUNTS_QUERY, GIST_MAX_DESCRIPTION_LINES, GIST_THEMES, GistColors,
    GistData, GistLanguage, GistOptions, GistTheme, parse_gist_id, render_gist,
};
pub use graph::{
    Background, GRAPH_THEMES, GraphColors, GraphError, GraphOptions, GraphRange, GraphTheme,
    LabelMode, graph_dates, render_graph, render_graph_error,
};
pub use languages::{
    ColorOverrides, LANGUAGE_THEMES, LanguageLayout, LanguageTheme, LanguagesOptions,
    LanguagesSubject, MAX_LANGUAGES, MAX_WIDTH, MIN_WIDTH, StatsFormat, render_languages,
};
pub use options::{CardKind, CardOptions, CardSize, CardTheme, PeriodDays, PeriodDaysError};
pub use overview::{
    OVERVIEW_THEMES, OverviewTheme, parse_theme as parse_overview_theme, render_overview,
    theme_ids as overview_theme_ids,
};
pub use pin::{
    MAX_DESCRIPTION_LINES, PIN_CARD_WIDTH, PIN_THEMES, PinColors, PinData, PinLanguage, PinOptions,
    PinTheme, language_color, render_pin,
};
pub use render::card_theme_colors;
pub use stats::{
    DEFAULT_LINE_HEIGHT, MAX_REPOSITORY_PAGES, NumberFormat, REPOSITORIES_QUERY, Rank, RankIcon,
    RankInput, RepoStars, RepositoriesPage, STATS_MAX_WIDTH, STATS_THEMES, Stat, StatsColors,
    StatsData, StatsError, StatsOptions, StatsTheme, USER_QUERY, UserStats, calculate_rank,
    parse_repositories_page, render_stats,
};
pub use streak::{
    DEFAULT_HEIGHT, DEFAULT_WIDTH, STREAK_THEMES, Streak, StreakColors, StreakMode, StreakOptions,
    StreakStats, StreakTheme, compute_streak, counted_days, render_streak,
};
pub use style::{CardStyle, STYLE_PARAMS};
pub use trophy::{
    DEFAULT_COLUMNS as TROPHY_DEFAULT_COLUMNS, DEFAULT_ROWS as TROPHY_DEFAULT_ROWS, MAX_GRID,
    MAX_MARGIN, PANEL_SIZE, TROPHY_QUERY, TROPHY_THEMES, Trophy, TrophyData, TrophyOptions,
    TrophyRank, TrophyRepository, TrophyStats, TrophyTheme, find_trophy_theme, render_trophy,
    select_trophies,
};
