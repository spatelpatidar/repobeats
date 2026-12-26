//! The HTTP side of the graph card: its routes, its page (`page.html`, next to
//! this file), how a query is read, and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] into the server and calls [`themes`],
//! [`locales`] and [`options`] for `/themes`, `/locales` and `/options`.

use super::options_schema::{
    CLAMPED, ERROR, color, flag, ids, integer, look, one_of, size, target, text,
};
use super::*;
use repobeats::card::{GRAPH_LOCALES, GRAPH_THEMES, GraphOptions, graph_dates, render_graph};
use serde_json::{Value, json as value};

/// The graph page, at `/`.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/` (the page), `/graph` (the card) and the old `/index.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/", get(page))
        .route("/graph", get(graph))
        .route(
            "/index.html",
            get(|RawQuery(query): RawQuery| async move { moved("/", query) }),
        )
}

/// Every theme of the graph: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    GRAPH_THEMES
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

/// The languages of the graph: `id` and `name`.
pub(crate) fn locales() -> Value {
    locales_of(GRAPH_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the graph, for `GET /options?card=graph`.
pub(crate) fn options() -> Vec<Value> {
    let d = GraphOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Graph, d.theme.id));
    options.extend([
        integer("days", 31, 1, 365, ERROR),
        value!({ "name": "from", "type": "date", "default": null, "requires": "to" }),
        value!({ "name": "to", "type": "date", "default": null, "requires": "from" }),
        flag("area", d.area),
        flag("grid", d.grid),
        flag("smooth", d.smooth),
        flag("hide_title", d.hide_title),
        text("custom_title"),
        one_of(
            "labels",
            ids(&["auto", "date", "number", "sideways", "none"]),
            "auto",
        ),
        flag("hide_axis_titles", d.hide_axis_titles),
        flag("hide_summary", d.hide_summary),
        flag("hide_border", d.hide_border),
        integer("radius", d.radius, 0, 16, CLAMPED),
        integer("height", d.height, 200, 600, CLAMPED),
        size(),
    ]);
    for name in [
        "bg_color",
        "border_color",
        "color",
        "title_color",
        "line",
        "point",
        "area_color",
    ] {
        options.push(color(name, name == "bg_color", ERROR));
    }
    options
}

/// The query string, split into the username, the card options shared with
/// the other cards, and the graph options.
pub(crate) struct GraphRequest {
    username: String,
    card: CardOptions,
    graph: GraphOptions,
}

pub(crate) fn parse_request(query: &str) -> Result<GraphRequest, ParamError> {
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

    let username = get("username")
        .or_else(|| get("user"))
        .ok_or(ParamError::Missing("username"))?;
    let username = parse_username(username)
        .map_err(|_| invalid("username", username, "use a GitHub username"))?;

    let card = card_options(&get)?;
    Ok(GraphRequest {
        username,
        card,
        graph: GraphOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())))?,
    })
}

async fn page() -> Html<&'static str> {
    Html(PAGE.as_str())
}

async fn graph(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    let request = match parse_request(&query) {
        Ok(request) => request,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let today = Utc::now().date_naive();
    // Reject a bad date range before spending a GitHub request on it.
    if let Err(error) = graph_dates(&request.graph, today) {
        return failure(StatusCode::BAD_REQUEST, &error.to_string());
    }
    let calendar = match app.calendar(&request.username, today).await {
        Ok(calendar) => calendar,
        Err(error) => {
            return github_failure(&request.username, &error);
        }
    };
    if wants_json(&query)
        && let Ok((from, to)) = graph_dates(&request.graph, today)
    {
        let days: Vec<_> = calendar
            .days
            .iter()
            .copied()
            .filter(|(date, _)| (from..=to).contains(date))
            .collect();
        let body = calendar_json(&calendar.login, calendar.name.as_deref(), &days);
        return json(StatusCode::OK, DATA_CACHE, &body);
    }
    match render_graph(&calendar, today, request.card, &request.graph) {
        Ok(body) => svg(StatusCode::OK, "public, max-age=1800", body),
        Err(error) => failure(StatusCode::BAD_REQUEST, &error.to_string()),
    }
}
