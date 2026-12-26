//! The HTTP side of the hero card: its routes, its page (`page.html`, next
//! to this file), the card and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`] and
//! [`options`].

use super::options_schema::{ERROR, color, flag, ids, integer, look, one_of, size, target, text};
use super::*;
use repobeats::card::{HERO_THEMES, HeroData, HeroOptions, render_hero};
use serde_json::Value;

/// The hero page, at `/hero` without `username=`.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/hero` (the card or its page) and the old `/hero.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/hero", get(hero)).route(
        "/hero.html",
        get(|RawQuery(query): RawQuery| async move { moved("/hero", query) }),
    )
}

/// Every theme of the hero card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    HERO_THEMES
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

/// The options of the card, for `GET /options?card=hero`.
pub(crate) fn options() -> Vec<Value> {
    let d = HeroOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Hero, d.theme.id));
    options.extend([
        color("accent", false, ERROR),
        text("name"),
        text("description"),
        text("location"),
        one_of("portrait_color", ids(&["theme", "original"]), "theme"),
        integer("cells", 36, 12, 64, ERROR),
        flag("hide_portrait", d.hide_portrait),
        flag("hide_border", d.hide_border),
        size(),
    ]);
    options
}

/// `/hero`: the hero card of `username`, or the page that builds its URL.
async fn hero(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(PAGE.as_str()).into_response();
    }
    hero_card(&app, &query).await
}

async fn hero_card(app: &App, query: &str) -> Response {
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
    let options = match HeroOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
    {
        Ok(options) => options,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    if let Some(refusal) = refuse_owner(app, &login) {
        return refusal;
    }
    // The profile and its photo are cached, so every theme and color of a
    // user is drawn from one fetch.
    let key = login.to_ascii_lowercase();
    let data = match app.heroes.get(&key, app.ttl) {
        Some(data) => data,
        None => match fetch_hero(app, &login).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.heroes.put(key, Arc::clone(&data), app.ttl);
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
        render_hero(&data, card, &options),
    )
}

async fn fetch_hero(app: &App, login: &str) -> Result<HeroData> {
    let mut result = app.collector.hero(login).await;
    for collector in &app.spare_collectors {
        match &result {
            Err(error) if is_token_failure(&error.to_string()) => {
                result = collector.hero(login).await;
            }
            _ => break,
        }
    }
    result
}
