//! Options of the stats card, read from a URL query or the `stats_options`
//! action input. The names follow
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats).
//!
//! | Name | Meaning | Default |
//! |------|---------|---------|
//! | `theme` | One of the card's own themes, see [`super::STATS_THEMES`] | `default` |
//! | `hide` | Stats to leave out, comma separated: `stars`, `commits`, `prs`, `issues`, `contribs` and the optional ones below | none |
//! | `show` | Optional stats to add, comma separated: `reviews`, `prs_merged`, `prs_merged_percentage`, `discussions_started`, `discussions_answered` | none |
//! | `show_icons` | An icon in front of each stat | `false` |
//! | `hide_title`, `hide_border`, `hide_rank` | Leave the title, the border or the rank circle out | `false` |
//! | `include_all_commits` | Count every commit ever, not only those of the last year | `false` |
//! | `commits_year` | Count the commits of one year (2005 or later) | the last year |
//! | `exclude_repo` | Repositories whose stars are left out, comma separated | none |
//! | `line_height` | Pixels between two stats, 1 to 200 | 25 |
//! | `card_width` | Width in pixels, never below what the content needs | fits the content |
//! | `text_bold` | Bold labels and values | `true` |
//! | `border_radius` | Corner radius, 0 to 50 | 4.5 |
//! | `custom_title` | Replaces the title | `<name>'s GitHub Stats` |
//! | `number_format` | `short` (`1.2k`) or `long` (`1234`) | `short` |
//! | `number_precision` | Decimals of a short number, 0 to 2 | automatic |
//! | `rank_icon` | `default` (the letter), `github` or `percentile` | `default` |
//! | `locale` | Only `en` is available | `en` |
//! | `title_color`, `ring_color`, `icon_color`, `text_color`, `bg_color`, `border_color` | Replace one color of the theme: hex (3, 4, 6 or 8 digits). `bg_color` can be a gradient `angle,hex,hex` | theme |
//!
//! `animate` and `disable_animations` are read with the other cards' options
//! (see [`crate::card::CardOptions`]), not here.

use super::theme::StatsTheme;
use crate::params::{ParamError, invalid};

/// Card width never goes above this, in pixels.
pub const MAX_WIDTH: u32 = 2_000;
/// The default pixels between two stats.
pub const DEFAULT_LINE_HEIGHT: u32 = 25;

/// Longest `custom_title`, in characters.
const MAX_TITLE: usize = 60;
/// Most repositories `exclude_repo` takes.
const MAX_EXCLUDED: usize = 100;

/// A line of the card.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Stat {
    Stars,
    Commits,
    Prs,
    PrsMerged,
    PrsMergedPercentage,
    Reviews,
    Issues,
    DiscussionsStarted,
    DiscussionsAnswered,
    Contribs,
}

impl Stat {
    /// Every stat in the order the card lists them.
    pub const ALL: [Self; 10] = [
        Self::Stars,
        Self::Commits,
        Self::Prs,
        Self::PrsMerged,
        Self::PrsMergedPercentage,
        Self::Reviews,
        Self::Issues,
        Self::DiscussionsStarted,
        Self::DiscussionsAnswered,
        Self::Contribs,
    ];

    /// The stats that show only when `show` asks for them.
    pub const OPTIONAL: [Self; 5] = [
        Self::PrsMerged,
        Self::PrsMergedPercentage,
        Self::Reviews,
        Self::DiscussionsStarted,
        Self::DiscussionsAnswered,
    ];

