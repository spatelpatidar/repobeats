//! The `/metrics` page and the list it is built from.

use super::options_schema::options_of;
use super::*;
use repobeats::card::METRICS_CARDS;
use serde_json::{Value, json};

/// One page for every metrics card; it reads the card from its own address.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/metrics", get(|| async { Html(PAGE.as_str()) }))
        .route("/metrics/cards", get(cards))
}

/// Every metrics card, with the options of those that are ready. Public, unlike
/// `/options`, because the page needs it without an API key.
async fn cards() -> Response {
    let list: Vec<Value> = METRICS_CARDS
        .iter()
        .map(|card| {
            let id = format!("metrics_{}", card.id);
            let options = CARDS
                .iter()
                .find(|info| info.id == id)
                .map(|info| options_of(info.kind));
            json!({
                "id": card.id,
                "card": id,
                "name": card.name,
                "group": card.group,
                "ready": card.ready,
                "options": options,
            })
        })
        .collect();
    json(StatusCode::OK, LIST_CACHE, &list)
}

/// The user and the look a query asks for, or the answer that says what is
/// wrong with it.
pub(crate) fn user_request(query: &str) -> Result<(String, CardOptions), Box<Response>> {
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
    let wrong = |error: ParamError| Box::new(failure(StatusCode::BAD_REQUEST, &error.to_string()));
    let username = get("username").or_else(|| get("user")).unwrap_or_default();
    let login = parse_username(username)
        .map_err(|_| wrong(invalid("username", username, "use a GitHub username")))?;
    let card = card_options(&get).map_err(wrong)?;
    Ok((login, card))
}
