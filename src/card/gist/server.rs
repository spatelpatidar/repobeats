//! The HTTP side of the gist card: its routes, its page (`page.html`, next
//! to this file), the card and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`], [`locales`] and
//! [`options`].

use super::options_schema::{repocard, target};
use super::*;
use repobeats::card::{GIST_LOCALES, GIST_THEMES, GistOptions, parse_gist_id, render_gist};
use serde_json::Value;

/// The gist page, at `/gist` without `id=`.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/gist` (the card or its page) and the old `/gist.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/gist", get(gist)).route(
        "/gist.html",
        get(|RawQuery(query): RawQuery| async move { moved("/gist", query) }),
    )
}

/// Every theme of the gist card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    GIST_THEMES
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
    locales_of(GIST_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=gist`.
pub(crate) fn options() -> Vec<Value> {
    let d = GistOptions::default();
    let mut options = vec![target("id", true)];
    options.extend(repocard(CardKind::Gist, d.theme.id, d.border_radius));
    options
}

/// `/gist`: the gist card of `id=GIST_ID`, or the page that builds its URL.
async fn gist(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["id"]) {
        return Html(PAGE.as_str()).into_response();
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
    if wants_json(query) {
        return json(StatusCode::OK, DATA_CACHE, &*data);
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_gist(&data, card, &options),
    )
}
