//! The HTTP side of the card: `/metrics/habits` and the options the `/metrics`
//! page builds its form from.

use super::options_schema::{ERROR, flag, integer, look, target, text};
use super::*;
use repobeats::card::{
    METRICS_HABITS_MAX_DAYS, METRICS_HABITS_MAX_FROM, METRICS_HABITS_MAX_LANGUAGES,
    METRICS_HABITS_MAX_UTC_OFFSET, METRICS_HABITS_MIN_UTC_OFFSET, MetricsHabitsOptions,
    MetricsHabitsVisibility, render_metrics_habits,
};
use serde_json::Value;

/// The card of `username`, or the `/metrics` page with this card selected.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/metrics/habits", get(habits))
}

/// The options of the card. The page shows those marked `advanced` folded away.
pub(crate) fn options() -> Vec<Value> {
    let d = MetricsHabitsOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::MetricsHabits, d.theme.id));
    options.push(flag("facts", d.facts));
    options.push(flag("charts", d.charts));
    options.push(integer("days", d.days, 1, METRICS_HABITS_MAX_DAYS, ERROR));
    options.push(serde_json::json!({
        "name": "utc_offset",
        "type": "integer",
        "default": d.utc_offset,
        "min": METRICS_HABITS_MIN_UTC_OFFSET,
        "max": METRICS_HABITS_MAX_UTC_OFFSET,
        "out_of_range": ERROR,
    }));
    for mut option in [
        flag("trim", d.trim),
        integer("from", d.from, 1, METRICS_HABITS_MAX_FROM, ERROR),
        text("skipped"),
        integer(
            "languages_limit",
            d.languages_limit,
            0,
            METRICS_HABITS_MAX_LANGUAGES,
            ERROR,
        ),
        text("languages_threshold"),
        text("authoring"),
        flag("hide_border", d.hide_border),
    ] {
        option["advanced"] = true.into();
        options.push(option);
    }
    options
}

async fn habits(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(metrics_server::PAGE.as_str()).into_response();
    }
    let (login, card) = match metrics_server::user_request(&query) {
        Ok(request) => request,
        Err(response) => return *response,
    };
    let mut options = match MetricsHabitsOptions::from_query(&query) {
        Ok(options) => options,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    // the server's token may read private repositories: never read one
    options.visibility = MetricsHabitsVisibility::Public;
    if let Some(refusal) = refuse_owner(&app, &login) {
        return refusal;
    }
    let key = format!(
        "{}|{}",
        login.to_ascii_lowercase(),
        options.collection_key()
    );
    let data = match app.metrics_habits.get(&key, app.ttl) {
        Some(data) => data,
        None => match app.collector.metrics_habits(&login, &options).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.metrics_habits.put(key, Arc::clone(&data), app.ttl);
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
        render_metrics_habits(&data, card, &options),
    )
}
