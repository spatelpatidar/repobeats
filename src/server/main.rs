//! HTTP server: `GET /graph` returns the contribution graph of a GitHub
//! profile as SVG, `GET /` serves a page that builds the URL from the options.
//!
//! ```text
//! REPOBEATS_TOKEN=ghp_... cargo run --features server --bin repobeats-server
//! curl 'http://localhost:5100/graph?username=octocat&days=31&area=true'
//! ```
//!
//! `GET /languages` and `GET /overview` return the cards of the same names:
//! `?repo=owner/name` for one repository, and on `/languages` also `?user=name`
//! for the languages across all the repositories that user owns. Without
//! either they show the page that builds the card instead, so the pages live
//! at `/languages` and `/overview` with no `.html`. The old `/languages.html`, `/overview.html` and
//! `/index.html` addresses redirect there. `/` is the graph page.
//!
//! `GET /activity` and `GET /contributors` are the activity and contributors
//! cards of `?repo=owner/name` (with `period=7|14|30|90|180|365`), and the
//! pages that build them without it. They take the colors of the parts
//! (`bg_color`, `title_color`, ...) like the other cards.
//!
//! `GET /streak?username=name` returns the streak card (total contributions,
//! current and longest streak) and `/streak` alone the page that builds it.
//!
//! `GET /stats?username=name` returns the stats card (stars, commits, pull
//! requests, issues, contributions and a rank) and `/stats` alone the page that
//! builds it.
//!
//! `GET /pin?username=name&repo=repo` returns the pin card (description,
//! language, stars and forks of one repository) and `/pin` alone the page that
//! builds it.
//!
//! `GET /gist?id=GIST_ID` returns the gist card (description, language, stars
//! and forks of one public gist) and `/gist` alone the page that builds it.
//!
//! `GET /trophy?username=name` returns the trophy card (ranked trophies for
//! stars, commits, followers and more) and `/trophy` alone the page that builds
//! it.
//!
//! `GET /chat` is the page that shows a random chat card and the workflow that
//! writes it. There is no hosted chat card of a real user: the card is made by
//! the Action in the user's own workflow (`card: chat`). `GET /chat/sample.svg`
//! draws a card of made-up data for that page, with `layout`, `theme` and
//! `locale` (random when left out).
//!
//! `GET /hero?username=name` returns the hero card (the profile photo as a mosaic,
//! the name as a dot banner, the bio and the city) and `/hero` alone the page that
//! builds its URL.
//! `GET /arcade?username=name` returns the arcade card (the contribution calendar
//! as a game: `...`, `view=3d` for the crane) and `/arcade`
//! alone the page that builds its URL. `GET /arcade/games` lists the games.
//! `GET /cards` lists the cards, `GET /options?card=` the options of a
//! card, and `GET /locales?card=` the translated languages of a card.
//! `GET /api/calendar?user=name` returns the contributions of the last year as
//! JSON, and every card route answers with its data when `format=json` is set.
//! `GET /themes?card=graph|languages|overview|streak|stats|pin|gist|trophy|hero|arcade|chat` lists the themes of one card.
//! Every card has its own list (`GRAPH_THEMES`, `LANGUAGE_THEMES`,
//! `STREAK_THEMES`, `STATS_THEMES`, `PIN_THEMES`, `GIST_THEMES`, `TROPHY_THEMES`,
//! `OVERVIEW_THEMES`,
//! `ACTIVITY_THEMES`, `CONTRIBUTORS_THEMES`).
//!
//! Environment: `PORT` (default 5100), `REPOBEATS_TOKEN` or `GITHUB_TOKEN`
//! (required: GitHub's GraphQL API refuses anonymous requests),
//! `GITHUB_API_URL`, `REPOBEATS_CACHE_SECONDS` (default 1800),
//! `REPOBEATS_ALLOWED_OWNERS` (optional, comma separated: the repository
//! cards are drawn only for these owners; empty allows every owner),
//! `GITHUB_TOKEN1`, `GITHUB_TOKEN2` (optional: tried in turn by the trophy
//! card when the first token is missing, rejected or rate limited).

