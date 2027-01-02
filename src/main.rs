use std::{env, fs, path::PathBuf, process::ExitCode};

use anyhow::{Context, Result, bail};
use chrono::Utc;
use repobeats::{
    card::{
        ARCADE_GAMES, AchievementsOptions, ActivityTheme, ArcadeOptions, CARDS, CardKind,
        CardOptions, CardRenderer, CardSize, CardStyle, ChatOptions, ColorScheme,
        ContributorsTheme, GistOptions, GraphOptions, HeroOptions, LanguagesOptions,
        LanguagesSubject, MetricsActivityOptions, MetricsActivityVisibility,
        MetricsCalendarOptions, MetricsCodeOptions, MetricsCodeVisibility,
        MetricsContributorsOptions, MetricsDiscussionsOptions, MetricsFollowupOptions,
        MetricsGistsOptions, MetricsHabitsOptions, OverviewTheme, PeriodDays, PinOptions,
        StatsOptions, StreakOptions, SvgCardRenderer, TrophyOptions, activity_theme_ids, card_ids,
        compute_streak, contributors_theme_ids, graph_dates, overview_theme_ids,
        parse_activity_locale, parse_activity_theme, parse_contributors_locale,
        parse_contributors_theme, parse_gist_id, parse_overview_locale, parse_overview_theme,
        render_arcade, render_chat, render_contributors, render_gist, render_graph, render_hero,
        render_languages, render_metrics_achievements, render_metrics_activity,
        render_metrics_calendar, render_metrics_code, render_metrics_contributors,
        render_metrics_discussions, render_metrics_followup, render_metrics_gists,
        render_metrics_habits, render_overview, render_pin, render_stats, render_streak,
        render_trophy,
    },
    collector::Collector,
    domain::{RepositoryName, parse_username},
};

const USAGE: &str = "\
repobeats: write a GitHub repository activity card to an SVG file.

