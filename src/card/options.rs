use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use thiserror::Error;

use super::{GRAPH_THEMES, GraphTheme, colors::ColorScheme};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CardTheme {
    #[default]
    Light,
    Dark,
    GithubDimmed,
    Dracula,
    Nord,
    TokyoNight,
    SolarizedLight,
}

impl CardTheme {
    /// The id used in the `theme` parameter: `light`, `github-dimmed`, ...
    pub fn id(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default()
    }

    pub const ALL: [Self; 7] = [
        Self::Light,
        Self::Dark,
        Self::GithubDimmed,
        Self::Dracula,
        Self::Nord,
        Self::TokyoNight,
        Self::SolarizedLight,
    ];
}

/// The themes of [`GRAPH_THEMES`] that a repository card has no copy of, in
/// list order. A card that shares the graph's themes offers them besides its
/// own.
pub fn graph_only_themes() -> impl Iterator<Item = &'static GraphTheme> {
    GRAPH_THEMES
        .iter()
        .filter(|theme| !CardTheme::ALL.iter().any(|own| own.id() == theme.id))
}

/// Reads the `theme` of a repository card: one of its own, or else a graph
/// theme if the card [shares them](CardKind::shares_graph_themes). The pair is
/// the card theme and, for a graph theme, that theme.
pub fn parse_card_theme(kind: CardKind, value: &str) -> Option<(CardTheme, Option<GraphTheme>)> {
    let value = value.trim();
    if let Ok(own) =
        serde_json::from_value::<CardTheme>(serde_json::Value::String(value.to_owned()))
    {
        return Some((own, None));
    }
    if !kind.shares_graph_themes() {
        return None;
    }
    // The graph reads ids forgivingly (`Tokyo_Night`). A theme the card has
    // itself still comes from the card, so no theme changes colors.
    let theme = *graph_only_themes()
        .find(|theme| Some(theme.id) == GraphTheme::parse(value).map(|g| g.id))?;
    Some((CardTheme::default(), Some(theme)))
}

/// `light, dark, ...` for the error message of a bad `theme`.
pub fn card_theme_ids(kind: CardKind) -> String {
    let mut ids: Vec<String> = CardTheme::ALL.iter().map(|theme| theme.id()).collect();
    if kind.shares_graph_themes() {
        ids.extend(graph_only_themes().map(|theme| theme.id.to_owned()));
    }
    ids.join(", ")
}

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
}

impl CardKind {
    /// True while the card has no theme list of its own to add to, so it also
    /// offers the themes of [`GRAPH_THEMES`]. Set a kind to `false` here once
    /// it has its own list, and it stops following the graph.
    pub const fn shares_graph_themes(self) -> bool {
        // The graph is the list the others follow. The languages card has its
        // own (`LANGUAGE_THEMES`), and so does the streak card (`STREAK_THEMES`).
        !matches!(
            self,
            Self::Activity | Self::Graph | Self::Languages | Self::Overview | Self::Streak
        )
    }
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
    /// Theme of the repository cards. The graph card ignores it and reads
    /// [`super::GraphOptions::theme`].
    #[serde(default)]
    pub theme: CardTheme,
    /// A graph theme the card has no copy of (see [`graph_only_themes`]).
    /// When set it is used instead of `theme`.
    #[serde(skip)]
    pub shared_theme: Option<GraphTheme>,
    #[serde(default)]
    pub size: CardSize,
    #[serde(default)]
    pub period: PeriodDays,
    /// Custom colors. When set, they replace the colors of `theme`.
    /// Position decides the role, see [`ColorScheme`].
    #[serde(default)]
    pub colors: Option<ColorScheme>,
    /// Play the entrance and looping animations. Viewers with
    /// `prefers-reduced-motion` see the finished card either way.
    #[serde(default = "animate_default")]
    pub animate: bool,
}

fn animate_default() -> bool {
    true
}

impl Default for CardOptions {
    fn default() -> Self {
        Self {
            kind: CardKind::default(),
            theme: CardTheme::default(),
            shared_theme: None,
            size: CardSize::default(),
            period: PeriodDays::default(),
            colors: None,
            animate: true,
        }
    }
}
