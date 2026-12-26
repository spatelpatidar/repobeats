//! The HTTP side of the pin card: its routes, its page (`page.html`, next
//! to this file), the card and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`], [`locales`] and
//! [`options`].

use super::options_schema::{CLAMPED, integer, repocard, target};
use super::*;
use repobeats::card::{PIN_LOCALES, PIN_THEMES, PinOptions, render_pin};
use serde_json::Value;

/// The pin page, at `/pin` without `repo=`.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/pin` (the card or its page) and the old `/pin.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/pin", get(pin)).route(
        "/pin.html",
        get(|RawQuery(query): RawQuery| async move { moved("/pin", query) }),
    )
}

/// Every theme of the pin card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    PIN_THEMES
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
    locales_of(PIN_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=pin`.
pub(crate) fn options() -> Vec<Value> {
    let d = PinOptions::default();
    let mut options = vec![target("repo", true), target("username", false)];
    options.extend(repocard(CardKind::Pin, d.theme.id, d.border_radius));
    options.push(integer(
        "description_lines_count",
        Value::Null,
        1,
        3,
        CLAMPED,
    ));
    options
}

/// `/pin`: the pin card of a repository, or the page that builds its URL.
async fn pin(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(PAGE.as_str()).into_response();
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
    if wants_json(query) {
        return json(StatusCode::OK, DATA_CACHE, &*data);
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_pin(&data, card, &options),
    )
}
