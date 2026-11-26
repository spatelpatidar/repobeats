//! HTTP server: `GET /graph` returns the contribution graph of a GitHub
//! profile as SVG, `GET /` serves a page that builds the URL from the options.
//!
//! ```text
//! REPOBEATS_TOKEN=ghp_... cargo run --features server --bin repobeats-server
//! curl 'http://localhost:5100/graph?username=octocat&days=31&area=true'
//! ```
//!
//! `GET /languages` and `GET /overview` return the repository cards of the
//! same names (`?repo=owner/name`). `/languages.html` and `/overview.html` are
//! the pages that build them; `/` is the graph page.
//!
//! Environment: `PORT` (default 5100), `REPOBEATS_TOKEN` or `GITHUB_TOKEN`
//! (required: GitHub's GraphQL API refuses anonymous requests),
//! `GITHUB_API_URL`, `REPOBEATS_CACHE_SECONDS` (default 1800),
//! `REPOBEATS_ALLOWED_OWNERS` (optional, comma separated: the repository
//! cards are drawn only for these owners; empty allows every owner).

use std::{
    collections::{HashMap, HashSet},
    env,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use axum::{
    Router,
    extract::{RawQuery, State},
    http::{HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use chrono::{Duration as Days, NaiveDate, Utc};
use repobeats::{
    card::{
        CardKind, CardOptions, CardSize, CardTheme, ColorScheme, GraphOptions, graph_dates,
        render_graph, render_graph_error, render_languages, render_overview, theme_colors,
    },
    collector::Collector,
    domain::{RepositoryName, parse_username},
    model::{ContributionCalendar, LanguageBreakdown, RepoOverview},
    params::{ParamError, invalid, parse_bool, parse_enum},
};

const PAGE: &str = include_str!("../web/index.html");
const LANGUAGES_PAGE: &str = include_str!("../web/languages.html");
const OVERVIEW_PAGE: &str = include_str!("../web/overview.html");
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
    overviews: Memo<RepoOverview>,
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

/// Theme, size, animation and custom colors, read the same way for every card.
fn card_options<'a>(get: &impl Fn(&str) -> Option<&'a str>) -> Result<CardOptions, ParamError> {
    let mut card = CardOptions::default();
    if let Some(theme) = get("theme") {
        card.theme = parse_enum::<CardTheme>(
            "theme",
            theme,
            "use light, dark, github-dimmed, dracula, nord, tokyo-night or solarized-light",
        )?;
    }
    if let Some(size) = get("size") {
        card.size = parse_enum::<CardSize>("size", size, "use small, medium or large")?;
    }
    if let Some(animate) = get("animate") {
        card.animate = parse_bool("animate", animate)?;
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

/// A repository card request: the repository, and the options shared by the cards.
struct RepoRequest {
    repository: RepositoryName,
    card: CardOptions,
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
    if let Some(colors) = get("colors") {
        card.colors = Some(colors.parse::<ColorScheme>().map_err(|_| {
            invalid(
                "colors",
                colors,
                "use 4 or 5 hex codes: background, primary, secondary, text, tertiary (optional)",
            )
        })?);
    }
    Ok(RepoRequest { repository, card })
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

async fn languages(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    repository_card(&app, &query.unwrap_or_default(), CardKind::Languages).await
}

async fn overview(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    repository_card(&app, &query.unwrap_or_default(), CardKind::Overview).await
}

/// `/languages` and `/overview`: a repository card as SVG. A repository's data
/// is fetched once per cache period, whatever the theme or colors asked for.
async fn repository_card(app: &App, query: &str, kind: CardKind) -> Response {
    let request = match parse_repo_request(query, kind) {
        Ok(request) => request,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let RepoRequest { repository, card } = request;
    if !app.allowed_owners.is_empty()
        && !app
            .allowed_owners
            .contains(&repository.owner().to_ascii_lowercase())
    {
        return failure(
            StatusCode::FORBIDDEN,
            &format!(
                "this server does not draw cards for `{}`",
                repository.owner()
            ),
        );
    }
    let key = repository.to_string().to_ascii_lowercase();
    let ttl = app.ttl;
    let body = match kind {
        CardKind::Languages => {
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
            render_languages(&repository, &data, card)
        }
        _ => {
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
            render_overview(&data, card)
        }
    };
    svg(StatusCode::OK, "public, max-age=1800", body)
}

async fn languages_page() -> Html<&'static str> {
    Html(LANGUAGES_PAGE)
}

async fn overview_page() -> Html<&'static str> {
    Html(OVERVIEW_PAGE)
}

async fn page() -> Html<&'static str> {
    Html(PAGE)
}

/// The colors of every theme, so the page can show them as swatches.
async fn themes() -> Response {
    let list = CardTheme::ALL
        .iter()
        .map(|theme| {
            let id = serde_json::to_value(theme)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default();
            let card = CardOptions {
                theme: *theme,
                ..CardOptions::default()
            };
            let mut entry = serde_json::Map::new();
            entry.insert("id".into(), id.into());
            for (name, color) in theme_colors(card) {
                entry.insert(name.into(), color.into());
            }
            serde_json::Value::Object(entry)
        })
        .collect::<Vec<_>>();
    (
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        serde_json::Value::Array(list).to_string(),
    )
        .into_response()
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
        overviews: Memo::new(),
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
        .route("/languages.html", get(languages_page))
        .route("/overview.html", get(overview_page))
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

    fn parse(query: &str) -> Result<RepoRequest, ParamError> {
        parse_repo_request(query, CardKind::Languages)
    }

    #[test]
    fn repo_accepts_owner_slash_name() {
        let request = parse("repo=spatelpatidar/repobeats&theme=dracula").unwrap();
        assert_eq!(request.repository.to_string(), "spatelpatidar/repobeats");
        assert_eq!(request.card.theme, CardTheme::Dracula);
        assert_eq!(request.card.kind, CardKind::Languages);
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
    fn bad_options_are_rejected() {
        assert!(parse("repo=a/b&theme=neon").is_err());
        assert!(parse("repo=a/b&size=huge").is_err());
        assert!(parse("repo=a/b&animate=maybe").is_err());
    }
}