    /// The name used in `hide` and `show`, and in `data-testid`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Stars => "stars",
            Self::Commits => "commits",
            Self::Prs => "prs",
            Self::PrsMerged => "prs_merged",
            Self::PrsMergedPercentage => "prs_merged_percentage",
            Self::Reviews => "reviews",
            Self::Issues => "issues",
            Self::DiscussionsStarted => "discussions_started",
            Self::DiscussionsAnswered => "discussions_answered",
            Self::Contribs => "contribs",
        }
    }

    pub fn is_optional(self) -> bool {
        Self::OPTIONAL.contains(&self)
    }

    fn parse(value: &str) -> Option<Self> {
        let wanted = value.trim().to_ascii_lowercase().replace('-', "_");
        Self::ALL.into_iter().find(|stat| stat.id() == wanted)
    }

    fn id_list(list: &[Self]) -> String {
        list.iter()
            .map(|stat| stat.id())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NumberFormat {
    /// `1.2k`
    #[default]
    Short,
    /// `1234`
    Long,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RankIcon {
    /// The level: `S`, `A+`, ... `C`.
    #[default]
    Default,
    /// The GitHub logo.
    Github,
    /// `Top 12.5%`.
    Percentile,
}

/// Colors given in the query. Each replaces that color of the theme. Values
/// are CSS text that is safe to put in an SVG attribute.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StatsColors {
    pub title: Option<String>,
    pub ring: Option<String>,
    pub icon: Option<String>,
    pub text: Option<String>,
    pub background: Option<String>,
    pub border: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StatsOptions {
    pub theme: StatsTheme,
    pub hide: Vec<Stat>,
    pub show: Vec<Stat>,
    pub show_icons: bool,
    pub hide_title: bool,
    pub hide_border: bool,
    pub hide_rank: bool,
    pub include_all_commits: bool,
    pub commits_year: Option<i32>,
    pub exclude_repo: Vec<String>,
    pub line_height: u32,
    width: Option<u32>,
    pub text_bold: bool,
    pub border_radius: f64,
    pub custom_title: Option<String>,
    pub number_format: NumberFormat,
    pub number_precision: Option<u8>,
    pub rank_icon: RankIcon,
    pub colors: StatsColors,
}

impl Default for StatsOptions {
    fn default() -> Self {
        Self {
            theme: StatsTheme::default(),
            hide: Vec::new(),
            show: Vec::new(),
            show_icons: false,
            hide_title: false,
            hide_border: false,
            hide_rank: false,
            include_all_commits: false,
            commits_year: None,
            exclude_repo: Vec::new(),
            line_height: DEFAULT_LINE_HEIGHT,
            width: None,
            text_bold: true,
            border_radius: 4.5,
            custom_title: None,
            number_format: NumberFormat::default(),
            number_precision: None,
            rank_icon: RankIcon::default(),
            colors: StatsColors::default(),
        }
    }
}

fn flag(name: &'static str, value: &str) -> Result<bool, ParamError> {
    crate::params::parse_bool(name, value)
}

/// A color as CSS text, or `None` when it is not one the card accepts. Hex
/// colors of 3, 4, 6 or 8 digits (with or without `#`) are accepted, and so is
/// a gradient `angle,hex,hex,...` when `gradient` is true.
fn css_color(value: &str, gradient: bool) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    let hex = value.strip_prefix('#').unwrap_or(&value);
    if matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(normalize_hex(hex));
    }
    if gradient {
        let mut parts = value.split(',');
        let angle = parts.next()?;
        let digits = angle.strip_prefix('-').unwrap_or(angle);
        if digits.is_empty() || digits.len() > 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let stops: Vec<&str> = parts.collect();
        let valid = stops.len() >= 2
            && stops.len() <= 8
            && stops.iter().all(|stop| {
                matches!(stop.len(), 3 | 4 | 6 | 8) && stop.bytes().all(|b| b.is_ascii_hexdigit())
            });
        return valid.then_some(value);
    }
    None
}

/// `rgb`, `rgba`, `rrggbb` or `rrggbbaa` as `#rrggbb`, `rgba(...)` or
/// `transparent`.
fn normalize_hex(hex: &str) -> String {
    let full: String = if hex.len() <= 4 {
        hex.chars().flat_map(|c| [c, c]).collect()
    } else {
        hex.to_owned()
    };
    if full.len() == 8 {
        let byte =
            |range: std::ops::Range<usize>| u8::from_str_radix(&full[range], 16).unwrap_or(0);
        let alpha = byte(6..8);
        if alpha == 0 {
            return "transparent".to_owned();
        }
        return format!(
            "rgba({},{},{},{:.2})",
            byte(0..2),
            byte(2..4),
            byte(4..6),
            f64::from(alpha) / 255.0
        );
    }
    format!("#{full}")
}

fn stat_list(
    name: &'static str,
    value: &str,
    allowed: &[Stat],
    hint: &str,
) -> Result<Vec<Stat>, ParamError> {
    let mut list = Vec::new();
    for item in value.split(',').filter(|item| !item.trim().is_empty()) {
        let stat = Stat::parse(item)
            .filter(|stat| allowed.contains(stat))
            .ok_or_else(|| invalid(name, item, hint))?;
        if !list.contains(&stat) {
            list.push(stat);
        }
    }
    Ok(list)
}

impl StatsOptions {
    /// Whether `stat` is a line of the card: the default ones unless hidden,
    /// the optional ones when `show` names them and `hide` does not.
    pub fn shows(&self, stat: Stat) -> bool {
        if self.hide.contains(&stat) {
            return false;
        }
        !stat.is_optional() || self.show.contains(&stat)
    }

