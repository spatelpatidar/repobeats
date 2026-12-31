//! The HTTP side of the card: `/metrics/calendar` and the options the
//! `/metrics` page builds its form from.

use super::options_schema::{ERROR, flag, ids, integer, look, one_of, target};
use super::*;
use repobeats::card::{
    METRICS_CALENDAR_MAX_YEARS, MetricsCalendarOptions, render_metrics_calendar,
};
use serde_json::Value;

/// The card of `username`, or the `/metrics` page with this card selected.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/metrics/calendar", get(calendar))
}

/// The options of the card. The page shows those marked `advanced` folded away.
pub(crate) fn options() -> Vec<Value> {
    let d = MetricsCalendarOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::MetricsCalendar, d.theme.id));
    options.push(integer(
        "limit",
        d.limit,
        0,
        METRICS_CALENDAR_MAX_YEARS,
        ERROR,
    ));
    options.push(one_of("scale", ids(&["green", "accent"]), "green"));
    let mut border = flag("hide_border", d.hide_border);
    border["advanced"] = true.into();
    options.push(border);
    options
}

async fn calendar(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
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
    let (card, options) = match (
        card_options(&get),
        MetricsCalendarOptions::from_query(&query),
    ) {
        (Ok(card), Ok(options)) => (card, options),
        (Err(error), _) | (_, Err(error)) => {
            return failure(StatusCode::BAD_REQUEST, &error.to_string());
        }
    };
    if let Some(refusal) = refuse_owner(&app, &login) {
        return refusal;
    }
    let key = format!("{}|{}", login.to_ascii_lowercase(), options.limit);
    let data = match app.metrics_calendar.get(&key, app.ttl) {
        Some(data) => data,
        None => {
            let today = chrono::Utc::now().date_naive();
            match app
                .collector
                .metrics_calendar(&login, options.limit, today)
                .await
            {
                Ok(data) => {
                    let data = Arc::new(data);
                    app.metrics_calendar.put(key, Arc::clone(&data), app.ttl);
                    data
                }
                Err(error) => return github_failure(&login, &error),
            }
        }
    };
    if wants_json(&query) {
        return json(StatusCode::OK, DATA_CACHE, &*data);
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_metrics_calendar(&data, card, &options),
    )
}
