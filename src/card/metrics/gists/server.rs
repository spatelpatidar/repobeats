//! The HTTP side of the card: `/metrics/gists` and the options the `/metrics`
//! page builds its form from.

use super::options_schema::{flag, look, target};
use super::*;
use repobeats::card::{MetricsGistsOptions, render_metrics_gists};
use serde_json::Value;

/// The card of `username`, or the `/metrics` page with this card selected.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/metrics/gists", get(gists))
}

/// The options of the card. The page shows those marked `advanced` folded away.
pub(crate) fn options() -> Vec<Value> {
    let d = MetricsGistsOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::MetricsGists, d.theme.id));
    let mut border = flag("hide_border", d.hide_border);
    border["advanced"] = true.into();
    options.push(border);
    options
}

async fn gists(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(metrics_server::PAGE.as_str()).into_response();
    }
    let (login, card) = match metrics_server::user_request(&query) {
        Ok(request) => request,
        Err(response) => return *response,
    };
    let options = match MetricsGistsOptions::from_query(&query) {
        Ok(options) => options,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    if let Some(refusal) = refuse_owner(&app, &login) {
        return refusal;
    }
    let key = login.to_ascii_lowercase();
    let data = match app.metrics_gists.get(&key, app.ttl) {
        Some(data) => data,
        // the server's token may read secret gists: never count one
        None => match app.collector.metrics_gists(&login, true).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.metrics_gists.put(key, Arc::clone(&data), app.ttl);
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
        render_metrics_gists(&data, card, &options),
    )
}
