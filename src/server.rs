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
//! `GET /themes?card=graph|languages|overview|streak|stats|pin|gist|trophy` lists the themes of one card.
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
    extract::{RawQuery, State},
    http::{HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use chrono::{Duration as Days, NaiveDate, Utc};
use repobeats::{
    card::{
        ACTIVITY_THEMES, ActivityTheme, CONTRIBUTORS_THEMES, CardKind, CardOptions, CardRenderer,
        CardSize, ColorScheme, ContributorsTheme, GIST_THEMES, GRAPH_THEMES, GistData, GistOptions,
        GraphOptions, LANGUAGE_THEMES, LanguagesOptions, LanguagesSubject, OVERVIEW_THEMES,
        OverviewTheme, PIN_THEMES, PeriodDays, PinData, PinOptions, STATS_THEMES, STREAK_THEMES,
        StatsOptions, StreakOptions, SvgCardRenderer, TROPHY_THEMES, TrophyData, TrophyOptions,
        UserStats, activity_theme_ids, compute_streak, contributors_theme_ids, graph_dates,
        overview_theme_ids, parse_activity_theme, parse_contributors_theme, parse_gist_id,
        parse_overview_theme, render_contributors, render_gist, render_graph, render_graph_error,
        render_languages, render_overview, render_pin, render_stats, render_streak, render_trophy,
    },
    collector::Collector,
    domain::{RepositoryName, parse_username},
    model::{
        ActivitySnapshot, ContributionCalendar, LanguageBreakdown, RepoOverview, UserLanguages,
    },
    params::{ParamError, invalid, parse_bool, parse_enum},
};

/// The top bar and the footer that every page shares (`web/partials/`).
const HEADER: &str = include_str!("../web/partials/header.html");
const FOOTER: &str = include_str!("../web/partials/footer.html");
const MOBILE: &str = include_str!("../web/partials/mobile.html");

/// A page with its shared parts filled in. A page file holds the comment
/// `@header NAME` where its top bar goes (`NAME` is its route, `graph` for the
/// home page, and that link is marked as the current one) and the comment
/// `@footer` where its footer goes. The comment `@mobile`, last in `<head>`,
/// brings the rules for small screens.
fn compose(page: &str) -> String {
    const HEADER_OPEN: &str = "<!-- @header ";
    const CLOSE: &str = " -->";
    let mut html = page
        .replace("<!-- @footer -->", FOOTER.trim_end())
        .replace("<!-- @mobile -->", MOBILE.trim_end());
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
    let link = format!("<a href=\"{href}\">");
    assert!(HEADER.contains(&link), "the top bar has no link to {href}");
    let header = HEADER.replacen(
        &link,
        &format!("<a href=\"{href}\" aria-current=\"page\">"),
        1,
    );
    html.replace_range(start..name_end + CLOSE.len(), header.trim_end());
    html
}

macro_rules! pages {
    ($($name:ident = $file:literal),* $(,)?) => {
        $(static $name: LazyLock<String> =
            LazyLock::new(|| compose(include_str!(concat!("../web/", $file))));)*
    };
}

pages! {
    PAGE = "index.html",
    LANGUAGES_PAGE = "languages.html",
    STREAK_PAGE = "streak.html",
    STATS_PAGE = "stats.html",
    PIN_PAGE = "pin.html",
    GIST_PAGE = "gist.html",
    TROPHY_PAGE = "trophy.html",
    OVERVIEW_PAGE = "overview.html",
    ACTIVITY_PAGE = "activity.html",
    CONTRIBUTORS_PAGE = "contributors.html",
}
const LOGO: &str = include_str!("../assets/logo.svg");
const MAINLOGO: &str = include_str!("../assets/main-logo.svg");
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

/// The query string, split into the username, the card options shared with
/// the other cards, and the graph options.
struct Request {
    username: String,
    card: CardOptions,
    graph: GraphOptions,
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

fn parse_request(query: &str) -> Result<Request, ParamError> {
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

    let username = get("username")
        .or_else(|| get("user"))
        .ok_or(ParamError::Missing("username"))?;
    let username = parse_username(username)
        .map_err(|_| invalid("username", username, "use a GitHub username"))?;

    let card = card_options(&get)?;
    Ok(Request {
        username,
        card,
        graph: GraphOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())))?,
    })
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