use std::{
    collections::{HashMap, HashSet},
    env,
    net::SocketAddr,
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use axum::{
    Router,
    extract::{RawQuery, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use chrono::{Duration as Days, NaiveDate, Utc};
use repobeats::{
    card::{
        AchievementsData, ActivityTheme, CARDS, CardKind, CardOptions, CardSize, ChatData,
        ColorScheme, ContributorsTheme, GistData, HeroData, MetricsActivityData,
        MetricsCalendarData, MetricsCodeData, MetricsContributorsData, MetricsDiscussionsData,
        MetricsFollowupData, MetricsGistsData, MetricsHabitsData, OverviewTheme, PeriodDays,
        PinData, TrophyData, UserStats, activity_theme_ids, card_ids, contributors_theme_ids,
        overview_theme_ids, parse_activity_locale, parse_activity_theme, parse_contributors_locale,
        parse_contributors_theme, parse_overview_locale, parse_overview_theme, render_graph_error,
    },
    collector::Collector,
    domain::{RepositoryName, parse_username},
    model::{
        ActivitySnapshot, ContributionCalendar, LanguageBreakdown, RepoOverview, UserLanguages,
    },
    params::{ParamError, invalid, parse_bool, parse_enum},
};
use serde::Serialize;

#[path = "../card/metrics/achievements/server.rs"]
mod achievements_server;
#[path = "../card/metrics/activity/server.rs"]
mod activity_feed_server;
#[path = "../card/activity/server.rs"]
mod activity_server;
mod api_access;
#[path = "../card/arcade/server.rs"]
mod arcade_server;
#[path = "../card/metrics/calendar/server.rs"]
mod calendar_years_server;
#[path = "../card/chat/server.rs"]
mod chat_server;
#[path = "../card/metrics/code/server.rs"]
mod code_snippet_server;
#[path = "../card/metrics/contributors/server.rs"]
mod contributors_of_server;
#[path = "../card/contributors/server.rs"]
mod contributors_server;
#[path = "../card/metrics/discussions/server.rs"]
mod discussions_server;
#[path = "../card/metrics/followup/server.rs"]
mod followup_server;
#[path = "../card/gist/server.rs"]
mod gist_server;
#[path = "../card/metrics/gists/server.rs"]
mod gists_of_server;
#[path = "../card/graph/server.rs"]
mod graph_server;
#[path = "../card/metrics/habits/server.rs"]
mod habits_server;
#[path = "../card/hero/server.rs"]
mod hero_server;
#[path = "../card/languages/server.rs"]
mod languages_server;
#[path = "../card/metrics/server.rs"]
mod metrics_server;
mod options_schema;
#[path = "../card/overview/server.rs"]
mod overview_server;
#[path = "../card/pin/server.rs"]
mod pin_server;
#[path = "../card/stats/server.rs"]
mod stats_server;
#[path = "../card/streak/server.rs"]
mod streak_server;
#[path = "../card/trophy/server.rs"]
mod trophy_server;
use api_access::ApiAccess;
use options_schema::options_of;

/// The top bar and the footer that every page shares (`src/server/partials/`).
const HEADER: &str = include_str!("partials/header.html");
const FOOTER: &str = include_str!("partials/footer.html");
const MOBILE: &str = include_str!("partials/mobile.html");
const SELECT: &str = include_str!("partials/select.html");

/// A page with its shared parts filled in. A page file holds the comment
/// `@header NAME` where its top bar goes (`NAME` is its route, `graph` for the
/// home page, and that link is marked as the current one) and the comment
/// `@footer` where its footer goes. The comment `@mobile`, last in `<head>`,
/// brings the rules for small screens, and the comment `@select`, also in
/// `<head>`, turns each `select.input` into the same dropdown as the theme one.
fn compose(page: &str) -> String {
    const HEADER_OPEN: &str = "<!-- @header ";
    const CLOSE: &str = " -->";
    let mut html = page
        .replace("<!-- @footer -->", FOOTER.trim_end())
        .replace("<!-- @mobile -->", MOBILE.trim_end())
        .replace("<!-- @select -->", SELECT.trim_end());
    let start = html
        .find(HEADER_OPEN)
        .expect("a page has an @header comment");
    let name_end = start
        + HEADER_OPEN.len()
        + html[start + HEADER_OPEN.len()..]
            .find(CLOSE)
            .expect("@header comment is closed");
    let name = html[start + HEADER_OPEN.len()..name_end].trim().to_owned();
    let href = if name == "graph" {
        "/".to_owned()
    } else {
        format!("/{name}")
    };
    let links: Vec<_> = CARDS
        .iter()
        // the metrics cards share the one "Metrics" link of the header
        .filter(|card| !card.route.starts_with("/metrics/"))
        .map(|card| format!("<a href=\"{}\">{}</a>", card.route, card.name))
        .collect();
    let header = HEADER.replace("<!-- @cards -->", &links.join("\n        "));
    let link = format!("<a href=\"{href}\">");
    assert!(header.contains(&link), "the top bar has no link to {href}");
    let header = header.replacen(
        &link,
        &format!("<a href=\"{href}\" aria-current=\"page\">"),
        1,
    );
    html.replace_range(start..name_end + CLOSE.len(), header.trim_end());
    html
}

const LOGO: &str = include_str!("../../assets/logo.svg");
const MAINLOGO: &str = include_str!("../../assets/main-logo.svg");
const MAX_CACHE_ENTRIES: usize = 500;
/// One request fetches this many days, so every `days`, `from` and `to`
/// choice for a user is answered from the same cached calendar.
const WINDOW_DAYS: i64 = 365;

/// Calendars by lowercased username, with the day and time they were fetched.
type Cache = HashMap<String, (Instant, NaiveDate, Arc<ContributionCalendar>)>;

/// Fetched repository data by lowercased `owner/name`, kept for the cache time.
/// The data is cached, not the SVG, so every theme and color of a repository
/// is answered from one fetch.
struct Memo<T> {
    entries: Mutex<HashMap<String, (Instant, Arc<T>)>>,
}

impl<T> Memo<T> {
    fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }

    fn get(&self, key: &str, ttl: Duration) -> Option<Arc<T>> {
        let entries = self.entries.lock().unwrap();
        let (at, value) = entries.get(key)?;
        (at.elapsed() < ttl).then(|| Arc::clone(value))
    }

    fn put(&self, key: String, value: Arc<T>, ttl: Duration) {
        let mut entries = self.entries.lock().unwrap();
        if entries.len() >= MAX_CACHE_ENTRIES {
            entries.retain(|_, (at, _)| at.elapsed() < ttl);
            if entries.len() >= MAX_CACHE_ENTRIES {
                entries.clear();
            }
        }
        entries.insert(key, (Instant::now(), value));
    }
}

struct App {
    collector: Collector,
    ttl: Duration,
    cache: Mutex<Cache>,
    languages: Memo<LanguageBreakdown>,
    /// The languages of every repository of a user, by lowercased login.
    user_languages: Memo<UserLanguages>,
    overviews: Memo<RepoOverview>,
    /// A repository's commits, issues and pull requests, by lowercased
    /// `owner/name` (for the activity and contributors cards).
    snapshots: Memo<ActivitySnapshot>,
    /// Every day with its count, by lowercased login (for the streak card).
    streaks: Memo<Vec<(NaiveDate, u32)>>,
    /// What GitHub says about a user, by lowercased login, the year of the
    /// commits and whether every commit was counted (for the stats card).
    stats: Memo<UserStats>,
    /// The facts of a repository's pin card, by lowercased `owner/name`.
    pins: Memo<PinData>,
    /// The facts of a gist card, by lowercased gist id.
    gists: Memo<GistData>,
    /// What the trophies of a user are awarded from, by lowercased login.
    trophies: Memo<TrophyData>,
    /// A profile and its photo, by lowercased login (for the hero card).
    heroes: Memo<HeroData>,
    /// A profile, its repositories and its picture, by lowercased login (for the chat card).
    chats: Memo<ChatData>,
    /// What the achievements of a user are awarded from, by lowercased login.
    achievements: Memo<AchievementsData>,
    /// By login and the options that pick the events.
    metrics_activity: Memo<MetricsActivityData>,
    /// By login and the number of years.
    metrics_calendar: Memo<MetricsCalendarData>,
    /// By login, day and the options that pick the snippet.
    metrics_code: Memo<MetricsCodeData>,
    metrics_contributors: Memo<MetricsContributorsData>,
    metrics_discussions: Memo<MetricsDiscussionsData>,
    metrics_followup: Memo<MetricsFollowupData>,
    metrics_gists: Memo<MetricsGistsData>,
    metrics_habits: Memo<MetricsHabitsData>,
    /// Collectors with the spare tokens of the trophy card.
    spare_collectors: Vec<Collector>,
    /// Owners the repository cards may be drawn for. Empty allows every owner.
    allowed_owners: HashSet<String>,
}

impl App {
    async fn calendar(
        &self,
        username: &str,
        today: NaiveDate,
    ) -> Result<Arc<ContributionCalendar>> {
        let key = username.to_ascii_lowercase();
        if let Some((at, day, calendar)) = self.cache.lock().unwrap().get(&key)
            && at.elapsed() < self.ttl
            && *day == today
        {
            return Ok(Arc::clone(calendar));
        }
        let from = today - Days::days(WINDOW_DAYS - 1);
        let calendar = Arc::new(self.collector.contributions(username, from, today).await?);
        let mut cache = self.cache.lock().unwrap();
        if cache.len() >= MAX_CACHE_ENTRIES {
            let ttl = self.ttl;
            cache.retain(|_, (at, _, _)| at.elapsed() < ttl);
            if cache.len() >= MAX_CACHE_ENTRIES {
                cache.clear();
            }
        }
        cache.insert(key, (Instant::now(), today, Arc::clone(&calendar)));
        Ok(calendar)
    }
}

/// Size and animation, read the same way for every card. The theme is not
/// read here: each card reads its own, so no card's themes depend on another's
/// (the repository cards in `parse_repo_request`, the graph in `GraphOptions`).
fn card_options<'a>(get: &impl Fn(&str) -> Option<&'a str>) -> Result<CardOptions, ParamError> {
    let mut card = CardOptions::default();
    if let Some(size) = get("size") {
        card.size = parse_enum::<CardSize>("size", size, "use small, medium or large")?;
    }
    if let Some(animate) = get("animate") {
        card.animate = parse_bool("animate", animate)?;
    }
    // The name github-readme-streak-stats uses; it wins when both are given.
    if let Some(disable) = get("disable_animations") {
        card.animate = !parse_bool("disable_animations", disable)?;
    }
    Ok(card)
}

/// A repository card request: the repository, the options shared by the cards,
/// and the card's own theme.
struct RepoRequest {
    repository: RepositoryName,
    card: CardOptions,
    themes: RepoThemes,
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

/// `repo=owner/name`, or `username=owner&repo=name` (`user` and `owner` also
/// work). Colors come from `theme`, or `colors` (4 or 5 hex codes, see the
/// README) which replaces the theme.
fn parse_repo_request(query: &str, kind: CardKind) -> Result<RepoRequest, ParamError> {
    let pairs = form_urlencoded::parse(query.as_bytes())
        .map(|(key, value)| (key.to_ascii_lowercase(), value.trim().to_owned()))
        .filter(|(_, value)| !value.is_empty())
        .collect::<Vec<_>>();
    let get = |name: &str| {
        pairs
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };

    const EXPECTED: &str = "use owner/name, or username plus repo";
    let repo = get("repo").ok_or(ParamError::Missing("repo"))?;
    let full = if repo.contains('/') {
        repo.to_owned()
    } else {
        let owner = get("username")
            .or_else(|| get("user"))
            .or_else(|| get("owner"))
            .ok_or_else(|| invalid("repo", repo, EXPECTED))?;
        format!("{owner}/{repo}")
    };
    let repository = full
        .parse::<RepositoryName>()
        .map_err(|_| invalid("repo", &full, EXPECTED))?;

    let mut card = card_options(&get)?;
    card.kind = kind;
    if let Some(value) = get("locale") {
        let parsed = match kind {
            CardKind::Activity => Some(parse_activity_locale(value)),
            CardKind::Overview => Some(parse_overview_locale(value)),
            CardKind::Contributors => Some(parse_contributors_locale(value)),
            _ => None,
        };
        if let Some(parsed) = parsed {
            card.locale = parsed.ok_or_else(|| invalid("locale", value, "use a language code"))?;
        }
    }
    let mut themes = RepoThemes::default();
    if let Some(theme) = get("theme") {
        match kind {
            CardKind::Overview => {
                themes.overview = parse_overview_theme(theme).ok_or_else(|| {
                    invalid("theme", theme, &format!("use {}", overview_theme_ids()))
                })?;
            }
            CardKind::Activity => {
                themes.activity = parse_activity_theme(theme).ok_or_else(|| {
                    invalid("theme", theme, &format!("use {}", activity_theme_ids()))
                })?;
            }
            CardKind::Contributors => {
                themes.contributors = parse_contributors_theme(theme).ok_or_else(|| {
                    invalid("theme", theme, &format!("use {}", contributors_theme_ids()))
                })?;
            }
            _ => {}
        }
    }
    if matches!(kind, CardKind::Activity | CardKind::Contributors)
        && let Some(period) = get("period")
    {
        card.period = period
            .parse::<u16>()
            .ok()
            .and_then(|days| PeriodDays::try_from(days).ok())
            .ok_or_else(|| invalid("period", period, "use 7, 14, 30, 90, 180 or 365"))?;
    }
    if let Some(colors) = get("colors") {
        card.colors = Some(parse_colors(colors)?);
    }
    // The colors of the parts: the Advanced options of the activity,
    // contributors and overview cards.
    if matches!(
        kind,
        CardKind::Activity | CardKind::Contributors | CardKind::Overview
    ) {
        for (name, value) in &pairs {
            card.style.set(name, value)?;
        }
    }
    Ok(RepoRequest {
        repository,
        card,
        themes,
    })
}

fn parse_colors(colors: &str) -> Result<ColorScheme, ParamError> {
    colors.parse::<ColorScheme>().map_err(|_| {
        invalid(
            "colors",
            colors,
            "use 4 or 5 hex codes: background, primary, secondary, text, tertiary (optional)",
        )
    })
}

fn svg(status: StatusCode, cache: &'static str, body: String) -> Response {
    (
        status,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("image/svg+xml; charset=utf-8"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
            // The card is meant to be embedded from other origins (READMEs, sites).
            (
                header::ACCESS_CONTROL_ALLOW_ORIGIN,
                HeaderValue::from_static("*"),
            ),
            (
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ),
        ],
        body,
    )
        .into_response()
}

/// What an error card says, kept on its response for [`errors_as_json`].
#[derive(Clone)]
struct ErrorMessage(String);

fn failure(status: StatusCode, message: &str) -> Response {
    let mut response = svg(status, "no-store", render_graph_error(message));
    response
        .extensions_mut()
        .insert(ErrorMessage(message.to_owned()));
    response
}

/// JSON any origin may read.
fn json(status: StatusCode, cache: &'static str, body: &impl Serialize) -> Response {
    let body = match serde_json::to_string(body) {
        Ok(body) => body,
        Err(error) => {
            return failure(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string());
        }
    };
    (
        status,
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, cache),
            (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        body,
    )
        .into_response()
}

fn json_error(status: StatusCode, message: &str) -> Response {
    json(status, "no-store", &serde_json::json!({ "error": message }))
}

/// True for `format=json`: a card route then answers with the card's data.
fn wants_json(query: &str) -> bool {
    form_urlencoded::parse(query.as_bytes())
        .filter(|(key, value)| key.eq_ignore_ascii_case("format") && !value.trim().is_empty())
        .last()
        .is_some_and(|(_, value)| value.trim().eq_ignore_ascii_case("json"))
}

/// With `format=json`, an error card becomes `{"error": "..."}`.
async fn errors_as_json(request: Request, next: Next) -> Response {
    let as_json = request.uri().query().is_some_and(wants_json);
    let response = next.run(request).await;
    match response.extensions().get::<ErrorMessage>() {
        Some(ErrorMessage(message)) if as_json => json_error(response.status(), message),
        _ => response,
    }
}

/// A calendar as JSON: one `{date, count}` per day, oldest first.
fn calendar_json(login: &str, name: Option<&str>, days: &[(NaiveDate, u32)]) -> serde_json::Value {
    let total: u64 = days.iter().map(|(_, count)| u64::from(*count)).sum();
    serde_json::json!({
        "user": login,
        "name": name,
        "from": days.first().map(|(date, _)| date),
        "to": days.last().map(|(date, _)| date),
        "total": total,
        "days": days
            .iter()
            .map(|(date, count)| serde_json::json!({ "date": date, "count": count }))
            .collect::<Vec<_>>(),
    })
}

/// The `Cache-Control` of fetched data, the same as of the cards.
const DATA_CACHE: &str = "public, max-age=1800";
/// The `Cache-Control` of the lists built into the server.
const LIST_CACHE: &str = "public, max-age=3600";

/// The error card for a failed GitHub request, with a matching status code.
fn github_failure(subject: &str, error: &anyhow::Error) -> Response {
    let message = format!("{error}");
    let status = if message.contains("404") {
        StatusCode::NOT_FOUND
    } else if message.contains("403") {
        StatusCode::TOO_MANY_REQUESTS
    } else if message.contains("needs a GitHub token") {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::BAD_GATEWAY
    };
    eprintln!("repobeats-server: {subject}: {error:#}");
    failure(status, &message)
}

/// True when the query names what to draw. `/languages` and `/overview` draw
/// the card then, and show the page that builds the card URL otherwise.
/// `names` are the parameters that count: `repo`, and on `/languages` also
/// `user`, `username` and `owner`.
fn names_a_target(query: &str, names: &[&str]) -> bool {
    form_urlencoded::parse(query.as_bytes()).any(|(key, value)| {
        !value.trim().is_empty() && names.iter().any(|name| key.eq_ignore_ascii_case(name))
    })
}

fn is_token_failure(message: &str) -> bool {
    ["(401)", "(403)", "needs a GitHub token"]
        .iter()
        .any(|sign| message.contains(sign))
}

/// The old `/name.html` address of a page, kept so existing links still work.
/// The query string goes along.
fn moved(path: &str, query: Option<String>) -> Redirect {
    match query.filter(|query| !query.is_empty()) {
        Some(query) => Redirect::permanent(&format!("{path}?{query}")),
        None => Redirect::permanent(path),
    }
}

/// Like [`moved`], for the two repository card pages. `/overview.html?repo=x`
/// used to open the page with `x` filled in. `/overview?repo=x` is the card
/// now, so that link becomes `/overview?open=x`.
fn moved_page(path: &str, query: Option<String>) -> Redirect {
    let query = query.map(|query| {
        let pairs = form_urlencoded::parse(query.as_bytes()).map(|(key, value)| {
            let key = if key.eq_ignore_ascii_case("repo") {
                "open".into()
            } else {
                key
            };
            (key, value)
        });
        form_urlencoded::Serializer::new(String::new())
            .extend_pairs(pairs)
            .finish()
    });
    moved(path, query)
}

/// The data the activity and contributors cards are drawn from. A repository's
/// data is fetched once per cache period, whatever the theme or colors asked for.
async fn repository_snapshot(
    app: &App,
    repository: &RepositoryName,
) -> std::result::Result<Arc<ActivitySnapshot>, Box<Response>> {
    let key = repository.to_string().to_ascii_lowercase();
    let ttl = app.ttl;
    if let Some(data) = app.snapshots.get(&key, ttl) {
        return Ok(data);
    }
    match app.collector.collect(repository).await {
        Ok(data) => {
            let data = Arc::new(data);
            app.snapshots.put(key, Arc::clone(&data), ttl);
            Ok(data)
        }
        Err(error) => Err(Box::new(github_failure(&repository.to_string(), &error))),
    }
}

/// The refusal for an owner the server is not set up to draw cards for, when
/// `REPOBEATS_ALLOWED_OWNERS` limits them.
fn refuse_owner(app: &App, owner: &str) -> Option<Response> {
    (!app.allowed_owners.is_empty() && !app.allowed_owners.contains(&owner.to_ascii_lowercase()))
        .then(|| {
            failure(
                StatusCode::FORBIDDEN,
                &format!("this server does not draw cards for `{owner}`"),
            )
        })
}

/// `card=` of a list endpoint, in lower case.
fn card_param(query: &str) -> Option<String> {
    form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key.eq_ignore_ascii_case("card"))
        .map(|(_, value)| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
}

/// The translations of a card, or `None` for a card without any.
fn card_locales(kind: CardKind) -> Option<serde_json::Value> {
    match kind {
        CardKind::Graph => Some(graph_server::locales()),
        CardKind::Languages => Some(languages_server::locales()),
        CardKind::Activity => Some(activity_server::locales()),
        CardKind::Overview => Some(overview_server::locales()),
        CardKind::Contributors => Some(contributors_server::locales()),
        CardKind::Streak => Some(streak_server::locales()),
        CardKind::Stats => Some(stats_server::locales()),
        CardKind::Trophy => Some(trophy_server::locales()),
        CardKind::Pin => Some(pin_server::locales()),
        CardKind::Gist => Some(gist_server::locales()),
        CardKind::Chat => Some(chat_server::locales()),
        CardKind::Hero
        | CardKind::Arcade
        | CardKind::MetricsAchievements
        | CardKind::MetricsActivity
        | CardKind::MetricsCalendar
        | CardKind::MetricsCode
        | CardKind::MetricsContributors
        | CardKind::MetricsDiscussions
        | CardKind::MetricsFollowup
        | CardKind::MetricsGists
        | CardKind::MetricsHabits => None,
    }
}

/// The translated languages of one card as JSON, so its page can fill the
/// Language dropdown: `GET /locales?card=graph` (the default) or any other card
/// that has translations.
async fn locales(RawQuery(query): RawQuery) -> Response {
    let card = card_param(&query.unwrap_or_default()).unwrap_or_else(|| "graph".to_owned());
    let found = CARDS
        .iter()
        .find(|info| info.id == card)
        .and_then(|info| card_locales(info.kind));
    match found {
        Some(found) => json(StatusCode::OK, LIST_CACHE, &found),
        None => {
            let ids: Vec<_> = CARDS
                .iter()
                .filter(|info| card_locales(info.kind).is_some())
                .map(|info| info.id)
                .collect();
            let error = invalid("card", &card, &format!("use one of {}", ids.join(", ")));
            json_error(StatusCode::BAD_REQUEST, &error.to_string())
        }
    }
}

/// `GET /cards`: every card with its id, name and route.
async fn cards() -> Response {
    let list: Vec<_> = CARDS
        .iter()
        .map(|card| serde_json::json!({ "id": card.id, "name": card.name, "route": card.route }))
        .collect();
    json(StatusCode::OK, LIST_CACHE, &list)
}

/// `GET /options?card=NAME`: the options of a card, or with `option=theme`,
/// `option=locale` and so on, only that one. The answer names the card (and the
/// option) it is about. A theme comes with its colors.
async fn options(RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    let card = card_param(&query).unwrap_or_default();
    let Some(info) = CARDS.iter().find(|info| info.id == card) else {
        let error = invalid("card", &card, &format!("use {}", card_ids()));
        return json_error(StatusCode::BAD_REQUEST, &error.to_string());
    };
    let list = options_of(info.kind);
    let wanted = form_urlencoded::parse(query.as_bytes())
        .filter(|(key, value)| key.eq_ignore_ascii_case("option") && !value.trim().is_empty())
        .last()
        .map(|(_, value)| value.trim().to_ascii_lowercase());
    let Some(wanted) = wanted else {
        let body = serde_json::json!({ "card": info.id, "options": list });
        return json(StatusCode::OK, LIST_CACHE, &body);
    };
    let Some(mut entry) = list
        .iter()
        .find(|option| option["name"] == wanted.as_str())
        .and_then(|option| option.as_object().cloned())
    else {
        let names: Vec<_> = list
            .iter()
            .filter_map(|option| option["name"].as_str())
            .collect();
        let error = invalid(
            "option",
            &wanted,
            &format!("use one of {}", names.join(", ")),
        );
        return json_error(StatusCode::BAD_REQUEST, &error.to_string());
    };
    entry.remove("name");
    entry.insert("card".into(), info.id.into());
    entry.insert("option".into(), wanted.as_str().into());
    if wanted == "theme" {
        entry.insert("values".into(), themes_of(info.kind).into());
    }
    json(StatusCode::OK, LIST_CACHE, &entry)
}

/// `GET /api/calendar?user=name`: the contributions of the last year.
async fn api_calendar(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    let user = form_urlencoded::parse(query.as_bytes())
        .filter(|(key, value)| {
            (key.eq_ignore_ascii_case("user") || key.eq_ignore_ascii_case("username"))
                && !value.trim().is_empty()
        })
        .last()
        .map(|(_, value)| value.trim().to_owned());
    let Some(user) = user else {
        let error = ParamError::Missing("user");
        return json_error(StatusCode::BAD_REQUEST, &error.to_string());
    };
    let Ok(login) = parse_username(&user) else {
        let error = invalid("user", &user, "use a GitHub username");
        return json_error(StatusCode::BAD_REQUEST, &error.to_string());
    };
    let result = match refuse_owner(&app, &login) {
        Some(refusal) => Err(refusal),
        None => app
            .calendar(&login, Utc::now().date_naive())
            .await
            .map_err(|error| github_failure(&login, &error)),
    };
    match result {
        Ok(calendar) => {
            let body = calendar_json(&calendar.login, calendar.name.as_deref(), &calendar.days);
            json(StatusCode::OK, DATA_CACHE, &body)
        }
        Err(refusal) => match refusal.extensions().get::<ErrorMessage>() {
            Some(ErrorMessage(message)) => json_error(refusal.status(), message),
            None => refusal,
        },
    }
}

fn locales_of(locales: impl Iterator<Item = (&'static str, &'static str)>) -> serde_json::Value {
    locales
        .map(|(id, name)| serde_json::json!({ "id": id, "name": name }))
        .collect()
}

/// The themes of one card as JSON, so its page can show them as swatches.
/// `GET /themes?card=graph` (the default), `languages`, `overview`, `activity`
/// or `contributors`. Each card's list lives in its own folder under `src/card/`.
async fn themes(RawQuery(query): RawQuery) -> Response {
    let kind = match card_param(&query.unwrap_or_default()) {
        None => CardKind::Graph,
        // `parse_enum` only takes a fixed hint, and this one is built from [`CARDS`].
        Some(card) => match CARDS.iter().find(|info| info.id == card) {
            Some(info) => info.kind,
            None => {
                let error = invalid("card", &card, &format!("use {}", card_ids()));
                return json_error(StatusCode::BAD_REQUEST, &error.to_string());
            }
        },
    };
    json(StatusCode::OK, LIST_CACHE, &themes_of(kind))
}

/// Each entry: `id`, the swatch colors, and a `name` where the card has one.
fn themes_of(kind: CardKind) -> Vec<serde_json::Value> {
    match kind {
        CardKind::Graph => graph_server::themes(),
        CardKind::Languages => languages_server::themes(),
        CardKind::Streak => streak_server::themes(),
        CardKind::Stats => stats_server::themes(),
        CardKind::Pin => pin_server::themes(),
        CardKind::Gist => gist_server::themes(),
        CardKind::Chat => chat_server::themes(),
        CardKind::Trophy => trophy_server::themes(),
        CardKind::Hero => hero_server::themes(),
        CardKind::Arcade => arcade_server::themes(),
        CardKind::Overview => overview_server::themes(),
        CardKind::Activity => activity_server::themes(),
        CardKind::Contributors => contributors_server::themes(),
        CardKind::MetricsAchievements
        | CardKind::MetricsActivity
        | CardKind::MetricsCalendar
        | CardKind::MetricsCode
        | CardKind::MetricsContributors
        | CardKind::MetricsDiscussions
        | CardKind::MetricsFollowup
        | CardKind::MetricsGists
        | CardKind::MetricsHabits => achievements_server::themes(),
    }
}

/// The logo, shown in the page header and as its icon.
async fn logo() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LOGO,
    )
        .into_response()
}

