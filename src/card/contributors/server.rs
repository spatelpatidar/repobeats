//! The HTTP side of the contributors card: its routes, its page (`page.html`, next
//! to this file), the card itself and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`], [`locales`] and
//! [`options`]. How the query is read and the data is fetched are shared with
//! the other repository cards, so they stay in `src/server/main.rs`.

use super::options_schema::repo_card;
use super::*;
use repobeats::card::{CONTRIBUTORS_LOCALES, CONTRIBUTORS_THEMES, render_contributors};
use serde_json::Value;

/// The contributors page, at `/contributors` without a target.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/contributors` (the card or its page) and the old `/contributors.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/contributors", get(contributors))
        .route(
            "/contributors.html",
            get(|RawQuery(query): RawQuery| async move { moved_page("/contributors", query) }),
        )
}

/// Every theme of the contributors card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    CONTRIBUTORS_THEMES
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
    locales_of(CONTRIBUTORS_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=contributors`.
pub(crate) fn options() -> Vec<Value> {
    repo_card(
        CardKind::Contributors,
        RepoThemes::default().contributors.id,
    )
}

async fn contributors(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(PAGE.as_str()).into_response();
    }
    contributors_card(&app, &query).await
}

/// The contributors card of one repository.
async fn contributors_card(app: &App, query: &str) -> Response {
    let request = match parse_repo_request(query, CardKind::Contributors) {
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
    let snapshot = match repository_snapshot(app, &repository).await {
        Ok(snapshot) => snapshot,
        Err(response) => return *response,
    };
    if wants_json(query) {
        return json(StatusCode::OK, DATA_CACHE, &*snapshot);
    }
    match render_contributors(&snapshot, card, themes.contributors) {
        Ok(body) => svg(StatusCode::OK, "public, max-age=1800", body),
        Err(error) => failure(StatusCode::BAD_REQUEST, &error.to_string()),
    }
}
