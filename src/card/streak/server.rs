//! The HTTP side of the streak card: its routes, its page (`page.html`, next
//! to this file), how a query is read, the card and the lists the API serves
//! about it. `src/server/main.rs` merges [`routes`] and calls [`themes`],
//! [`locales`] and [`options`].

use super::options_schema::{
    CLAMPED, ERROR, color, flag, ids, integer, look, many, number, one_of, target, text,
};
use super::*;
use repobeats::card::{
    STREAK_LOCALES, STREAK_THEMES, StreakOptions, compute_streak, render_streak,
};
use serde_json::{Value, json as value};

/// The streak page, at `/streak` without a username.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/streak` (the card or its page) and the old `/streak.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/streak", get(streak)).route(
        "/streak.html",
        get(|RawQuery(query): RawQuery| async move { moved("/streak", query) }),
    )
}

/// Every theme of the streak card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    STREAK_THEMES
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
    locales_of(STREAK_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=streak`.
pub(crate) fn options() -> Vec<Value> {
    let d = StreakOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Streak, d.theme.id));
    options.extend([
        one_of("mode", ids(&["daily", "weekly"]), "daily"),
        integer("starting_year", Value::Null, 1970, 2100, ERROR),
        many(
            "exclude_days",
            ids(&["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]),
        ),
        flag("hide_total_contributions", false),
        flag("hide_current_streak", false),
        flag("hide_longest_streak", false),
        flag("short_numbers", false),
        // never narrower than 100 for each column shown
        integer("card_width", 495, 100, 2_000, CLAMPED),
        integer("card_height", 195, 170, 1_000, CLAMPED),
        number(
            "border_radius",
            "number",
            value!(d.border_radius),
            Some(0.0),
            Some(50.0),
            ERROR,
        ),
        flag("hide_border", false),
        text("date_format"),
        color("background", true, ERROR),
    ]);
    for name in [
        "border",
        "stroke",
        "ring",
        "fire",
        "currStreakNum",
        "sideNums",
        "currStreakLabel",
        "sideLabels",
        "dates",
        "excludeDaysLabel",
    ] {
        options.push(color(name, false, ERROR));
    }
    options
}

/// `/streak`: the streak card of `username`, or the page that builds its URL.
async fn streak(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(PAGE.as_str()).into_response();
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
        Some(stats) if wants_json(query) => json(StatusCode::OK, DATA_CACHE, &stats),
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
