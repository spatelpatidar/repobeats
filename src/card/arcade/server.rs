//! The HTTP side of the arcade card: its routes, its page (`page.html`, next
//! to this file), the card and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`] and
//! [`options`].

use super::options_schema::{ERROR, flag, look, number, one_of, size, target};
use super::*;
use repobeats::card::{
    ARCADE_FILLS, ARCADE_GAMES, ARCADE_PICKS, ARCADE_SPEED_MAX, ARCADE_SPEED_MIN, ARCADE_THEMES,
    ARCADE_VIEWS, ArcadeGameInfo, ArcadeOptions, Choice, arcade_icon, render_arcade,
};
use serde_json::{Value, json};

/// The arcade page, at `/arcade` without `username=`.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/arcade` (the card or its page), the lists its page reads and the old
/// `/arcade.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/arcade", get(arcade))
        .route("/arcade/games", get(arcade_games))
        .route("/arcade/options", get(arcade_options))
        .route(
            "/arcade.html",
            get(|RawQuery(query): RawQuery| async move { moved("/arcade", query) }),
        )
}

/// Every theme of the arcade card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    ARCADE_THEMES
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

/// The options of the card, for `GET /options?card=arcade`.
pub(crate) fn options() -> Vec<Value> {
    let d = ArcadeOptions::default();
    let games = games_by_name()
        .into_iter()
        .map(|g| json!({ "id": g.id, "label": g.name, "icon": arcade_icon(g.id) }))
        .collect();
    let mut options = vec![
        target("username", true),
        one_of("game", games, d.game.info().id),
    ];
    options.extend(look(CardKind::Arcade, d.theme.id));
    options.extend([
        choices("view", &ARCADE_VIEWS, d.view),
        number(
            "speed",
            "number",
            json!(d.speed),
            Some(ARCADE_SPEED_MIN),
            Some(ARCADE_SPEED_MAX),
            ERROR,
        ),
        choices("fill", &ARCADE_FILLS, d.fill),
        choices("pick", &ARCADE_PICKS, d.pick),
        number("seed", "integer", json!(d.seed), Some(0.0), None, ERROR),
        flag("hide_border", d.hide_border),
        size(),
    ]);
    options
}

fn choices<T: Copy + PartialEq>(name: &str, all: &[Choice<T>], default: T) -> Value {
    let values = all
        .iter()
        .map(|c| {
            let icon = arcade_icon(&format!("{name}-{}", c.id));
            json!({ "id": c.id, "label": c.label, "icon": icon })
        })
        .collect();
    let default = all.iter().find(|c| c.value == default).map(|c| c.id);
    one_of(name, values, default)
}

/// The games from A to Z, the order the lists of the API have. `ARCADE_GAMES`
/// keeps the order in which the games were added.
fn games_by_name() -> Vec<&'static ArcadeGameInfo> {
    let mut games: Vec<_> = ARCADE_GAMES.iter().collect();
    games.sort_by_key(|game| game.name);
    games
}

/// The games of the card: `id`, `name`, `description` and `options`.
pub(crate) fn game_list() -> Vec<serde_json::Value> {
    games_by_name()
        .into_iter()
        .map(|game| {
            serde_json::json!({
                "id": game.id,
                "name": game.name,
                "description": game.description,
                "options": game.options,
                "icon": arcade_icon(game.id),
            })
        })
        .collect()
}

/// `GET /arcade/games`: the games of the arcade card.
async fn arcade_games() -> Response {
    json(StatusCode::OK, LIST_CACHE, &game_list())
}

/// `GET /arcade/options`: the options the arcade page fills its dropdowns from.
/// Open like `/arcade/games`, because a page cannot hold an API key.
async fn arcade_options() -> Response {
    let body = serde_json::json!({ "card": "arcade", "options": options_of(CardKind::Arcade) });
    json(StatusCode::OK, LIST_CACHE, &body)
}

/// `/arcade`: the arcade card of `username`, or the page that builds its URL.
async fn arcade(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(PAGE.as_str()).into_response();
    }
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
        match ArcadeOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()))) {
            Ok(options) => options,
            Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
        };
    if let Some(refusal) = refuse_owner(&app, &login) {
        return refusal;
    }
    // The calendar is the one the graph card caches.
    let calendar = match app.calendar(&login, Utc::now().date_naive()).await {
        Ok(calendar) => calendar,
        Err(error) => return github_failure(&login, &error),
    };
    if wants_json(&query) {
        let body = calendar_json(&calendar.login, calendar.name.as_deref(), &calendar.days);
        return json(StatusCode::OK, DATA_CACHE, &body);
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_arcade(&calendar, card, &options),
    )
}
