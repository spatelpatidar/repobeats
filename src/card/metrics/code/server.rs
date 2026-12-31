//! The HTTP side of the card: `/metrics/code` and the options the `/metrics`
//! page builds its form from.

use super::options_schema::{ERROR, flag, integer, look, target, text};
use super::*;
use repobeats::card::{
    METRICS_CODE_MAX_DAYS, METRICS_CODE_MAX_LINES, MetricsCodeOptions, MetricsCodeVisibility,
    render_metrics_code,
};
use serde_json::Value;

/// The card of `username`, or the `/metrics` page with this card selected.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/metrics/code", get(code))
}

/// The options of the card. The page shows those marked `advanced` folded away.
pub(crate) fn options() -> Vec<Value> {
    let d = MetricsCodeOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::MetricsCode, d.theme.id));
    options.push(integer("lines", d.lines, 1, METRICS_CODE_MAX_LINES, ERROR));
    options.push(integer("days", d.days, 0, METRICS_CODE_MAX_DAYS, ERROR));
    options.push(text("languages"));
    let advanced = [
        text("skipped"),
        text("authoring"),
        flag("hide_border", d.hide_border),
    ];
    options.extend(advanced.into_iter().map(|mut option| {
        option["advanced"] = true.into();
        option
    }));
    options
}

async fn code(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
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
    let (card, mut options) = match (card_options(&get), MetricsCodeOptions::from_query(&query)) {
        (Ok(card), Ok(options)) => (card, options),
        (Err(error), _) | (_, Err(error)) => {
            return failure(StatusCode::BAD_REQUEST, &error.to_string());
        }
    };
    // the server's token may read private repositories: their code is never shown
    options.visibility = MetricsCodeVisibility::Public;
    if let Some(refusal) = refuse_owner(&app, &login) {
        return refusal;
    }
    let today = chrono::Utc::now().date_naive();
    let key = format!(
        "{}|{today}|{}",
        login.to_ascii_lowercase(),
        options.collection_key()
    );
    let data = match app.metrics_code.get(&key, app.ttl) {
        Some(data) => data,
        None => match app.collector.metrics_code(&login, &options).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.metrics_code.put(key, Arc::clone(&data), app.ttl);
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
        render_metrics_code(&data, card, &options),
    )
}
