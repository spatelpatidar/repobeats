//! The HTTP side of the trophy card: its routes, its page (`page.html`, next
//! to this file), the card and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`], [`locales`] and
//! [`options`].

use super::options_schema::{ERROR, flag, integer, look, target, text};
use super::*;
use repobeats::card::{TROPHY_LOCALES, TROPHY_THEMES, TrophyData, TrophyOptions, render_trophy};
use serde_json::{Value, json};

/// The trophy page, at `/trophy` without `username=`.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/trophy` (the card or its page) and the old `/trophy.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/trophy", get(trophy)).route(
        "/trophy.html",
        get(|RawQuery(query): RawQuery| async move { moved("/trophy", query) }),
    )
}

/// Every theme of the trophy card: `id` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    TROPHY_THEMES
        .iter()
        .map(|theme| {
            let mut entry = serde_json::Map::new();
            entry.insert("id".into(), theme.id.into());
            for (name, color) in theme.colors() {
                entry.insert(name.into(), color.into());
            }
            Value::Object(entry)
        })
        .collect()
}

/// The languages of the card's words: `id` and `name`.
pub(crate) fn locales() -> Value {
    locales_of(TROPHY_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=trophy`.
pub(crate) fn options() -> Vec<Value> {
    let d = TrophyOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Trophy, d.theme.id));
    let mut column = integer("column", 8, 1, 100, ERROR);
    column["also"] = json!([-1]);
    options.extend([
        column,
        integer("row", d.rows, 1, 100, ERROR),
        integer("margin-w", d.margin_width, 0, 500, ERROR),
        integer("margin-h", d.margin_height, 0, 500, ERROR),
        flag("no-bg", d.no_background),
        flag("no-frame", d.no_frame),
        text("title"),
        text("rank"),
    ]);
    options
}

/// `/trophy`: the trophy card of `username`, or the page that builds its URL.
async fn trophy(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(PAGE.as_str()).into_response();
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
    if wants_json(query) {
        return json(StatusCode::OK, DATA_CACHE, &*data);
    }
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
