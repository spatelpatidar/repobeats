//! The HTTP side of the activity card: its routes, its page (`page.html`, next
//! to this file), the card itself and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`], [`locales`] and
//! [`options`]. How the query is read and the data is fetched are shared with
//! the other repository cards, so they stay in `src/server/main.rs`.

use super::options_schema::repo_card;
use super::*;
use repobeats::card::{ACTIVITY_LOCALES, ACTIVITY_THEMES, CardRenderer, SvgCardRenderer};
use serde_json::Value;

/// The activity page, at `/activity` without a target.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/activity` (the card or its page) and the old `/activity.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/activity", get(activity)).route(
        "/activity.html",
        get(|RawQuery(query): RawQuery| async move { moved_page("/activity", query) }),
    )
}

/// Every theme of the activity card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    ACTIVITY_THEMES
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
    locales_of(ACTIVITY_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=activity`.
pub(crate) fn options() -> Vec<Value> {
    repo_card(CardKind::Activity, RepoThemes::default().activity.id)
}

async fn activity(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(PAGE.as_str()).into_response();
    }
    activity_card(&app, &query).await
}

/// The activity card of one repository.
async fn activity_card(app: &App, query: &str) -> Response {
    let request = match parse_repo_request(query, CardKind::Activity) {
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
    match SvgCardRenderer.render(&snapshot, card, themes.activity) {
        Ok(body) => svg(StatusCode::OK, "public, max-age=1800", body),
        Err(error) => failure(StatusCode::BAD_REQUEST, &error.to_string()),
    }
}