/// What a languages card is about.
enum LanguagesTarget {
    Repository(RepositoryName),
    User(String),
}

struct LanguagesRequest {
    target: LanguagesTarget,
    card: CardOptions,
    languages: LanguagesOptions,
}

/// `repo=owner/name` (or `user=owner&repo=name`) for one repository, as for
/// the other cards. With no `repo`, `user=name` (`username` and `owner` work
/// too) is every repository that user owns, forks left out.
fn parse_languages_request(query: &str) -> Result<LanguagesRequest, ParamError> {
    let languages = LanguagesOptions::from_query(query)?;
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
    if get("repo").is_some() {
        let RepoRequest {
            repository, card, ..
        } = parse_repo_request(query, CardKind::Languages)?;
        return Ok(LanguagesRequest {
            target: LanguagesTarget::Repository(repository),
            card,
            languages,
        });
    }
    let user = get("user")
        .or_else(|| get("username"))
        .or_else(|| get("owner"))
        .ok_or(ParamError::Conflict(
            "give repo=owner/name for one repository, or user=name for all of a user's repositories",
        ))?;
    let login = parse_username(user).map_err(|_| invalid("user", user, "use a GitHub username"))?;
    let mut card = card_options(&get)?;
    card.kind = CardKind::Languages;
    if let Some(colors) = get("colors") {
        card.colors = Some(parse_colors(colors)?);
    }
    Ok(LanguagesRequest {
        target: LanguagesTarget::User(login),
        card,
        languages,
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

fn failure(status: StatusCode, message: &str) -> Response {
    svg(status, "no-store", render_graph_error(message))
}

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

async fn graph(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let request = match parse_request(&query.unwrap_or_default()) {
        Ok(request) => request,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let today = Utc::now().date_naive();
    // Reject a bad date range before spending a GitHub request on it.
    if let Err(error) = graph_dates(&request.graph, today) {
        return failure(StatusCode::BAD_REQUEST, &error.to_string());
    }
    let calendar = match app.calendar(&request.username, today).await {
        Ok(calendar) => calendar,
        Err(error) => {
            return github_failure(&request.username, &error);
        }
    };
    match render_graph(&calendar, today, request.card, &request.graph) {
        Ok(body) => svg(StatusCode::OK, "public, max-age=1800", body),
        Err(error) => failure(StatusCode::BAD_REQUEST, &error.to_string()),
    }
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

async fn languages(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo", "user", "username", "owner"]) {
        return Html(LANGUAGES_PAGE.as_str()).into_response();
    }
    languages_card(&app, &query).await
}

async fn overview(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(OVERVIEW_PAGE.as_str()).into_response();
    }
    repository_card(&app, &query, CardKind::Overview).await
}

/// `/activity`: the activity card of `repo`, or the page that builds its URL.
async fn activity(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(ACTIVITY_PAGE.as_str()).into_response();
    }
    repository_card(&app, &query, CardKind::Activity).await
}

/// `/contributors`: the contributors card of `repo`, or the page that builds its URL.
async fn contributors(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(CONTRIBUTORS_PAGE.as_str()).into_response();
    }
    repository_card(&app, &query, CardKind::Contributors).await
}

/// `/streak`: the streak card of `username`, or the page that builds its URL.
async fn streak(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(STREAK_PAGE.as_str()).into_response();
    }
    streak_card(&app, &query).await
}

