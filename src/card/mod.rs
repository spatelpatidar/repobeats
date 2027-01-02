mod activity;
mod arcade;
mod chat;
mod colors;
mod contributors;
mod fill;
mod gist;
mod graph;
mod hero;
mod languages;
mod locale_code;
mod metrics;
mod options;
mod overview;
mod pin;
mod render;
mod stats;
mod streak;
mod style;
mod trophy;

pub use activity::{
    ACTIVITY_LOCALES, ACTIVITY_THEMES, ActivityLocale, ActivityTheme, CardRenderError,
    CardRenderer, SvgCardRenderer, parse_activity_locale, parse_theme as parse_activity_theme,
    render, theme_ids as activity_theme_ids,
};
pub use arcade::{
    ARCADE_FILLS, ARCADE_GAMES, ARCADE_PICKS, ARCADE_SPEED_MAX, ARCADE_SPEED_MIN, ARCADE_THEMES,
    ARCADE_VIEWS, ArcadeFill, ArcadeGame, ArcadeGameInfo, ArcadeOptions, ArcadePick, ArcadeTheme,
    ArcadeView, Choice, GAME_OPTIONS, arcade_icon, find_arcade_theme, render_arcade,
};
pub use chat::{
    AvatarSource, CHAT_LOCALES, CHAT_THEMES, ChatAvatar, ChatColors, ChatContent, ChatData,
    ChatLayout, ChatLocale, ChatMessage, ChatOptions, ChatRepo, ChatTheme, LayoutSpec,
    MAX_PER_SIDE, MAX_TEXT, Palette, default_messages, locale_list as chat_locale_list,
    parse_chat_locale, parse_messages, render_chat,
};
pub use colors::{COLOR_ROLES, ColorError, ColorScheme, Rgb};
pub use contributors::{
    CONTRIBUTORS_LOCALES, CONTRIBUTORS_THEMES, ContributorsLocale, ContributorsTheme,
    parse_contributors_locale, parse_theme as parse_contributors_theme, render_contributors,
    theme_ids as contributors_theme_ids,
};
pub use fill::{FILL_HINT, Fill, Gradient, MAX_GRADIENT_STOPS};
pub use gist::{
    GIST_CARD_WIDTH, GIST_COUNTS_QUERY, GIST_LOCALES, GIST_MAX_DESCRIPTION_LINES, GIST_THEMES,
    GistColors, GistData, GistLanguage, GistLocale, GistOptions, GistTheme, parse_gist_id,
    parse_gist_locale, render_gist,
};
pub use graph::{
    Background, GRAPH_LOCALES, GRAPH_THEMES, GraphColors, GraphError, GraphLocale, GraphOptions,
    GraphRange, GraphTheme, LabelMode, graph_dates, render_graph, render_graph_error,
};
pub use hero::{
    DEFAULT_CELLS as HERO_DEFAULT_CELLS, HERO_THEMES, HeroData, HeroOptions, HeroTheme,
    MAX_CELLS as HERO_MAX_CELLS, MIN_CELLS as HERO_MIN_CELLS, Portrait, PortraitColor,
    PortraitError, find_hero_theme, render_hero,
};
pub use languages::{
    ColorOverrides, LANGUAGE_LOCALES, LANGUAGE_THEMES, LanguageLayout, LanguageTheme,
    LanguagesLocale, LanguagesOptions, LanguagesSubject, MAX_LANGUAGES, MAX_WIDTH, MIN_WIDTH,
    StatsFormat, render_languages,
};
pub use metrics::{
    METRICS_CARDS, MetricsCard,
    achievements::{
        ACHIEVEMENT_IDS, ACHIEVEMENTS_THEMES, Achievement, AchievementsData, AchievementsOptions,
        AchievementsTheme, Display as AchievementsDisplay, MAX_LIMIT as ACHIEVEMENTS_MAX_LIMIT,
        OCTOCAT_QUERY, ORGANIZATIONS_QUERY, PACKAGES_QUERY, PROFILE_QUERY, PROJECTS_QUERY,
        RANKING_QUERY, Rank as AchievementRank, Ranking as AchievementsRanking, SPONSORS_QUERY,
        achievements, parse_achievements_theme, rank as achievement_rank,
        render_metrics_achievements, select as select_achievements,
    },
    activity::{
        Candidate as MetricsActivityCandidate, Detail as MetricsActivityDetail,
        EVENT_TYPES as METRICS_ACTIVITY_TYPES, Icon as MetricsActivityIcon,
        Line as MetricsActivityLine, MAX_DAYS as METRICS_ACTIVITY_MAX_DAYS,
        MAX_LIMIT as METRICS_ACTIVITY_MAX_LIMIT, MetricsActivityData, MetricsActivityEvent,
        MetricsActivityOptions, Span as MetricsActivitySpan,
        Visibility as MetricsActivityVisibility, render_metrics_activity,
    },
    calendar::{
        MAX_YEARS as METRICS_CALENDAR_MAX_YEARS, MetricsCalendarData, MetricsCalendarOptions,
        MetricsCalendarYear, Scale as MetricsCalendarScale, render_metrics_calendar,
    },
    code::{
        LineKind as MetricsCodeLineKind, MAX_DAYS as METRICS_CODE_MAX_DAYS,
        MAX_LINES as METRICS_CODE_MAX_LINES, MetricsCodeData, MetricsCodeLine, MetricsCodeOptions,
        MetricsCodePush, MetricsCodeSnippet, Visibility as MetricsCodeVisibility, daily_seed,
        render_metrics_code,
    },
    contributors::{
        Category as MetricsContributorsCategory, MAX_LIMIT as METRICS_CONTRIBUTORS_MAX_LIMIT,
        MetricsCategory, MetricsContributor, MetricsContributorsData, MetricsContributorsOptions,
        MetricsContributorsTally, Section as MetricsContributorsSection, glob_match,
        render_metrics_contributors,
    },
    discussions::{
        MAX_CATEGORIES_LIMIT as METRICS_DISCUSSIONS_MAX_LIMIT, MetricsDiscussionCategory,
        MetricsDiscussionsData, MetricsDiscussionsOptions, MetricsDiscussionsTally,
        render_metrics_discussions,
    },
    followup::{
        MetricsFollowupData, MetricsFollowupOptions, MetricsFollowupSection, MetricsFollowupStatus,
        MetricsIssueCounts, MetricsPullCounts, render_metrics_followup,
    },
    gists::{MetricsGistsData, MetricsGistsOptions, render_metrics_gists},
    habits::{
        MAX_DAYS as METRICS_HABITS_MAX_DAYS, MAX_FROM as METRICS_HABITS_MAX_FROM,
        MAX_LANGUAGES as METRICS_HABITS_MAX_LANGUAGES,
        MAX_UTC_OFFSET as METRICS_HABITS_MAX_UTC_OFFSET,
        MIN_UTC_OFFSET as METRICS_HABITS_MIN_UTC_OFFSET, MetricsHabitsData, MetricsHabitsLanguage,
        MetricsHabitsOptions, MetricsHabitsPush, MetricsHabitsTally,
        Visibility as MetricsHabitsVisibility, render_metrics_habits,
    },
};
pub use options::{
    CARDS, CardInfo, CardKind, CardOptions, CardSize, PeriodDays, PeriodDaysError, card_ids,
};
pub use overview::{
    OVERVIEW_LOCALES, OVERVIEW_THEMES, OverviewLocale, OverviewTheme, parse_overview_locale,
    parse_theme as parse_overview_theme, render_overview, theme_ids as overview_theme_ids,
};
pub use pin::{
    MAX_DESCRIPTION_LINES, PIN_CARD_WIDTH, PIN_LOCALES, PIN_THEMES, PinColors, PinData,
    PinLanguage, PinLocale, PinOptions, PinTheme, language_color, parse_pin_locale, render_pin,
};
pub use stats::{
    DEFAULT_LINE_HEIGHT, MAX_REPOSITORY_PAGES, NumberFormat, REPOSITORIES_QUERY, Rank, RankIcon,
    RankInput, RepoStars, RepositoriesPage, STATS_LOCALES, STATS_MAX_WIDTH, STATS_THEMES, Stat,
    StatsColors, StatsData, StatsError, StatsLocale, StatsOptions, StatsTheme, USER_QUERY,
    UserStats, calculate_rank, parse_repositories_page, parse_stats_locale, render_stats,
};
pub use streak::{
    DEFAULT_HEIGHT, DEFAULT_WIDTH, STREAK_LOCALES, STREAK_THEMES, Streak, StreakColors,
    StreakLocale, StreakMode, StreakOptions, StreakStats, StreakTheme, compute_streak,
    counted_days, parse_streak_locale, render_streak,
};
pub use style::{CardStyle, STYLE_PARAMS};
pub use trophy::{
    DEFAULT_COLUMNS as TROPHY_DEFAULT_COLUMNS, DEFAULT_ROWS as TROPHY_DEFAULT_ROWS, MAX_GRID,
    MAX_MARGIN, PANEL_SIZE, TROPHY_LOCALES, TROPHY_QUERY, TROPHY_THEMES, Trophy, TrophyData,
    TrophyLocale, TrophyOptions, TrophyRank, TrophyRepository, TrophyStats, TrophyTheme,
    find_trophy_theme, parse_trophy_locale, render_trophy, select_trophies,
};
