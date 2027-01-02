use serde::{Deserialize, Deserializer, de::Error as _};
use thiserror::Error;

use super::{colors::ColorScheme, style::CardStyle};

/// Which card to draw.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum CardKind {
    /// Issues, pull requests, pushes and top contributors (the original card).
    #[default]
    Activity,
    /// Language breakdown by bytes of code.
    Languages,
    /// Ranked contributors with a bar per person.
    Contributors,
    /// Stars, forks, issues, license, last push and latest release.
    Overview,
    /// Line graph of daily contributions. See [`super::GraphOptions`].
    Graph,
    /// Total contributions, current streak and longest streak of a user.
    Streak,
    /// Stars, commits, pull requests, issues, contributions and a rank of a user.
    Stats,
    /// One repository with its description, language, stars and forks.
    Pin,
    /// One gist with its description, language, stars and forks.
    Gist,
    /// A row of trophies ranked from a user's activity.
    Trophy,
    /// A profile photo as a mosaic, the name as a dot banner, the bio and the city.
    Hero,
    /// The contribution calendar played as a game. See [`super::ArcadeOptions`].
    Arcade,
    /// A user's profile told as a chat in the look of WhatsApp, iMessage, ...
    Chat,
    /// The achievements card of lowlighter/metrics.
    #[serde(rename = "metrics_achievements")]
    MetricsAchievements,
    /// The activity card of lowlighter/metrics.
    #[serde(rename = "metrics_activity")]
    MetricsActivity,
    /// The calendar card of lowlighter/metrics.
    #[serde(rename = "metrics_calendar")]
    MetricsCalendar,
    /// The code snippet card of lowlighter/metrics.
    #[serde(rename = "metrics_code")]
    MetricsCode,
    /// The contributors card of lowlighter/metrics.
    #[serde(rename = "metrics_contributors")]
    MetricsContributors,
    /// The discussions card of lowlighter/metrics.
    #[serde(rename = "metrics_discussions")]
    MetricsDiscussions,
    /// The follow-up card of lowlighter/metrics.
    #[serde(rename = "metrics_followup")]
    MetricsFollowup,
    /// The gists card of lowlighter/metrics.
    #[serde(rename = "metrics_gists")]
    MetricsGists,
    /// The coding habits card of lowlighter/metrics.
    #[serde(rename = "metrics_habits")]
    MetricsHabits,
}

/// One card: its id (`card=`), the name in the top bar and its route on the server.
#[derive(Clone, Copy, Debug)]
pub struct CardInfo {
    pub kind: CardKind,
    pub id: &'static str,
    pub name: &'static str,
    pub route: &'static str,
}

const fn info(
    kind: CardKind,
    id: &'static str,
    name: &'static str,
    route: &'static str,
) -> CardInfo {
    CardInfo {
        kind,
        id,
        name,
        route,
    }
}

/// Every card, in the order of the top bar.
pub const CARDS: [CardInfo; 22] = [
    info(CardKind::Graph, "graph", "Graph", "/"),
    info(CardKind::Languages, "languages", "Languages", "/languages"),
    info(CardKind::Overview, "overview", "Overview", "/overview"),
    info(CardKind::Activity, "activity", "Activity", "/activity"),
    info(
        CardKind::Contributors,
        "contributors",
        "Contributors",
        "/contributors",
    ),
    info(CardKind::Streak, "streak", "Streak", "/streak"),
    info(CardKind::Stats, "stats", "Stats", "/stats"),
    info(CardKind::Pin, "pin", "Pin", "/pin"),
    info(CardKind::Gist, "gist", "Gist", "/gist"),
    info(CardKind::Trophy, "trophy", "Trophy", "/trophy"),
    info(CardKind::Hero, "hero", "Hero", "/hero"),
    info(CardKind::Arcade, "arcade", "Arcade", "/arcade"),
    info(CardKind::Chat, "chat", "Chat", "/chat"),
    info(
        CardKind::MetricsAchievements,
        "metrics_achievements",
        "Achievements",
        "/metrics/achievements",
    ),
    info(
        CardKind::MetricsActivity,
        "metrics_activity",
        "Activity",
        "/metrics/activity",
    ),
    info(
        CardKind::MetricsCalendar,
        "metrics_calendar",
        "Calendar",
        "/metrics/calendar",
    ),
    info(
        CardKind::MetricsCode,
        "metrics_code",
        "Code",
        "/metrics/code",
    ),
    info(
        CardKind::MetricsContributors,
        "metrics_contributors",
        "Contributors",
        "/metrics/contributors",
    ),
    info(
        CardKind::MetricsDiscussions,
        "metrics_discussions",
        "Discussions",
        "/metrics/discussions",
    ),
    info(
        CardKind::MetricsFollowup,
        "metrics_followup",
        "Follow-up",
        "/metrics/followup",
    ),
    info(
        CardKind::MetricsGists,
        "metrics_gists",
        "Gists",
        "/metrics/gists",
    ),
    info(
        CardKind::MetricsHabits,
        "metrics_habits",
        "Coding habits",
        "/metrics/habits",
    ),
];