async fn streak_card(app: &App, query: &str) -> Response {
    let pairs = form_urlencoded::parse(query.as_bytes())
        .map(|(key, value)| (key.to_ascii_lowercase(), value.trim().to_owned()))
        .collect::<Vec<_>>();
    let get = |name: &str| {
        pairs
            .iter()
            .rev()
            .find(|(key, value)| key == name && !value.is_empty())
            .map(|(_, value)| value.as_str())
    };
    let Some(username) = get("username").or_else(|| get("user")) else {
        return failure(
            StatusCode::BAD_REQUEST,
            &ParamError::Missing("username").to_string(),
        );
    };
    let login = match parse_username(username) {
        Ok(login) => login,
        Err(_) => {
            return failure(
                StatusCode::BAD_REQUEST,
                &invalid("username", username, "use a GitHub username").to_string(),
            );
        }
    };
    let card = match card_options(&get) {
        Ok(card) => card,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let options =
        match StreakOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()))) {
            Ok(options) => options,
            Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
        };
    if let Some(refusal) = refuse_owner(app, &login) {
        return refusal;
    }
    let today = Utc::now().date_naive();
    let key = login.to_ascii_lowercase();
    // The days are cached whole, so every theme, mode and color of a user is
    // answered from one fetch.
    let days = match app.streaks.get(&key, app.ttl) {
        Some(days) => days,
        None => match app.collector.streak_contributions(&login, today).await {
            Ok(days) => {
                let days = Arc::new(days);
                app.streaks.put(key, Arc::clone(&days), app.ttl);
                days
            }
            Err(error) => return github_failure(&login, &error),
        },
    };
    match compute_streak(&days, today, &options) {
        Some(stats) => svg(
            StatusCode::OK,
            "public, max-age=1800",
            render_streak(&login, &stats, today, card, &options),
        ),
        None => failure(
            StatusCode::NOT_FOUND,
            &format!("404: no contributions found for `{login}`"),
        ),
    }
}

/// `/stats`: the stats card of `username`, or the page that builds its URL.
async fn stats(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(STATS_PAGE.as_str()).into_response();
    }
    stats_card(&app, &query).await
}

async fn stats_card(app: &App, query: &str) -> Response {
    let pairs = form_urlencoded::parse(query.as_bytes())
        .map(|(key, value)| (key.to_ascii_lowercase(), value.trim().to_owned()))
        .collect::<Vec<_>>();
    let get = |name: &str| {
        pairs
            .iter()
            .rev()
            .find(|(key, value)| key == name && !value.is_empty())
            .map(|(_, value)| value.as_str())
    };
    let Some(username) = get("username").or_else(|| get("user")) else {
        return failure(
            StatusCode::BAD_REQUEST,
            &ParamError::Missing("username").to_string(),
        );
    };
    let login = match parse_username(username) {
        Ok(login) => login,
        Err(_) => {
            return failure(
                StatusCode::BAD_REQUEST,
                &invalid("username", username, "use a GitHub username").to_string(),
            );
        }
    };
    let card = match card_options(&get) {
        Ok(card) => card,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let options =
        match StatsOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()))) {
            Ok(options) => options,
            Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
        };
    if let Some(refusal) = refuse_owner(app, &login) {
        return refusal;
    }
    // The fetch is cached whole, so every theme, `hide`, `show` and
    // `exclude_repo` of a user is answered from one fetch. Only the year of
    // the commits and the all-commits count change what is fetched.
    let key = format!(
        "{}|{}|{}",
        login.to_ascii_lowercase(),
        options.commits_year.unwrap_or(0),
        options.include_all_commits
    );
    let user = match app.stats.get(&key, app.ttl) {
        Some(user) => user,
        None => match app
            .collector
            .user_stats(&login, options.commits_year, options.include_all_commits)
            .await
        {
            Ok(user) => {
                let user = Arc::new(user);
                app.stats.put(key, Arc::clone(&user), app.ttl);
                user
            }
            Err(error) => return github_failure(&login, &error),
        },
    };
    let data = user.summarize(&options.exclude_repo, options.include_all_commits);
    match render_stats(&data, card, &options) {
        Ok(body) => svg(StatusCode::OK, "public, max-age=1800", body),
        Err(error) => failure(StatusCode::BAD_REQUEST, &error.to_string()),
    }
}

/// `/pin`: the pin card of a repository, or the page that builds its URL.
async fn pin(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(PIN_PAGE.as_str()).into_response();
    }
    pin_card(&app, &query).await
}

/// The pin card of `repo=owner/name`, or `username=owner&repo=name`. A
/// repository's facts are fetched once per cache period, whatever the theme or
/// colors asked for.
async fn pin_card(app: &App, query: &str) -> Response {
    let request = match parse_repo_request(query, CardKind::Pin) {
        Ok(request) => request,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let RepoRequest {
        repository, card, ..
    } = request;
    let options = match PinOptions::from_query(query) {
        Ok(options) => options,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    if let Some(refusal) = refuse_owner(app, repository.owner()) {
        return refusal;
    }
    let key = repository.to_string().to_ascii_lowercase();
    let data = match app.pins.get(&key, app.ttl) {
        Some(data) => data,
        None => match app.collector.pin(&repository).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.pins.put(key, Arc::clone(&data), app.ttl);
                data
            }
            Err(error) => return github_failure(&repository.to_string(), &error),
        },
    };
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_pin(&data, card, &options),
    )
}

