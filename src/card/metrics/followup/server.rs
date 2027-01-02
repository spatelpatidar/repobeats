//! The HTTP side of the card: `/metrics/followup` and the options the
//! `/metrics` page builds its form from.

use super::options_schema::{flag, ids, look, many, target};
use super::*;
use repobeats::card::{MetricsFollowupOptions, render_metrics_followup};
use serde_json::Value;

/// The card of `username`, or the `/metrics` page with this card selected.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/metrics/followup", get(followup))
}

/// The options of the card. The page shows those marked `advanced` folded away.
pub(crate) fn options() -> Vec<Value> {
    let d = MetricsFollowupOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::MetricsFollowup, d.theme.id));
    options.push(many("sections", ids(&["repositories", "user"])));
    options.push(flag("indepth", d.indepth));
    options.push(flag("archived", d.archived));
    let mut border = flag("hide_border", d.hide_border);
    border["advanced"] = true.into();
    options.push(border);
    options
}

async fn followup(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(metrics_server::PAGE.as_str()).into_response();
    }
    let (login, card) = match metrics_server::user_request(&query) {
        Ok(request) => request,
        Err(response) => return *response,
    };
    let options = match MetricsFollowupOptions::from_query(&query) {
        Ok(options) => options,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    if let Some(refusal) = refuse_owner(&app, &login) {
        return refusal;
    }
    let key = format!(
        "{}|{}",
        login.to_ascii_lowercase(),
        options.collection_key()
    );
    let data = match app.metrics_followup.get(&key, app.ttl) {
        Some(data) => data,
        // the server's token may read private repositories: never count one
        None => match app.collector.metrics_followup(&login, &options, true).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.metrics_followup.put(key, Arc::clone(&data), app.ttl);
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
        render_metrics_followup(&data, card, &options),
    )
}
