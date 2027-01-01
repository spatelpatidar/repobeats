//! The HTTP side of the card: `/metrics/contributors` and the options the
//! `/metrics` page builds its form from.

use super::options_schema::{ERROR, flag, ids, integer, look, many, target, text};
use super::*;
use repobeats::card::{
    METRICS_CONTRIBUTORS_MAX_LIMIT, MetricsContributorsOptions, render_metrics_contributors,
};
use serde_json::Value;

/// The card of one repository, or the `/metrics` page with this card selected.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/metrics/contributors", get(contributors))
}

/// The options of the card. The page shows those marked `advanced` folded away.
pub(crate) fn options() -> Vec<Value> {
    let d = MetricsContributorsOptions::default();
    let mut options = vec![target("repo", true), target("username", false)];
    options.extend(look(CardKind::MetricsContributors, d.theme.id));
    options.push(flag("contributions", d.contributions));
    options.push(integer(
        "limit",
        d.limit,
        1,
        METRICS_CONTRIBUTORS_MAX_LIMIT,
        ERROR,
    ));
    options.push(text("base"));
    options.push(text("head"));
    options.push(many("sections", ids(&["contributors", "categories"])));
    let advanced = [
        text("ignored"),
        text("categories"),
        flag("hide_border", d.hide_border),
    ];
    options.extend(advanced.into_iter().map(|mut option| {
        option["advanced"] = true.into();
        option
    }));
    options
}

async fn contributors(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo"]) {
        return Html(metrics_server::PAGE.as_str()).into_response();
    }
    let request = parse_repo_request(&query, CardKind::MetricsContributors);
    let options = MetricsContributorsOptions::from_query(&query);
    let (
        RepoRequest {
            repository, card, ..
        },
        options,
    ) = match (request, options) {
        (Ok(request), Ok(options)) => (request, options),
        (Err(error), _) | (_, Err(error)) => {
            return failure(StatusCode::BAD_REQUEST, &error.to_string());
        }
    };
    if let Some(refusal) = refuse_owner(&app, repository.owner()) {
        return refusal;
    }
    let name = repository.to_string();
    let key = format!("{}|{}", name.to_ascii_lowercase(), options.collection_key());
    let data = match app.metrics_contributors.get(&key, app.ttl) {
        Some(data) => data,
        // the server's token may read private repositories: never show one
        None => match app
            .collector
            .metrics_contributors(&repository, &options, true)
            .await
        {
            Ok(data) => {
                let data = Arc::new(data);
                app.metrics_contributors
                    .put(key, Arc::clone(&data), app.ttl);
                data
            }
            Err(error) => return github_failure(&name, &error),
        },
    };
    if wants_json(&query) {
        return json(StatusCode::OK, DATA_CACHE, &*data);
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_metrics_contributors(&data, card, &options),
    )
}