/// `/gist`: the gist card of `id=GIST_ID`, or the page that builds its URL.
async fn gist(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["id"]) {
        return Html(GIST_PAGE.as_str()).into_response();
    }
    gist_card(&app, &query).await
}

/// The gist card of `id=GIST_ID`. A gist's facts are fetched once per cache
/// period, whatever the theme or colors asked for. There is no owner to check
/// against `REPOBEATS_ALLOWED_OWNERS` before the fetch, so on a server that
/// limits owners the gist's owner is checked once GitHub has answered.
async fn gist_card(app: &App, query: &str) -> Response {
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
    let Some(raw_id) = get("id") else {
        return failure(
            StatusCode::BAD_REQUEST,
            &ParamError::Missing("id").to_string(),
        );
    };
    let Some(id) = parse_gist_id(raw_id) else {
        let error = invalid("id", raw_id, "use the letters and digits of the gist's URL");
        return failure(StatusCode::BAD_REQUEST, &error.to_string());
    };
    let card = match card_options(&get) {
        Ok(card) => card,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let options = match GistOptions::from_query(query) {
        Ok(options) => options,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let key = id.to_ascii_lowercase();
    let data = match app.gists.get(&key, app.ttl) {
        Some(data) => data,
        None => match app.collector.gist(&id).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.gists.put(key, Arc::clone(&data), app.ttl);
                data
            }
            Err(error) => return github_failure(&id, &error),
        },
    };
    if let Some(refusal) = refuse_owner(app, &data.owner) {
        return refusal;
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_gist(&data, card, &options),
    )
}

/// `/trophy`: the trophy card of `username`, or the page that builds its URL.
async fn trophy(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(TROPHY_PAGE.as_str()).into_response();
    }
    trophy_card(&app, &query).await
}

async fn trophy_card(app: &App, query: &str) -> Response {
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
    let Some(username) = get("username").or_else(|| get("user")) else {
        return failure(
            StatusCode::BAD_REQUEST,
            &ParamError::Missing("username").to_string(),
        );
    };
    let Ok(login) = parse_username(username) else {
        let error = invalid("username", username, "use a GitHub username");
        return failure(StatusCode::BAD_REQUEST, &error.to_string());
    };
    let card = match card_options(&get) {
        Ok(card) => card,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let options =
        match TrophyOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()))) {
            Ok(options) => options,
            Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
        };
    if let Some(refusal) = refuse_owner(app, &login) {
        return refusal;
    }
    let key = login.to_ascii_lowercase();
    let data = match app.trophies.get(&key, app.ttl) {
        Some(data) => data,
        None => match fetch_trophy(app, &login).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.trophies.put(key, Arc::clone(&data), app.ttl);
                data
            }
            Err(error) => return github_failure(&login, &error),
        },
    };
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_trophy(&data, Utc::now(), card, &options),
    )
}

/// Asks GitHub with the first token, then with each spare one while the answer
/// is about the token (missing, rejected or rate limited).
async fn fetch_trophy(app: &App, login: &str) -> Result<TrophyData> {
    let mut result = app.collector.trophy(login).await;
    for collector in &app.spare_collectors {
        match &result {
            Err(error) if is_token_failure(&error.to_string()) => {
                result = collector.trophy(login).await;
            }
            _ => break,
        }
    }
    result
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

/// `/languages` and `/overview`: a repository card as SVG. A repository's data
/// is fetched once per cache period, whatever the theme or colors asked for.
async fn repository_card(app: &App, query: &str, kind: CardKind) -> Response {
    let request = match parse_repo_request(query, kind) {
        Ok(request) => request,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let RepoRequest {
        repository,
        card,
        themes,
    } = request;
    if let Some(refusal) = refuse_owner(app, repository.owner()) {
        return refusal;
    }
    let key = repository.to_string().to_ascii_lowercase();
    let ttl = app.ttl;
    if matches!(kind, CardKind::Activity | CardKind::Contributors) {
        let snapshot = match app.snapshots.get(&key, ttl) {
            Some(data) => data,
            None => match app.collector.collect(&repository).await {
                Ok(data) => {
                    let data = Arc::new(data);
                    app.snapshots.put(key, Arc::clone(&data), ttl);
                    data
                }
                Err(error) => return github_failure(&repository.to_string(), &error),
            },
        };
        let body = if kind == CardKind::Activity {
            SvgCardRenderer.render(&snapshot, card, themes.activity)
        } else {
            render_contributors(&snapshot, card, themes.contributors)
        };
        return match body {
            Ok(body) => svg(StatusCode::OK, "public, max-age=1800", body),
            Err(error) => failure(StatusCode::BAD_REQUEST, &error.to_string()),
        };
    }
    let data = match app.overviews.get(&key, ttl) {
        Some(data) => data,
        None => match app.collector.overview(&repository).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.overviews.put(key, Arc::clone(&data), ttl);
                data
            }
            Err(error) => return github_failure(&repository.to_string(), &error),
        },
    };
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_overview(&data, card, themes.overview),
    )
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