    /// The width asked for, if any. The renderer raises it to what the
    /// content needs.
    pub fn requested_width(&self) -> Option<u32> {
        self.width
    }

    /// Reads a URL query string such as `theme=radical&show_icons=true`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        Self::from_pairs(form_urlencoded::parse(query.as_bytes()))
    }

    /// Reads the parameters. Names are case-insensitive, empty values count as
    /// unset and names this card does not know are ignored, so `user`,
    /// `animate` and cache-busting parameters can sit in the same query.
    pub fn from_pairs<I, K, V>(pairs: I) -> Result<Self, ParamError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut options = Self::default();
        for (key, value) in pairs {
            let value = value.as_ref().trim();
            if value.is_empty() {
                continue;
            }
            let name = key.as_ref().to_ascii_lowercase();
            match name.as_str() {
                "theme" => {
                    options.theme = StatsTheme::parse(value).ok_or_else(|| {
                        invalid("theme", value, &format!("use {}", StatsTheme::id_list()))
                    })?;
                }
                "hide" => {
                    let hint = format!("use {}", Stat::id_list(&Stat::ALL));
                    options.hide = stat_list("hide", value, &Stat::ALL, &hint)?;
                }
                "show" => {
                    let hint = format!("use {}", Stat::id_list(&Stat::OPTIONAL));
                    options.show = stat_list("show", value, &Stat::OPTIONAL, &hint)?;
                }
                "show_icons" => options.show_icons = flag("show_icons", value)?,
                "hide_title" => options.hide_title = flag("hide_title", value)?,
                "hide_border" => options.hide_border = flag("hide_border", value)?,
                "hide_rank" => options.hide_rank = flag("hide_rank", value)?,
                "include_all_commits" => {
                    options.include_all_commits = flag("include_all_commits", value)?;
                }
                "commits_year" => {
                    let year = value
                        .parse::<i32>()
                        .ok()
                        .filter(|year| (2005..=2100).contains(year))
                        .ok_or_else(|| invalid("commits_year", value, "use a year such as 2024"))?;
                    options.commits_year = Some(year);
                }
                "exclude_repo" => {
                    options.exclude_repo = value
                        .split(',')
                        .map(str::trim)
                        .filter(|repo| !repo.is_empty())
                        .take(MAX_EXCLUDED)
                        .map(str::to_owned)
                        .collect();
                }
                "line_height" => {
                    options.line_height = value
                        .parse::<u32>()
                        .ok()
                        .filter(|height| (1..=200).contains(height))
                        .ok_or_else(|| {
                            invalid("line_height", value, "use a number of pixels from 1 to 200")
                        })?;
                }
                "card_width" => {
                    options.width = Some(
                        value
                            .parse::<u32>()
                            .map_err(|_| {
                                invalid("card_width", value, "use a number of pixels, such as 500")
                            })?
                            .min(MAX_WIDTH),
                    );
                }
                "text_bold" => options.text_bold = flag("text_bold", value)?,
                "border_radius" => {
                    options.border_radius = value
                        .parse::<f64>()
                        .ok()
                        .filter(|radius| radius.is_finite() && (0.0..=50.0).contains(radius))
                        .ok_or_else(|| {
                            invalid("border_radius", value, "use a number from 0 to 50")
                        })?;
                }
                "custom_title" => {
                    options.custom_title = Some(value.chars().take(MAX_TITLE).collect());
                }
                "number_format" => {
                    options.number_format = match value.to_ascii_lowercase().as_str() {
                        "short" => NumberFormat::Short,
                        "long" => NumberFormat::Long,
                        _ => return Err(invalid("number_format", value, "use short or long")),
                    };
                }
                "number_precision" => {
                    options.number_precision = Some(
                        value
                            .parse::<i64>()
                            .map_err(|_| {
                                invalid("number_precision", value, "use a number from 0 to 2")
                            })?
                            .clamp(0, 2) as u8,
                    );
                }
                "rank_icon" => {
                    options.rank_icon = match value.to_ascii_lowercase().as_str() {
                        "default" => RankIcon::Default,
                        "github" => RankIcon::Github,
                        "percentile" => RankIcon::Percentile,
                        _ => {
                            return Err(invalid(
                                "rank_icon",
                                value,
                                "use default, github or percentile",
                            ));
                        }
                    };
                }
                "locale" => {
                    if !value.eq_ignore_ascii_case("en") {
                        return Err(invalid("locale", value, "only en is available"));
                    }
                }
                other => {
                    let colors = &mut options.colors;
                    let (slot, gradient, label) = match other {
                        "title_color" => (&mut colors.title, false, "title_color"),
                        "ring_color" => (&mut colors.ring, false, "ring_color"),
                        "icon_color" => (&mut colors.icon, false, "icon_color"),
                        "text_color" => (&mut colors.text, false, "text_color"),
                        "bg_color" => (&mut colors.background, true, "bg_color"),
                        "border_color" => (&mut colors.border, false, "border_color"),
                        _ => continue,
                    };
                    let hint = if gradient {
                        "use hex such as 0d1117, or a gradient angle,hex,hex"
                    } else {
                        "use hex such as ff8800"
                    };
                    *slot = Some(
                        css_color(value, gradient).ok_or_else(|| invalid(label, value, hint))?,
                    );
                }
            }
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(query: &str) -> StatsOptions {
        StatsOptions::from_query(query).unwrap()
    }

    #[test]
    fn nothing_given_is_the_default() {
        assert_eq!(parse(""), StatsOptions::default());
        assert_eq!(
            parse("user=octocat&animate=false&size=large&v=2&theme="),
            StatsOptions::default()
        );
        let options = StatsOptions::default();
        assert_eq!(options.line_height, 25);
        assert!(options.text_bold && !options.show_icons);
        assert!(options.shows(Stat::Stars) && !options.shows(Stat::Reviews));
    }

    #[test]
    fn theme_is_read_from_its_own_list() {
        assert_eq!(parse("theme=Radical").theme.id, "radical");
        assert_eq!(parse("theme=github_dark").theme.id, "github-dark");
        let error = StatsOptions::from_query("theme=nope")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("nope") && error.contains("radical"),
            "{error}"
        );
    }

    #[test]
    fn hide_and_show_take_lists() {
        let options = parse("hide=stars,Issues&show=reviews,prs_merged");
        assert_eq!(options.hide, [Stat::Stars, Stat::Issues]);
        assert_eq!(options.show, [Stat::Reviews, Stat::PrsMerged]);
        assert!(!options.shows(Stat::Stars) && options.shows(Stat::Reviews));
        // hide wins over show
        assert!(!parse("hide=reviews&show=reviews").shows(Stat::Reviews));
        assert!(StatsOptions::from_query("hide=nope").is_err());
        // only the optional stats can be shown
        assert!(StatsOptions::from_query("show=stars").is_err());
    }

    #[test]
    fn numbers_are_checked() {
        assert_eq!(parse("line_height=30").line_height, 30);
        assert!(StatsOptions::from_query("line_height=0").is_err());
        assert!(StatsOptions::from_query("line_height=abc").is_err());
        assert_eq!(parse("card_width=99999").requested_width(), Some(MAX_WIDTH));
        assert_eq!(parse("commits_year=2024").commits_year, Some(2024));
        assert!(StatsOptions::from_query("commits_year=1800").is_err());
        assert_eq!(parse("number_precision=9").number_precision, Some(2));
        assert!(StatsOptions::from_query("border_radius=80").is_err());
    }

    #[test]
    fn choices_are_checked() {
        assert_eq!(
            parse("number_format=LONG").number_format,
            NumberFormat::Long
        );
        assert!(StatsOptions::from_query("number_format=huge").is_err());
        assert_eq!(parse("rank_icon=github").rank_icon, RankIcon::Github);
        assert!(StatsOptions::from_query("rank_icon=star").is_err());
        assert!(StatsOptions::from_query("locale=de").is_err());
        assert!(StatsOptions::from_query("locale=en").is_ok());
        assert!(StatsOptions::from_query("show_icons=maybe").is_err());
    }

    #[test]
    fn exclude_repo_keeps_the_case() {
        assert_eq!(
            parse("exclude_repo=Foo, bar ,,baz").exclude_repo,
            ["Foo", "bar", "baz"]
        );
    }

    #[test]
    fn colors_are_normalized_and_checked() {
        let options = parse("title_color=FFF&bg_color=ffffff00&ring_color=%23ff8800");
        assert_eq!(options.colors.title.as_deref(), Some("#ffffff"));
        assert_eq!(options.colors.background.as_deref(), Some("transparent"));
        assert_eq!(options.colors.ring.as_deref(), Some("#ff8800"));
        assert_eq!(
            parse("bg_color=35,4158d0,c850c0")
                .colors
                .background
                .as_deref(),
            Some("35,4158d0,c850c0")
        );
        assert!(StatsOptions::from_query("title_color=red").is_err());
        assert!(StatsOptions::from_query("title_color=1,2,3").is_err());
        assert!(StatsOptions::from_query("bg_color=35,4158d0").is_err());
    }
}