Usage: repobeats [--repo OWNER/NAME] [--user OWNER]
                 [--card {cards}]
                 [--theme light|dark|github-dimmed|dracula|nord|tokyo-night|solarized-light|
                          aurora|neon-nights|sunset|emerald|ultraviolet|
                          cyber-lime|crimson|gold-rush|bubblegum|mint-fresh|
                          sky-pop|citrus]
                 [--size small|medium|large] [--period 7|14|30|90|180|365]
                 [--colors \"#bg,#primary,#secondary,#text[,#tertiary]\"]
                 [--animate true|false]
                 [--streak-options \"theme=radical&mode=weekly\"]
                 [--stats-options \"theme=radical&show_icons=true\"]
                 [--pin-options \"theme=radical&show_owner=true\"]
                 [--style-options \"bg_color=45,0d1117,161b22&title_color=ff7b72\"]
                 (locale=de in any card's options, such as --pin-options or --streak-options, translates the card)
                 [--gist-id GIST_ID] [--gist-options \"theme=radical&show_owner=true\"]
                 [--metrics-achievements-options \"display=compact&threshold=C\"]
                 [--metrics-activity-options \"limit=5&filter=push,pr\"]
                 [--metrics-calendar-options \"limit=3&scale=accent\"]
                 [--metrics-contributors-options QUERY] [--metrics-discussions-options QUERY] [--metrics-followup-options QUERY] [--metrics-gists-options QUERY] [--metrics-habits-options QUERY] [--metrics-code-options \"lines=20&languages=rust\"]
                 [--trophy-options \"theme=onedark&column=4\"]
                 [--hero-options \"theme=ember&portrait_color=original\"] [--hero-image PHOTO]
                 [--arcade-options \"game=crane&view=3d\"]
                 [--chat-options \"layout=whatsapp&theme=dark&locale=hi\"]
                 [--chat-messages MESSAGES] [--chat-file chat.json]
                 [--graph-options \"days=31&area=true&line=58a6ff\"]
                 [--filename FILE.svg] [--max-pages N]

Token (optional for public repositories) is read from REPOBEATS_TOKEN,
then GITHUB_TOKEN. If --repo is omitted, GITHUB_REPOSITORY is used.
Every option can also be set with a REPOBEATS_<NAME> environment variable.

--colors takes 4 or 5 hex codes. The position decides the role and replaces --theme:
  [0] background   card background (or `transparent`); panels and borders derive from it
  [1] primary      titles, header icon and strip, Issues series, contributor names and bars
  [2] secondary    Pull Requests series
  [3] text         values and labels; muted text derives from it
  [4] tertiary     Pushes series (optional, derived from primary when omitted)
Example: --colors \"#0d1117,#58a6ff,#bc8cff,#e6edf3,#f78166\"
--animate false writes a static card (animations are on by default).

--card languages draws the languages of one repository (--repo OWNER/NAME) or,
with only --user, of all the repositories that user owns (a token is needed).
It has its own themes, the list of github-readme-stats (default, radical,
tokyonight, dracula, ...). Extra options go in --languages-options as a URL
query string (theme, layout=normal|compact|donut|donut-vertical|pie,
langs_count, hide, hide_progress, stats_format, card_width, hide_title,
hide_border, border_radius, title_color, text_color, bg_color, border_color,
exclude_repo, size_weight, count_weight, custom_title).

--card streak draws total contributions, the current streak and the longest
streak of a GitHub profile (needs --user and a token). It has its own themes,
the list of github-readme-streak-stats (default, radical, tokyonight, ...).
Extra options go in --streak-options as a URL query string (theme, mode=daily|
weekly, starting_year, exclude_days, hide_total_contributions,
hide_current_streak, hide_longest_streak, short_numbers, card_width,
card_height, hide_border, border_radius, date_format, background, border,
stroke, ring, fire, currStreakNum, sideNums, currStreakLabel, sideLabels,
dates, excludeDaysLabel).

--card stats draws the stars, commits, pull requests, issues, contributions and
the rank of a GitHub profile (needs --user and a token). It has its own themes,
the list of github-readme-stats (default, radical, tokyonight, ...). Extra
options go in --stats-options as a URL query string (theme, hide, show,
show_icons, hide_title, hide_border, hide_rank, include_all_commits,
commits_year, exclude_repo, line_height, card_width, text_bold, border_radius,
custom_title, number_format, number_precision, rank_icon, title_color,
ring_color, icon_color, text_color, bg_color, border_color).

--card pin draws one repository (--repo OWNER/NAME) with its description,
language, stars and forks, like the pin card of github-readme-stats. It works
without a token for a public repository. It has its own themes, the list of
github-readme-stats (default-repocard, radical, tokyonight, ...). Extra options
go in --pin-options as a URL query string (theme, show_owner, hide_border,
description_lines_count, border_radius, locale, title_color, icon_color,
text_color, bg_color, border_color).

--card activity, contributors and overview take the colors of their parts in
--style-options, a URL query string: bg_color (hex, transparent, or a gradient
angle,hex,hex), locale (activity and overview), border_color, panel_color, title_color, text_color, muted_color,
primary_color, secondary_color, tertiary_color. Each replaces that color of the
theme (or of --colors).

--card gist draws one gist (--gist-id GIST_ID, the hex id in the gist's URL) with
its description, main language, stars and forks, like the gist card of
github-readme-stats. It works without a token for a public gist, but the star
count comes from GraphQL, so without a token the card has no stars (and the
fork count is what the REST answer lists). A secret gist gets no card. It has
its own themes, the list of github-readme-stats (default, radical, tokyonight,
...). Extra options go in --gist-options as a URL query string (theme,
show_owner, hide_border, border_radius, locale, title_color, icon_color,
text_color, bg_color, border_color).

--card trophy draws ranked trophies for the stars, commits, followers, issues,
pull requests, repositories, reviews and account age of a GitHub profile (needs
--user and a token), like github-profile-trophy. It has its own themes
(default, onedark, dracula, ...). Extra options go in --trophy-options as a URL
query string (theme, column, row, margin-w, margin-h, no-bg, no-frame, title,
rank).

--card hero draws a profile card: the photo as a mosaic of cells that follows
the real image, the name as a dot-matrix banner, the bio and the city (needs
--user; a token is optional for a public profile). It has its own themes
(ember, matrix, ice, violet, mono). Extra options go in --hero-options as a URL
query string (theme, accent, name, description, location, portrait_color=theme|
original, cells, hide_portrait, hide_border). --hero-image PHOTO uses a local
PNG, JPEG, GIF or WebP file instead of the profile photo.

--card arcade plays the contribution calendar of a GitHub profile as a game
(needs --user and a token): {game_names}.
It has its own themes (dark, light, auto, halloween, ocean, neon, dracula,
github, github-dark, github-halloween, github-halloween-dark, dracula-green). Extra
options go in --arcade-options as a URL query string (game={games},
view=flat|3d, theme, speed, fill=layers|columns|weeks, seed, hide_border). view=3d is
for the crane only.

--card chat tells a GitHub profile (--user, no token needed) as a chat in the look
of a chat app. The name, avatar and, unless you write it, the conversation come
from the profile. Extra options go in --chat-options as a URL query string
(layout=default|whatsapp|imessage|instagram|telegram|messenger, theme=dark|
light|dracula|nord|..., locale, name, status, label, avatar=none|https://...,
show_time, show_input, time, width, hide_border, border_radius, bg_color,
header_color, text_color, sent_color, sent_text_color, recv_color,
accent_color). --chat-messages writes the conversation, up to 5 messages per
side: a line starting with `<` is the visitor, one starting with `>` is you.
--chat-file reads the same from a JSON file, with a translation per locale.

--card graph draws the contribution line graph of a GitHub profile (the daily
counts on the user's contribution calendar). It takes --user (no --repo) and
needs a token. The graph has its own list of themes, so --theme is read from
that list for it (light, dark, github-dimmed, dracula, nord, tokyo-night,
solarized-light today). Its extra options go in --graph-options as a URL query
string (theme, locale, days, from, to, area, grid, smooth, hide_title, custom_title,
hide_border, radius, height, bg_color, border_color, color, title_color, line,
point, area_color).";

/// [`USAGE`] with the lists of cards and games filled in.
fn usage() -> String {
    let cards: Vec<_> = CARDS.iter().map(|card| card.id).collect();
    let games: Vec<_> = ARCADE_GAMES.iter().map(|game| game.id).collect();
    let names: Vec<_> = ARCADE_GAMES.iter().map(|game| game.name).collect();
    USAGE
        .replace("{cards}", &cards.join("|"))
        .replace("{games}", &games.join("|"))
        .replace("{game_names}", &names.join(", "))
}

#[derive(Default)]
struct Args {
    repo: Option<String>,
    user: Option<String>,
    card: Option<String>,
    theme: Option<String>,
    size: Option<String>,
    period: Option<String>,
    colors: Option<String>,
    animate: Option<String>,
    graph_options: Option<String>,
    languages_options: Option<String>,
    streak_options: Option<String>,
    stats_options: Option<String>,
    pin_options: Option<String>,
    metrics_achievements_options: Option<String>,
    metrics_activity_options: Option<String>,
    metrics_calendar_options: Option<String>,
    metrics_code_options: Option<String>,
    metrics_contributors_options: Option<String>,
    metrics_discussions_options: Option<String>,
    metrics_followup_options: Option<String>,
    metrics_gists_options: Option<String>,
    metrics_habits_options: Option<String>,
    style_options: Option<String>,
    gist_id: Option<String>,
    gist_options: Option<String>,
    trophy_options: Option<String>,
    hero_options: Option<String>,
    hero_image: Option<String>,
    arcade_options: Option<String>,
    chat_options: Option<String>,
    chat_messages: Option<String>,
    chat_file: Option<String>,
    filename: Option<String>,
    max_pages: Option<String>,
}

impl Args {
    fn parse() -> Result<Self> {
        let mut args = Self::default();
        let mut iter = env::args().skip(1);
        while let Some(flag) = iter.next() {
            if matches!(flag.as_str(), "-h" | "--help") {
                println!("{}", usage());
                std::process::exit(0);
            }
            let slot = match flag.as_str() {
                "--repo" => &mut args.repo,
                "--user" => &mut args.user,
                "--card" => &mut args.card,
                "--theme" => &mut args.theme,
                "--size" => &mut args.size,
                "--period" => &mut args.period,
                "--colors" => &mut args.colors,
                "--animate" => &mut args.animate,
                "--graph-options" => &mut args.graph_options,
                "--languages-options" => &mut args.languages_options,
                "--streak-options" => &mut args.streak_options,
                "--stats-options" => &mut args.stats_options,
                "--pin-options" => &mut args.pin_options,
                "--metrics-achievements-options" => &mut args.metrics_achievements_options,
                "--metrics-activity-options" => &mut args.metrics_activity_options,
                "--metrics-calendar-options" => &mut args.metrics_calendar_options,
                "--metrics-code-options" => &mut args.metrics_code_options,
                "--metrics-contributors-options" => &mut args.metrics_contributors_options,
                "--metrics-discussions-options" => &mut args.metrics_discussions_options,
                "--metrics-followup-options" => &mut args.metrics_followup_options,
                "--metrics-gists-options" => &mut args.metrics_gists_options,
                "--metrics-habits-options" => &mut args.metrics_habits_options,
                "--style-options" => &mut args.style_options,
                "--gist-id" => &mut args.gist_id,
                "--gist-options" => &mut args.gist_options,
                "--trophy-options" => &mut args.trophy_options,
                "--hero-options" => &mut args.hero_options,
                "--hero-image" => &mut args.hero_image,
                "--arcade-options" => &mut args.arcade_options,
                "--chat-options" => &mut args.chat_options,
                "--chat-messages" => &mut args.chat_messages,
                "--chat-file" => &mut args.chat_file,
                "--filename" => &mut args.filename,
                "--max-pages" => &mut args.max_pages,
                other => bail!("unknown argument `{other}`\n\n{}", usage()),
            };
            *slot = Some(
                iter.next()
                    .with_context(|| format!("{flag} needs a value"))?,
            );
        }
        Ok(args)
    }
}

/// Value from a flag, else REPOBEATS_<NAME>; empty strings count as unset
/// (GitHub Actions passes unset inputs as empty strings).
fn pick(flag: Option<String>, name: &str) -> Option<String> {
    flag.or_else(|| env::var(format!("REPOBEATS_{name}")).ok())
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn repository(args: &mut Args) -> Result<RepositoryName> {
    let repo = pick(args.repo.take(), "REPO")
        .or_else(|| env::var("GITHUB_REPOSITORY").ok().filter(|v| !v.is_empty()))
        .context("no repository: set `repo` (OWNER/NAME, or a bare name together with `user`)")?;
    if repo.contains('/') {
        return Ok(repo.parse()?);
    }
    let user = pick(args.user.take(), "USER")
        .or_else(|| {
            env::var("GITHUB_REPOSITORY_OWNER")
                .ok()
                .filter(|v| !v.is_empty())
        })
        .context("`repo` has no owner: set `user` or use OWNER/NAME")?;
    Ok(RepositoryName::new(user, repo)?)
}

/// The GitHub user whose profile graph to draw: `user`, else the owner of the
/// repository the workflow runs in.
fn username(args: &mut Args) -> Result<String> {
    let user = pick(args.user.take(), "USER")
        .or_else(|| {
            env::var("GITHUB_REPOSITORY_OWNER")
                .ok()
                .filter(|v| !v.is_empty())
        })
        .context("no user: set `user` to the GitHub username to graph")?;
    Ok(parse_username(&user)?)
}

fn enum_value<T: serde::de::DeserializeOwned + Default>(
    value: Option<String>,
    what: &str,
) -> Result<T> {
    match value {
        None => Ok(T::default()),
        Some(value) => serde_json::from_value(serde_json::Value::String(value.clone()))
            .with_context(|| format!("invalid {what} `{value}`")),
    }
}

fn boolean(value: Option<String>, what: &str, default: bool) -> Result<bool> {
    match value.as_deref().map(str::to_ascii_lowercase).as_deref() {
        None => Ok(default),
        Some("true" | "on" | "yes" | "1") => Ok(true),
        Some("false" | "off" | "no" | "0") => Ok(false),
        Some(other) => bail!("invalid {what} `{other}` (use true or false)"),
    }
}

/// The cards that describe one repository.
async fn repository_card(
    collector: &Collector,
    repository: &RepositoryName,
    options: CardOptions,
    themes: RepoThemes,
) -> Result<String> {
    Ok(match options.kind {
        CardKind::Activity => {
            let snapshot = collector.collect(repository).await?;
            SvgCardRenderer.render(&snapshot, options, themes.activity)?
        }
        CardKind::Contributors => {
            let snapshot = collector.collect(repository).await?;
            render_contributors(&snapshot, options, themes.contributors)?
        }
        CardKind::Languages => bail!("the languages card is drawn by `run`"),
        CardKind::Overview => {
            let overview = collector.overview(repository).await?;
            render_overview(&overview, options, themes.overview)
        }
        CardKind::Graph => bail!("the graph card is of a user, not a repository"),
        CardKind::Streak => bail!("the streak card is of a user, not a repository"),
        CardKind::Stats => bail!("the stats card is of a user, not a repository"),
        CardKind::Pin => bail!("the pin card is drawn by `run`"),
        CardKind::Gist => bail!("the gist card is drawn by `run`"),
        CardKind::Trophy => bail!("the trophy card is of a user, not a repository"),
        CardKind::Hero => bail!("the hero card is of a user, not a repository"),
        CardKind::Arcade => bail!("the arcade card is of a user, not a repository"),
        CardKind::Chat => bail!("the chat card is of a user, not a repository"),
        CardKind::MetricsAchievements => {
            bail!("the metrics_achievements card is of a user, not a repository")
        }
        CardKind::MetricsActivity => {
            bail!("the metrics_activity card is of a user, not a repository")
        }
        CardKind::MetricsCalendar => {
            bail!("the metrics_calendar card is of a user, not a repository")
        }
        CardKind::MetricsCode => {
            bail!("the metrics_code card is of a user, not a repository")
        }
        CardKind::MetricsContributors => bail!("the metrics_contributors card is drawn by `run`"),
        CardKind::MetricsDiscussions => {
            bail!("the metrics_discussions card is of a user, not a repository")
        }
        CardKind::MetricsFollowup => {
            bail!("the metrics_followup card is of a user, not a repository")
        }
        CardKind::MetricsGists => bail!("the metrics_gists card is of a user, not a repository"),
        CardKind::MetricsHabits => bail!("the metrics_habits card is of a user, not a repository"),
    })
}

async fn run() -> Result<()> {
    let mut args = Args::parse()?;
    let kind = enum_value::<CardKind>(
        pick(args.card.take(), "CARD"),
        &format!("card ({})", card_ids()),
    )?;
    // Every card has its own theme list, in its own folder under `src/card/`.
    let theme_arg = pick(args.theme.take(), "THEME");
    let mut themes = RepoThemes::default();
    let graph_theme = match kind {
        CardKind::Graph
        | CardKind::Languages
        | CardKind::Streak
        | CardKind::Stats
        | CardKind::Pin
        | CardKind::Gist
        | CardKind::Hero
        | CardKind::Arcade
        | CardKind::Chat
        | CardKind::MetricsAchievements
        | CardKind::MetricsActivity
        | CardKind::MetricsCalendar
        | CardKind::MetricsCode
        | CardKind::MetricsContributors
        | CardKind::MetricsDiscussions
        | CardKind::MetricsFollowup
        | CardKind::MetricsGists
        | CardKind::MetricsHabits
        | CardKind::Trophy => theme_arg,
        CardKind::Activity => {
            themes.activity = repository_theme(
                theme_arg,
                parse_activity_theme,
                ActivityTheme::default_theme,
                activity_theme_ids,
            )?;
            None
        }
        CardKind::Contributors => {
            themes.contributors = repository_theme(
                theme_arg,
                parse_contributors_theme,
                ContributorsTheme::default_theme,
                contributors_theme_ids,
            )?;
            None
        }
        CardKind::Overview => {
            themes.overview = repository_theme(
                theme_arg,
                parse_overview_theme,
                OverviewTheme::default_theme,
                overview_theme_ids,
            )?;
            None
        }
    };
    // `locale=` sits in --style-options with the colors.
    let locale = match kind {
        CardKind::Activity | CardKind::Overview | CardKind::Contributors => {
            let query = pick(args.style_options.clone(), "STYLE_OPTIONS").unwrap_or_default();
            match form_urlencoded::parse(query.as_bytes())
                .find(|(key, value)| key.eq_ignore_ascii_case("locale") && !value.trim().is_empty())
            {
                None => "en",
                Some((_, value)) => {
                    let parsed = match kind {
                        CardKind::Activity => parse_activity_locale(&value),
                        CardKind::Overview => parse_overview_locale(&value),
                        _ => parse_contributors_locale(&value),
                    };
                    parsed.with_context(|| format!("invalid locale `{value}`"))?
                }
            }
        }
        _ => "en",
    };
    let style = match kind {
        CardKind::Activity | CardKind::Contributors | CardKind::Overview => CardStyle::from_query(
            &pick(args.style_options.take(), "STYLE_OPTIONS").unwrap_or_default(),
        )?,
        _ => CardStyle::default(),
    };
    let options = CardOptions {
        locale,
        kind,
        style,
        size: enum_value::<CardSize>(
            pick(args.size.take(), "SIZE"),
            "size (small, medium or large)",
        )?,
        period: match pick(args.period.take(), "PERIOD") {
            None => PeriodDays::default(),
            Some(days) => {
                PeriodDays::try_from(days.parse::<u16>().context("period must be a number")?)?
            }
        },
        colors: pick(args.colors.take(), "COLORS")
            .map(|list| list.parse::<ColorScheme>())
            .transpose()?,
        animate: boolean(pick(args.animate.take(), "ANIMATE"), "animate", true)?,
    };
    // Parsed before any network call, so a typo fails fast.
    let graph = (options.kind == CardKind::Graph)
        .then(|| {
            let query = pick(args.graph_options.take(), "GRAPH_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --graph-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            GraphOptions::from_query(&query)
        })
        .transpose()?;
    let streak = (options.kind == CardKind::Streak)
        .then(|| {
            let query = pick(args.streak_options.take(), "STREAK_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --streak-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            StreakOptions::from_query(&query)
        })
        .transpose()?;
    let stats = (options.kind == CardKind::Stats)
        .then(|| {
            let query = pick(args.stats_options.take(), "STATS_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --stats-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            StatsOptions::from_query(&query)
        })
        .transpose()?;
    let pin = (options.kind == CardKind::Pin)
        .then(|| {
            let query = pick(args.pin_options.take(), "PIN_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --pin-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            PinOptions::from_query(&query)
        })
        .transpose()?;
    let gist = (options.kind == CardKind::Gist)
        .then(|| {
            let query = pick(args.gist_options.take(), "GIST_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --gist-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            GistOptions::from_query(&query)
        })
        .transpose()?;
    let chat = (options.kind == CardKind::Chat)
        .then(|| {
            let query = pick(args.chat_options.take(), "CHAT_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --chat-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            ChatOptions::from_query(&query)
        })
        .transpose()?;
    let achievements = (options.kind == CardKind::MetricsAchievements)
        .then(|| {
            let query = pick(
                args.metrics_achievements_options.take(),
                "METRICS_ACHIEVEMENTS_OPTIONS",
            )
            .unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            AchievementsOptions::from_query(&query)
        })
        .transpose()?;
    let activity_feed = (options.kind == CardKind::MetricsActivity)
        .then(|| {
            let query = pick(
                args.metrics_activity_options.take(),
                "METRICS_ACTIVITY_OPTIONS",
            )
            .unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            MetricsActivityOptions::from_query(&query)
        })
        .transpose()?;
    let calendar_years = (options.kind == CardKind::MetricsCalendar)
        .then(|| {
            let query = pick(
                args.metrics_calendar_options.take(),
                "METRICS_CALENDAR_OPTIONS",
            )
            .unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            MetricsCalendarOptions::from_query(&query)
        })
        .transpose()?;
    let code_snippet = (options.kind == CardKind::MetricsCode)
        .then(|| {
            let query =
                pick(args.metrics_code_options.take(), "METRICS_CODE_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            MetricsCodeOptions::from_query(&query)
        })
        .transpose()?;
    let contributors_of = (options.kind == CardKind::MetricsContributors)
        .then(|| {
            let query = pick(
                args.metrics_contributors_options.take(),
                "METRICS_CONTRIBUTORS_OPTIONS",
            )
            .unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            MetricsContributorsOptions::from_query(&query)
        })
        .transpose()?;
    let discussions_of = (options.kind == CardKind::MetricsDiscussions)
        .then(|| {
            let query = pick(
                args.metrics_discussions_options.take(),
                "METRICS_DISCUSSIONS_OPTIONS",
            )
            .unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            MetricsDiscussionsOptions::from_query(&query)
        })
        .transpose()?;
    let followup_of = (options.kind == CardKind::MetricsFollowup)
        .then(|| {
            let query = pick(
                args.metrics_followup_options.take(),
                "METRICS_FOLLOWUP_OPTIONS",
            )
            .unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            MetricsFollowupOptions::from_query(&query)
        })
        .transpose()?;
    let gists_of = (options.kind == CardKind::MetricsGists)
        .then(|| {
            let query = pick(args.metrics_gists_options.take(), "METRICS_GISTS_OPTIONS")
                .unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            MetricsGistsOptions::from_query(&query)
        })
        .transpose()?;
    let habits_of = (options.kind == CardKind::MetricsHabits)
        .then(|| {
            let query = pick(args.metrics_habits_options.take(), "METRICS_HABITS_OPTIONS")
                .unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside the options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            MetricsHabitsOptions::from_query(&query)
        })
        .transpose()?;
    let trophy = (options.kind == CardKind::Trophy)
        .then(|| {
            let query = pick(args.trophy_options.take(), "TROPHY_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --trophy-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            TrophyOptions::from_query(&query)
        })
        .transpose()?;
    let hero = (options.kind == CardKind::Hero)
        .then(|| {
            let query = pick(args.hero_options.take(), "HERO_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --hero-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            HeroOptions::from_query(&query)
        })
        .transpose()?;
    let arcade = (options.kind == CardKind::Arcade)
        .then(|| {
            let query = pick(args.arcade_options.take(), "ARCADE_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --arcade-options wins.
            let query = match graph_theme.clone() {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            ArcadeOptions::from_query(&query)
        })
        .transpose()?;
    let languages = (options.kind == CardKind::Languages)
        .then(|| {
            let query =
                pick(args.languages_options.take(), "LANGUAGES_OPTIONS").unwrap_or_default();
            // `--theme` goes first, so a `theme=` inside --languages-options wins.
            let query = match graph_theme {
                Some(theme) => format!(
                    "theme={}&{query}",
                    form_urlencoded::byte_serialize(theme.as_bytes()).collect::<String>()
                ),
                None => query,
            };
            LanguagesOptions::from_query(&query)
        })
        .transpose()?;
    let filename = PathBuf::from(
        pick(args.filename.take(), "FILENAME").unwrap_or_else(|| "repobeats.svg".to_owned()),
    );
    let max_pages = match pick(args.max_pages.take(), "MAX_PAGES") {
        None => 50,
        Some(pages) => pages.parse().context("max_pages must be a number")?,
    };
    let token = ["REPOBEATS_TOKEN", "GITHUB_TOKEN"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.trim().is_empty()));
    if token.is_none() {
        eprintln!(
            "repobeats: no token set, using anonymous access (public repositories only, 60 requests/hour)"
        );
    }

    let api_url = env::var("GITHUB_API_URL").ok();

    let collector = Collector::new(token.as_deref(), api_url.as_deref(), max_pages)?;
    let svg = if options.kind == CardKind::Graph {
        let username = username(&mut args)?;
        let graph = graph.context("graph options were not parsed")?;
        let today = Utc::now().date_naive();
        let (from, to) = graph_dates(&graph, today)?;
        eprintln!("repobeats: collecting contributions of {username} ({from} to {to})");
        let calendar = collector.contributions(&username, from, to).await?;
        render_graph(&calendar, today, options, &graph)?
    } else if let Some(arcade) = arcade {
        let login = username(&mut args)?;
        let today = Utc::now().date_naive();
        let from = today - chrono::Duration::days(364);
        eprintln!("repobeats: collecting contributions of {login} ({from} to {today})");
        let calendar = collector.contributions(&login, from, today).await?;
        render_arcade(&calendar, options, &arcade)
    } else if let Some(streak) = streak {
        let login = username(&mut args)?;
        let today = Utc::now().date_naive();
        eprintln!("repobeats: collecting the contributions of {login} since they joined");
        let days = collector.streak_contributions(&login, today).await?;
        let stats = compute_streak(&days, today, &streak)
            .with_context(|| format!("no contributions found for `{login}`"))?;
        render_streak(&login, &stats, today, options, &streak)
    } else if let Some(stats) = stats {
        let login = username(&mut args)?;
        eprintln!("repobeats: collecting the stats of {login}");
        let user = collector
            .user_stats(&login, stats.commits_year, stats.include_all_commits)
            .await?;
        let data = user.summarize(&stats.exclude_repo, stats.include_all_commits);
        render_stats(&data, options, &stats)?
    } else if let Some(hero) = hero {
        let login = username(&mut args)?;
        let data = match pick(args.hero_image.take(), "HERO_IMAGE") {
            Some(path) => {
                eprintln!("repobeats: collecting the profile of {login}, photo from {path}");
                let photo = fs::read(&path)
                    .with_context(|| format!("could not read the photo `{path}`"))?;
                collector.hero(&login).await?.with_avatar(photo)
            }
            None => {
                eprintln!("repobeats: collecting the profile of {login}");
                collector.hero(&login).await?
            }
        };
        render_hero(&data, options, &hero)
    } else if let Some(achievements) = achievements {
        let login = username(&mut args)?;
        eprintln!("repobeats: collecting the achievements of {login}");
        let data = collector.metrics_achievements(&login).await?;
        render_metrics_achievements(&data, Utc::now(), options, &achievements)
    } else if let Some(feed) = activity_feed {
        let login = username(&mut args)?;
        eprintln!("repobeats: collecting the recent activity of {login}");
        // a README is public unless the workflow asks for private events
        if feed.visibility == MetricsActivityVisibility::All {
            eprintln!("repobeats: visibility=all, private repositories may be named on the card");
        }
        let data = collector.metrics_activity(&login, &feed).await?;
        render_metrics_activity(&data, options, &feed)
    } else if let Some(calendar) = calendar_years {
        let login = username(&mut args)?;
        eprintln!("repobeats: collecting the contribution calendar of {login}");
        let today = chrono::Utc::now().date_naive();
        let data = collector
            .metrics_calendar(&login, calendar.limit, today)
            .await?;
        render_metrics_calendar(&data, options, &calendar)
    } else if let Some(code) = code_snippet {
        let login = username(&mut args)?;
        eprintln!("repobeats: looking for a code snippet of {login}");
        // a README is public unless the workflow asks for private repositories
        if code.visibility == MetricsCodeVisibility::All {
            eprintln!("repobeats: visibility=all, code of private repositories may be on the card");
        }
        let data = collector.metrics_code(&login, &code).await?;
        render_metrics_code(&data, options, &code)
    } else if let Some(contributors) = contributors_of {
        let repository = repository(&mut args)?;
        eprintln!("repobeats: collecting the contributors of {repository}");
        // the workflow names the repository, so a private one is drawn too
        let data = collector
            .metrics_contributors(&repository, &contributors, false)
            .await?;
        render_metrics_contributors(&data, options, &contributors)
    } else if let Some(discussions) = discussions_of {
        let login = username(&mut args)?;
        eprintln!("repobeats: collecting the discussions of {login}");
        let data = collector.metrics_discussions(&login, false).await?;
        render_metrics_discussions(&data, options, &discussions)
    } else if let Some(followup) = followup_of {
        let login = username(&mut args)?;
        eprintln!("repobeats: counting the issues and pull requests of {login}");
        let data = collector.metrics_followup(&login, &followup, false).await?;
        render_metrics_followup(&data, options, &followup)
    } else if let Some(gists) = gists_of {
        let login = username(&mut args)?;
        eprintln!("repobeats: counting the gists of {login}");
        let data = collector.metrics_gists(&login, false).await?;
        render_metrics_gists(&data, options, &gists)
    } else if let Some(habits) = habits_of {
        let login = username(&mut args)?;
        eprintln!("repobeats: reading the recent commits of {login}");
        let data = collector.metrics_habits(&login, &habits).await?;
        render_metrics_habits(&data, options, &habits)
    } else if let Some(trophy) = trophy {
        let login = username(&mut args)?;
        eprintln!("repobeats: collecting the trophies of {login}");
        let data = collector.trophy(&login).await?;
        render_trophy(&data, Utc::now(), options, &trophy)
    } else if let Some(mut chat) = chat {
        let login = username(&mut args)?;
        // The query wins over `chat_messages`, and both over the file.
        if let Some(text) = pick(args.chat_messages.take(), "CHAT_MESSAGES") {
            chat.set_messages(&text);
        }
        if let Some(path) = pick(args.chat_file.take(), "CHAT_FILE") {
            let json = fs::read_to_string(&path)
                .with_context(|| format!("cannot read the chat file `{path}`"))?;
            chat.apply_file(&json)
                .with_context(|| format!("the chat file `{path}` is not valid JSON"))?;
        }
        eprintln!("repobeats: collecting the chat card of {login}");
        let data = collector.chat(&login, &chat.avatar).await?;
        render_chat(&data, options, &chat)
    } else if let Some(pin) = pin {
        let repository = repository(&mut args)?;
        eprintln!("repobeats: collecting the pin card of {repository}");
        let data = collector.pin(&repository).await?;
        render_pin(&data, options, &pin)
    } else if let Some(gist) = gist {
        let id = pick(args.gist_id.take(), "GIST_ID")
            .context("no gist: set `gist_id` (the id in the gist's URL)")?;
        let id = parse_gist_id(&id).with_context(|| {
            format!("invalid gist id `{id}` (use the letters and digits of the gist's URL)")
        })?;
        eprintln!("repobeats: collecting the gist card of {id}");
        let data = collector.gist(&id).await?;
        render_gist(&data, options, &gist)
    } else if let Some(languages) = languages {
        // `repo` draws one repository. With only a `user`, the card adds up
        // all the repositories that user owns.
        let wants_profile =
            pick(args.repo.clone(), "REPO").is_none() && pick(args.user.clone(), "USER").is_some();
        if wants_profile {
            let login = username(&mut args)?;
            eprintln!("repobeats: collecting the languages of all repositories of {login}");
            let data = collector.user_languages(&login).await?;
            let breakdown = data.breakdown(
                &languages.exclude_repo,
                languages.size_weight,
                languages.count_weight,
            );
            let subject = LanguagesSubject::User {
                login: &login,
                repositories: data.repository_count(&languages.exclude_repo),
            };
            render_languages(subject, &breakdown, options, &languages)
        } else {
            let repository = repository(&mut args)?;
            eprintln!("repobeats: collecting languages of {repository}");
            let data = collector.languages(&repository).await?;
            render_languages(&repository, &data, options, &languages)
        }
    } else {
        let repository = repository(&mut args)?;
        eprintln!(
            "repobeats: collecting {repository} ({:?} card)",
            options.kind
        );
        repository_card(&collector, &repository, options, themes).await?
    };

    if let Some(parent) = filename
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(&filename, svg).with_context(|| format!("failed to write {}", filename.display()))?;
    eprintln!("repobeats: wrote {}", filename.display());
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("repobeats: error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// The theme chosen with `theme` for each repository card that has a list of
/// its own. Only the one of the requested card is read; the others stay at their
/// card's default.
struct RepoThemes {
    activity: &'static ActivityTheme,
    contributors: &'static ContributorsTheme,
    overview: &'static OverviewTheme,
}

impl Default for RepoThemes {
    fn default() -> Self {
        Self {
            activity: ActivityTheme::default_theme(),
            contributors: ContributorsTheme::default_theme(),
            overview: OverviewTheme::default_theme(),
        }
    }
}

/// Reads `--theme` of a repository card from that card's own list.
fn repository_theme<T: 'static>(
    value: Option<String>,
    parse: fn(&str) -> Option<&'static T>,
    default: fn() -> &'static T,
    ids: fn() -> String,
) -> Result<&'static T> {
    match value {
        None => Ok(default()),
        Some(value) => {
            parse(&value).with_context(|| format!("invalid theme `{value}` (use {})", ids()))
        }
    }
}