/// The languages card of one repository, or of all of a user's repositories.
async fn languages_card(app: &App, query: &str) -> Response {
    let request = match parse_languages_request(query) {
        Ok(request) => request,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let LanguagesRequest {
        target,
        card,
        languages,
    } = request;
    let ttl = app.ttl;
    let body = match target {
        LanguagesTarget::Repository(repository) => {
            if let Some(refusal) = refuse_owner(app, repository.owner()) {
                return refusal;
            }
            let key = repository.to_string().to_ascii_lowercase();
            let data = match app.languages.get(&key, ttl) {
                Some(data) => data,
                None => match app.collector.languages(&repository).await {
                    Ok(data) => {
                        let data = Arc::new(data);
                        app.languages.put(key, Arc::clone(&data), ttl);
                        data
                    }
                    Err(error) => return github_failure(&repository.to_string(), &error),
                },
            };
            render_languages(&repository, &data, card, &languages)
        }
        LanguagesTarget::User(login) => {
            if let Some(refusal) = refuse_owner(app, &login) {
                return refusal;
            }
            // The data is cached whole, so every `exclude_repo`, weighting,
            // theme and layout of a profile is answered from one fetch.
            let key = login.to_ascii_lowercase();
            let data = match app.user_languages.get(&key, ttl) {
                Some(data) => data,
                None => match app.collector.user_languages(&login).await {
                    Ok(data) => {
                        let data = Arc::new(data);
                        app.user_languages.put(key, Arc::clone(&data), ttl);
                        data
                    }
                    Err(error) => return github_failure(&login, &error),
                },
            };
            let breakdown = data.breakdown(
                &languages.exclude_repo,
                languages.size_weight,
                languages.count_weight,
            );
            let subject = LanguagesSubject::User {
                login: &login,
                repositories: data.repository_count(&languages.exclude_repo),
            };
            render_languages(subject, &breakdown, card, &languages)
        }
    };
    svg(StatusCode::OK, "public, max-age=1800", body)
}

async fn page() -> Html<&'static str> {
    Html(PAGE.as_str())
}

/// The themes of one card as JSON, so its page can show them as swatches.
/// `GET /themes?card=graph` (the default), `languages`, `overview`, `activity`
/// or `contributors`. Each card's list lives in its own folder under `src/card/`.
async fn themes(RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    let card = form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key.eq_ignore_ascii_case("card"))
        .map(|(_, value)| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty());
    let kind = match card {
        None => CardKind::Graph,
        Some(card) => match parse_enum::<CardKind>(
            "card",
            &card,
            "use graph, languages, overview, streak, stats, pin, gist, trophy, activity or contributors",
        ) {
            Ok(kind) => kind,
            Err(error) => {
                return (
                    StatusCode::BAD_REQUEST,
                    [(header::CONTENT_TYPE, "application/json")],
                    serde_json::json!({ "error": error.to_string() }).to_string(),
                )
                    .into_response();
            }
        },
    };
    (
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        serde_json::Value::Array(themes_of(kind)).to_string(),
    )
        .into_response()
}