async fn main_logo() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        MAINLOGO,
    )
        .into_response()
}

async fn health() -> &'static str {
    "ok"
}

async fn log_requests(request: axum::extract::Request, next: middleware::Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    // Read the headers before `.await`: a borrow of the request held
    // across it would make the future non-Send.
    let (agent, ip) = {
        let header = |name: &str| {
            request
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .unwrap_or("-")
                .to_owned()
        };
        (header("user-agent"), header("x-forwarded-for"))
    };
    let start = std::time::Instant::now();
    let response = next.run(request).await;
    eprintln!(
        "repobeats-server: {method} {path} -> {} in {:?} | agent={agent} | ip={ip}",
        response.status().as_u16(),
        start.elapsed()
    );
    response
}

#[tokio::main]
async fn main() -> Result<()> {
    let token = ["REPOBEATS_TOKEN", "GITHUB_TOKEN"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.trim().is_empty()));
    if token.is_none() {
        eprintln!(
            "repobeats-server: no token set. The profile graph needs one: set REPOBEATS_TOKEN"
        );
    }
    let api_url = env::var("GITHUB_API_URL").ok();
    let ttl = env::var("REPOBEATS_CACHE_SECONDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(1_800);
    let app = Arc::new(App {
        collector: Collector::new(token.as_deref(), api_url.as_deref(), 50)?,
        ttl: Duration::from_secs(ttl),
        cache: Mutex::new(HashMap::new()),
        languages: Memo::new(),
        user_languages: Memo::new(),
        overviews: Memo::new(),
        snapshots: Memo::new(),
        streaks: Memo::new(),
        stats: Memo::new(),
        pins: Memo::new(),
        gists: Memo::new(),
        trophies: Memo::new(),
        heroes: Memo::new(),
        chats: Memo::new(),
        achievements: Memo::new(),
        metrics_activity: Memo::new(),
        metrics_calendar: Memo::new(),
        metrics_code: Memo::new(),
        metrics_contributors: Memo::new(),
        metrics_discussions: Memo::new(),
        metrics_followup: Memo::new(),
        metrics_gists: Memo::new(),
        metrics_habits: Memo::new(),
        spare_collectors: ["GITHUB_TOKEN1", "GITHUB_TOKEN2"]
            .iter()
            .filter_map(|name| env::var(name).ok().filter(|value| !value.trim().is_empty()))
            .map(|token| Collector::new(Some(&token), api_url.as_deref(), 50))
            .collect::<Result<_>>()?,
        allowed_owners: env::var("REPOBEATS_ALLOWED_OWNERS")
            .unwrap_or_default()
            .split(',')
            .map(|owner| owner.trim().to_ascii_lowercase())
            .filter(|owner| !owner.is_empty())
            .collect(),
    });
    let router = Router::new()
        .merge(graph_server::routes())
        .merge(languages_server::routes())
        .merge(overview_server::routes())
        .merge(activity_server::routes())
        .merge(contributors_server::routes())
        .merge(streak_server::routes())
        .merge(stats_server::routes())
        .merge(pin_server::routes())
        .merge(gist_server::routes())
        .merge(trophy_server::routes())
        .merge(hero_server::routes())
        .merge(arcade_server::routes())
        .merge(chat_server::routes())
        .merge(metrics_server::routes())
        .merge(achievements_server::routes())
        .merge(activity_feed_server::routes())
        .merge(calendar_years_server::routes())
        .merge(code_snippet_server::routes())
        .merge(contributors_of_server::routes())
        .merge(discussions_server::routes())
        .merge(followup_server::routes())
        .merge(gists_of_server::routes())
        .merge(habits_server::routes())
        .route("/locales", get(locales))
        .route("/cards", get(cards))
        .route("/options", get(options))
        .route("/api/calendar", get(api_calendar))
        .route("/themes", get(themes))
        .route("/logo.svg", get(logo))
        .route("/main-logo.svg", get(main_logo))
        .route("/healthz", get(health))
        .layer(middleware::from_fn(errors_as_json))
        .layer(middleware::from_fn_with_state(
            Arc::new(ApiAccess::from_env()?),
            api_access::guard,
        ))
        .layer(middleware::from_fn(log_requests))
        .with_state(app);

    let port = env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(5_100_u16);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;
    eprintln!("repobeats-server: listening on http://{address}");
    axum::serve(listener, router).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use repobeats::card::{
        ACTIVITY_THEMES, ArcadeOptions, CONTRIBUTORS_THEMES, GIST_THEMES, GRAPH_THEMES,
        HERO_THEMES, LANGUAGE_THEMES, OVERVIEW_THEMES, PIN_THEMES, STATS_THEMES, STREAK_THEMES,
        TROPHY_THEMES,
    };

    #[test]
    fn every_page_gets_the_shared_top_bar_and_footer() {
        let pages: [(&str, &LazyLock<String>); 13] = [
            ("/metrics", &metrics_server::PAGE),
            ("/", &graph_server::PAGE),
            ("/languages", &languages_server::PAGE),
            ("/streak", &streak_server::PAGE),
            ("/stats", &stats_server::PAGE),
            ("/pin", &pin_server::PAGE),
            ("/gist", &gist_server::PAGE),
            ("/trophy", &trophy_server::PAGE),
            ("/hero", &hero_server::PAGE),
            ("/arcade", &arcade_server::PAGE),
            ("/overview", &overview_server::PAGE),
            ("/activity", &activity_server::PAGE),
            ("/contributors", &contributors_server::PAGE),
        ];
        for (route, page) in pages {
            let html = page.as_str();
            assert!(!html.contains("<!-- @"), "{route} has a placeholder left");
            assert_eq!(
                html.matches("<header class=\"topbar\" id=\"topbar\">")
                    .count(),
                1,
                "{route}"
            );
            assert_eq!(
                html.matches("<footer class=\"footer\">").count(),
                1,
                "{route}"
            );
            // exactly one link is the current one, and it is this page
            assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{route}");
            assert!(
                html.contains(&format!("<a href=\"{route}\" aria-current=\"page\">")),
                "{route}"
            );
            // the links of the top bar are the same on every page
            for link in [
                "/activity",
                "/contributors",
                "/trophy",
                "/hero",
                "/arcade",
                "/gist",
            ] {
                assert!(
                    html.contains(&format!("href=\"{link}\"")),
                    "{route} lacks {link}"
                );
            }
        }
    }

    fn parse(query: &str) -> Result<RepoRequest, ParamError> {
        parse_repo_request(query, CardKind::Overview)
    }

    #[test]
    fn repo_accepts_owner_slash_name() {
        let request = parse("repo=spatelpatidar/repobeats&theme=dracula").unwrap();
        assert_eq!(request.repository.to_string(), "spatelpatidar/repobeats");
        assert_eq!(request.themes.overview.id, "dracula");
        assert_eq!(request.card.kind, CardKind::Overview);
    }

    #[test]
    fn repo_accepts_username_plus_name() {
        for key in ["username", "user", "owner"] {
            let request = parse(&format!("{key}=octocat&repo=hello")).unwrap();
            assert_eq!(request.repository.to_string(), "octocat/hello");
        }
    }

    #[test]
    fn repo_is_required_and_checked() {
        assert!(parse("").is_err());
        assert!(parse("repo=hello").is_err());
        assert!(parse("repo=a/b/c").is_err());
        assert!(parse("repo=octocat/he llo").is_err());
    }

    #[test]
    fn custom_colors_replace_the_theme() {
        let request = parse("repo=a/b&colors=0d1117,58a6ff,3fb950,c9d1d9").unwrap();
        assert!(request.card.colors.is_some());
        assert!(parse("repo=a/b&colors=nothex").is_err());
        assert!(parse("repo=a/b&colors=fff,000").is_err());
    }

    #[test]
    fn a_query_with_a_target_is_a_card_and_without_one_is_the_page() {
        let repo = ["repo"];
        let languages = ["repo", "user", "username", "owner"];
        assert!(!names_a_target("", &repo));
        assert!(!names_a_target("theme=dark", &repo));
        assert!(!names_a_target("repo=", &repo));
        assert!(!names_a_target("open=octocat/hello", &languages));
        assert!(names_a_target("repo=octocat/hello", &repo));
        assert!(names_a_target("theme=dark&REPO=octocat%2Fhello", &repo));
        // A user alone is a languages card, but not an overview card.
        assert!(names_a_target("user=octocat", &languages));
        assert!(!names_a_target("user=octocat", &repo));
    }

    fn location(redirect: Redirect) -> (StatusCode, String) {
        let response = redirect.into_response();
        let target = response.headers()[header::LOCATION].to_str().unwrap();
        (response.status(), target.to_owned())
    }

    #[test]
    fn old_html_addresses_redirect_to_the_clean_ones() {
        assert_eq!(
            location(moved("/", None)),
            (StatusCode::PERMANENT_REDIRECT, "/".to_owned())
        );
        assert_eq!(
            location(moved("/", Some("username=octocat".into()))).1,
            "/?username=octocat"
        );
        assert_eq!(location(moved_page("/overview", None)).1, "/overview");
        assert_eq!(
            location(moved_page(
                "/overview",
                Some("repo=a%2Fb&theme=nord".into())
            ))
            .1,
            "/overview?open=a%2Fb&theme=nord"
        );
    }

    fn ids(kind: CardKind) -> Vec<String> {
        themes_of(kind)
            .iter()
            .map(|entry| entry["id"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn each_card_serves_its_own_theme_list() {
        let graph = themes_of(CardKind::Graph);
        assert_eq!(graph.len(), GRAPH_THEMES.len());
        assert!(graph.iter().all(|entry| entry["name"].is_string()));
        for key in [
            "bg_color",
            "border_color",
            "title_color",
            "color",
            "line",
            "point",
            "area_color",
        ] {
            assert!(graph.iter().all(|entry| entry[key].is_string()), "{key}");
        }
        assert_eq!(ids(CardKind::Graph).len(), GRAPH_THEMES.len());
        assert_eq!(ids(CardKind::Overview).len(), OVERVIEW_THEMES.len());
        assert_eq!(ids(CardKind::Contributors).len(), CONTRIBUTORS_THEMES.len());
        assert_eq!(ids(CardKind::Activity).len(), ACTIVITY_THEMES.len());
        assert_eq!(ids(CardKind::Languages).len(), LANGUAGE_THEMES.len());
        assert_eq!(ids(CardKind::Streak).len(), STREAK_THEMES.len());
        assert_eq!(ids(CardKind::Stats).len(), STATS_THEMES.len());
        assert_eq!(ids(CardKind::Pin).len(), PIN_THEMES.len());
        assert_eq!(ids(CardKind::Gist).len(), GIST_THEMES.len());
        assert_eq!(ids(CardKind::Trophy).len(), TROPHY_THEMES.len());
        assert_eq!(ids(CardKind::Hero).len(), HERO_THEMES.len());
    }

    #[test]
    fn only_a_token_problem_moves_on_to_a_spare_token() {
        assert!(is_token_failure(
            "GitHub refused the trophy request (403): rate limit hit"
        ));
        assert!(is_token_failure(
            "GitHub rejected the token while reading trophy (401)"
        ));
        assert!(!is_token_failure(
            "GitHub returned 404 for trophy: user `x` does not exist"
        ));
    }

    #[test]
    fn only_format_json_asks_for_data() {
        assert!(wants_json("user=a&format=json"));
        assert!(wants_json("FORMAT=JSON"));
        assert!(!wants_json("user=a"));
        assert!(!wants_json("format=svg"));
        assert!(!wants_json("number_format=long"));
    }

    #[test]
    fn the_game_list_agrees_with_the_parser() {
        for game in arcade_server::game_list() {
            let id = game["id"].as_str().unwrap();
            assert!(ArcadeOptions::from_query(&format!("game={id}")).is_ok());
        }
    }

    #[test]
    fn bad_options_are_rejected() {
        assert!(parse("repo=a/b&theme=nope").is_err());
        assert!(parse("repo=a/b&size=huge").is_err());
        assert!(parse("repo=a/b&animate=maybe").is_err());
    }
}