/// Every card id, as `a, b or c`.
pub fn card_ids() -> String {
    let ids: Vec<_> = CARDS.iter().map(|card| card.id).collect();
    let (last, rest) = ids.split_last().expect("there are cards");
    format!("{} or {last}", rest.join(", "))
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CardSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl CardSize {
    pub fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Small => (610, 239),
            Self::Medium => (814, 318),
            Self::Large => (1_221, 477),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct PeriodDays(u16);

impl PeriodDays {
    pub const SEVEN: Self = Self(7);
    pub const FOURTEEN: Self = Self(14);
    pub const THIRTY: Self = Self(30);
    pub const NINETY: Self = Self(90);
    pub const ONE_EIGHTY: Self = Self(180);
    pub const YEAR: Self = Self(365);

    pub fn get(self) -> usize {
        usize::from(self.0)
    }

    pub(super) fn comparison_label(self) -> &'static str {
        match self {
            Self::SEVEN => "past 7 days",
            Self::FOURTEEN => "past 14 days",
            Self::THIRTY => "past month",
            Self::NINETY => "past 90 days",
            Self::ONE_EIGHTY => "past 180 days",
            Self::YEAR => "past year",
            _ => unreachable!("PeriodDays can only contain a validated period"),
        }
    }
}

impl Default for PeriodDays {
    fn default() -> Self {
        Self::THIRTY
    }
}

impl TryFrom<u16> for PeriodDays {
    type Error = PeriodDaysError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            7 => Ok(Self::SEVEN),
            14 => Ok(Self::FOURTEEN),
            30 => Ok(Self::THIRTY),
            90 => Ok(Self::NINETY),
            180 => Ok(Self::ONE_EIGHTY),
            365 => Ok(Self::YEAR),
            _ => Err(PeriodDaysError(value)),
        }
    }
}

impl<'de> Deserialize<'de> for PeriodDays {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::try_from(u16::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
#[error("period must be 7, 14, 30, 90, 180, or 365 days, got {0}")]
pub struct PeriodDaysError(u16);

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
pub struct CardOptions {
    #[serde(default)]
    pub kind: CardKind,
    #[serde(default)]
    pub size: CardSize,
    #[serde(default)]
    pub period: PeriodDays,
    /// Custom colors. When set, they replace the colors of the card's theme.
    /// Position decides the role, see [`ColorScheme`].
    #[serde(default)]
    pub colors: Option<ColorScheme>,
    /// Colors set one by one (the Advanced options of the activity,
    /// contributors and overview cards). Each replaces that color of the
    /// theme or of `colors`.
    #[serde(skip)]
    pub style: CardStyle,
    /// The language of the activity and overview cards, an id from their
    /// `locale.rs`.
    #[serde(skip, default = "default_locale")]
    pub locale: &'static str,
    /// Play the entrance and looping animations. Viewers with
    /// `prefers-reduced-motion` see the finished card either way.
    #[serde(default = "animate_default")]
    pub animate: bool,
}

fn animate_default() -> bool {
    true
}

fn default_locale() -> &'static str {
    "en"
}

impl Default for CardOptions {
    fn default() -> Self {
        Self {
            kind: CardKind::default(),
            size: CardSize::default(),
            period: PeriodDays::default(),
            colors: None,
            style: CardStyle::default(),
            locale: default_locale(),
            animate: true,
        }
    }
}