/// Each entry: `id`, the swatch colors, and a `name` where the card has one.
fn themes_of(kind: CardKind) -> Vec<serde_json::Value> {
    match kind {
        CardKind::Graph => GRAPH_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Languages => LANGUAGE_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Streak => STREAK_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Stats => STATS_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Pin => PIN_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Gist => GIST_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Trophy => TROPHY_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Overview => OVERVIEW_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Activity => ACTIVITY_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
        CardKind::Contributors => CONTRIBUTORS_THEMES
            .iter()
            .map(|theme| {
                let mut entry = serde_json::Map::new();
                entry.insert("id".into(), theme.id.into());
                entry.insert("name".into(), theme.name.into());
                for (name, color) in theme.colors() {
                    entry.insert(name.into(), color.into());
                }
                serde_json::Value::Object(entry)
            })
            .collect(),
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
        .route("/", get(page))
        .route("/graph", get(graph))
        .route("/languages", get(languages))
        .route("/overview", get(overview))
        .route("/activity", get(activity))
        .route("/contributors", get(contributors))
        .route("/streak", get(streak))
        .route("/stats", get(stats))
        .route("/pin", get(pin))
        .route("/gist", get(gist))
        .route("/trophy", get(trophy))
        .route(
            "/languages.html",
            get(|RawQuery(query): RawQuery| async move { moved_page("/languages", query) }),
        )
        .route(
            "/overview.html",
            get(|RawQuery(query): RawQuery| async move { moved_page("/overview", query) }),
        )
        .route(
            "/activity.html",
            get(|RawQuery(query): RawQuery| async move { moved_page("/activity", query) }),
        )
        .route(
            "/contributors.html",
            get(|RawQuery(query): RawQuery| async move { moved_page("/contributors", query) }),
        )
        .route(
            "/streak.html",
            get(|RawQuery(query): RawQuery| async move { moved("/streak", query) }),
        )
        .route(
            "/stats.html",
            get(|RawQuery(query): RawQuery| async move { moved("/stats", query) }),
        )
        .route(
            "/pin.html",
            get(|RawQuery(query): RawQuery| async move { moved("/pin", query) }),
        )
        .route(
            "/gist.html",
            get(|RawQuery(query): RawQuery| async move { moved("/gist", query) }),
        )
        .route(
            "/trophy.html",
            get(|RawQuery(query): RawQuery| async move { moved("/trophy", query) }),
        )
        .route(
            "/index.html",
            get(|RawQuery(query): RawQuery| async move { moved("/", query) }),
        )
        .route("/themes", get(themes))
        .route("/logo.svg", get(logo))
        .route("/main-logo.svg", get(main_logo))
        .route("/healthz", get(health))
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

    #[test]
    fn every_page_gets_the_shared_top_bar_and_footer() {
        let pages: [(&str, &LazyLock<String>); 10] = [
            ("/", &PAGE),
            ("/languages", &LANGUAGES_PAGE),
            ("/streak", &STREAK_PAGE),
            ("/stats", &STATS_PAGE),
            ("/pin", &PIN_PAGE),
            ("/gist", &GIST_PAGE),
            ("/trophy", &TROPHY_PAGE),
            ("/overview", &OVERVIEW_PAGE),
            ("/activity", &ACTIVITY_PAGE),
            ("/contributors", &CONTRIBUTORS_PAGE),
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
            for link in ["/activity", "/contributors", "/trophy", "/gist"] {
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

    #[test]
    fn the_languages_request_is_a_repository_or_a_user() {
        let target = |query: &str| parse_languages_request(query).map(|r| r.target);
        assert!(matches!(
            target("repo=octocat/hello&theme=nord"),
            Ok(LanguagesTarget::Repository(_))
        ));
        assert!(matches!(
            target("user=octocat&layout=donut&exclude_repo=a,b"),
            Ok(LanguagesTarget::User(login)) if login == "octocat"
        ));
        // A repository wins when both are given, and `user=` is its owner.
        assert!(matches!(
            target("user=octocat&repo=hello"),
            Ok(LanguagesTarget::Repository(_))
        ));
        assert!(target("layout=donut").is_err());
        assert!(target("user=-bad-").is_err());
        assert!(target("user=octocat&theme=nope").is_err());
        // Graph-only themes are not languages themes.
        assert!(target("user=octocat&theme=github-dimmed").is_ok());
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
    fn bad_options_are_rejected() {
        assert!(parse("repo=a/b&theme=nope").is_err());
        assert!(parse("repo=a/b&size=huge").is_err());
        assert!(parse("repo=a/b&animate=maybe").is_err());
    }
}
