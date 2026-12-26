//! The HTTP side of the overview card: its routes, its page (`page.html`, next
//! to this file), the card itself and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`], [`locales`] and
//! [`options`]. How the query is read is shared with the activity and
//! contributors cards, so it stays in `src/server/main.rs`.

use super::options_schema::repo_card;
use super::*;
use repobeats::card::{OVERVIEW_LOCALES, OVERVIEW_THEMES, render_overview};
use serde_json::Value;

/// The overview page, at `/overview` without a target.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/overview` (the card or its page) and the old `/overview.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/overview", get(overview)).route(
        "/overview.html",
        get(|RawQuery(query): RawQuery| async move { moved_page("/overview", query) }),
    )
}

/// Every theme of the overview card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    OVERVIEW_THEMES
        .iter()
        .map(|theme| {
            let mut entry = serde_json::Map::new();
            entry.insert("id".into(), theme.id.into());
            entry.insert("name".into(), theme.name.into());
            for (name, color) in theme.colors() {
                entry.insert(name.into(), color.into());
            }
            Value::Object(entry)
        })
        .collect()
}

/// The languages of the card's words: `id` and `name`.
pub(crate) fn locales() -> Value {
    locales_of(OVERVIEW_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=overview`.
pub(crate) fn options() -> Vec<Value> {
    repo_card(CardKind::Overview, RepoThemes::default().overview.id)
}

async fn overview(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(PAGE.as_str()).into_response();
    }
    overview_card(&app, &query).await
}

/// The overview card of one repository. Its data is fetched once per cache
/// period, whatever the theme or colors asked for.
async fn overview_card(app: &App, query: &str) -> Response {
    let request = match parse_repo_request(query, CardKind::Overview) {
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
    if wants_json(query) {
        return json(StatusCode::OK, DATA_CACHE, &*data);
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_overview(&data, card, themes.overview),
    )
}
