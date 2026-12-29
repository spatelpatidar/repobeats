//! The HTTP side of the card: `/metrics/achievements` and the options the
//! `/metrics` page builds its form from.

use super::options_schema::{ERROR, flag, ids, integer, look, many, one_of, target};
use super::*;
use repobeats::card::{
    ACHIEVEMENT_IDS, ACHIEVEMENTS_MAX_LIMIT, AchievementsOptions, OVERVIEW_THEMES,
    render_metrics_achievements,
};
use serde_json::Value;

/// The card of `username`, or the `/metrics` page with this card selected.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/metrics/achievements", get(achievements))
}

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

/// The options of the card. The page shows those marked `advanced` folded away.
pub(crate) fn options() -> Vec<Value> {
    let d = AchievementsOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::MetricsAchievements, d.theme.id));
    options.push(one_of("display", ids(&["detailed", "compact"]), "detailed"));
    options.push(one_of("threshold", ids(&["S", "A", "B", "C", "X"]), "C"));
    let advanced = [
        flag("secrets", d.secrets),
        integer("limit", d.limit, 0, ACHIEVEMENTS_MAX_LIMIT, ERROR),
        many("only", ids(&ACHIEVEMENT_IDS)),
        many("ignored", ids(&ACHIEVEMENT_IDS)),
        flag("hide_border", d.hide_border),
    ];
    options.extend(advanced.into_iter().map(|mut option| {
        option["advanced"] = true.into();
        option
    }));
    options
}

async fn achievements(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(metrics_server::PAGE.as_str()).into_response();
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
    let username = get("username").or_else(|| get("user")).unwrap_or_default();
    let Ok(login) = parse_username(username) else {
        let error = invalid("username", username, "use a GitHub username");
        return failure(StatusCode::BAD_REQUEST, &error.to_string());
    };
    let (card, options) = match (card_options(&get), AchievementsOptions::from_query(&query)) {
        (Ok(card), Ok(options)) => (card, options),
        (Err(error), _) | (_, Err(error)) => {
            return failure(StatusCode::BAD_REQUEST, &error.to_string());
        }
    };
    if let Some(refusal) = refuse_owner(&app, &login) {
        return refusal;
    }
    let key = login.to_ascii_lowercase();
    let data = match app.achievements.get(&key, app.ttl) {
        Some(data) => data,
        None => match app.collector.metrics_achievements(&login).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.achievements.put(key, Arc::clone(&data), app.ttl);
                data
            }
            Err(error) => return github_failure(&login, &error),
        },
    };
    if wants_json(&query) {
        return json(StatusCode::OK, DATA_CACHE, &*data);
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_metrics_achievements(&data, Utc::now(), card, &options),
    )
}
