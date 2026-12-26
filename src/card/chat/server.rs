//! The HTTP side of the chat card: its routes, its page (`page.html`, next
//! to this file), the card and the lists the API serves about it.
//! `src/server/main.rs` merges [`routes`] and calls [`themes`], [`locales`] and
//! [`options`].

use super::options_schema::{
    CLAMPED, IGNORED, color, flag, ids, integer, look, number, one_of, size, target, text,
};
use super::*;
use repobeats::card::{
    AvatarSource, CHAT_LOCALES, CHAT_THEMES, ChatData, ChatLayout, ChatOptions, render_chat,
};
use serde_json::{Value, json};

/// The chat page, at `/chat` without `username=`.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/chat` (the card or its page) and the made-up card the page shows.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/chat", get(chat))
        .route("/chat/sample.svg", get(chat_sample))
}

/// Every theme of the chat card: `id`, `name` and its swatch colors.
pub(crate) fn themes() -> Vec<Value> {
    CHAT_THEMES
        .iter()
        .map(|theme| {
            let palette = theme.palette(ChatLayout::Default);
            json!({
                "id": theme.id,
                "name": theme.name,
                "bg": palette.bg,
                "recv": palette.recv_bg,
                "sent": palette.sent_bg,
                "text": palette.recv_text,
            })
        })
        .collect()
}

/// The languages of the card's words: `id` and `name`.
pub(crate) fn locales() -> Value {
    locales_of(CHAT_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=chat`.
pub(crate) fn options() -> Vec<Value> {
    let d = ChatOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Chat, d.theme.id));
    options.extend([
        one_of(
            "layout",
            ids(&[
                "default",
                "whatsapp",
                "imessage",
                "instagram",
                "telegram",
                "messenger",
            ]),
            "default",
        ),
        text("name"),
        text("status"),
        text("label"),
        // an https address works in the GitHub Action only
        one_of("avatar", ids(&["github", "none"]), "github"),
        text("messages"),
        json!({ "name": "show_time", "type": "boolean", "default": null }),
        json!({ "name": "show_input", "type": "boolean", "default": null }),
        json!({ "name": "time", "type": "time", "default": "09:41", "invalid": IGNORED }),
        integer("width", Value::Null, 320, 1_400, CLAMPED),
        flag("hide_border", d.hide_border),
        number(
            "border_radius",
            "number",
            json!(d.border_radius),
            Some(0.0),
            Some(60.0),
            IGNORED,
        ),
        size(),
    ]);
    for name in [
        "bg_color",
        "header_color",
        "text_color",
        "sent_color",
        "sent_text_color",
        "recv_color",
        "accent_color",
    ] {
        options.push(color(name, false, IGNORED));
    }
    options
}

/// `/chat`: the chat card of `username`, or the page that builds its URL.
async fn chat(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(PAGE.as_str()).into_response();
    }
    chat_card(&app, &query).await
}

async fn chat_card(app: &App, query: &str) -> Response {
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
    let Some(username) = get("username").or_else(|| get("user")) else {
        return failure(
            StatusCode::BAD_REQUEST,
            &ParamError::Missing("username").to_string(),
        );
    };
    let Ok(login) = parse_username(username) else {
        let error = invalid("username", username, "use a GitHub username");
        return failure(StatusCode::BAD_REQUEST, &error.to_string());
    };
    let card = match card_options(&get) {
        Ok(card) => card,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let options = match ChatOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
    {
        Ok(options) => options,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    // The server never fetches an address a visitor chose. Only the GitHub
    // avatar of the user can be shown here; `avatar=https://…` is for the Action.
    if matches!(options.avatar, AvatarSource::Url(_)) {
        let error = invalid(
            "avatar",
            "an address",
            "use none, or leave it out for the GitHub avatar (an https address works in the Action only)",
        );
        return failure(StatusCode::BAD_REQUEST, &error.to_string());
    }
    if let Some(refusal) = refuse_owner(app, &login) {
        return refusal;
    }
    // The profile, repositories and avatar are cached, so every layout, theme
    // and language of a user is drawn from one fetch.
    let key = login.to_ascii_lowercase();
    let data = match app.chats.get(&key, app.ttl) {
        Some(data) => data,
        None => match fetch_chat(app, &login).await {
            Ok(data) => {
                let data = Arc::new(data);
                app.chats.put(key, Arc::clone(&data), app.ttl);
                data
            }
            Err(error) => return github_failure(&login, &error),
        },
    };
    if wants_json(query) {
        return json(StatusCode::OK, DATA_CACHE, &*data);
    }
    svg(
        StatusCode::OK,
        "public, max-age=1800",
        render_chat(&data, card, &options),
    )
}

async fn fetch_chat(app: &App, login: &str) -> Result<ChatData> {
    let avatar = AvatarSource::GitHub;
    let mut result = app.collector.chat(login, &avatar).await;
    for collector in &app.spare_collectors {
        match &result {
            Err(error) if is_token_failure(&error.to_string()) => {
                result = collector.chat(login, &avatar).await;
            }
            _ => break,
        }
    }
    result
}

/// A chat card of made-up data, for the page above. `layout`, `theme` and
/// `locale` (and the other chat options) are read from the query; what is left
/// out is picked at random, so every visit shows a different card. Nothing is
/// fetched from GitHub.
async fn chat_sample(RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    let mut options = match ChatOptions::from_query(&query) {
        Ok(options) => options,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let asked = |name: &str| {
        form_urlencoded::parse(query.as_bytes())
            .any(|(key, value)| key.eq_ignore_ascii_case(name) && !value.trim().is_empty())
    };
    let pick = Utc::now().timestamp_subsec_nanos() as usize;
    if !asked("layout") {
        options.layout = ChatLayout::ALL[pick % ChatLayout::ALL.len()];
    }
    if !asked("theme") {
        options.theme = &CHAT_THEMES[(pick / 7) % CHAT_THEMES.len()];
    }
    if !asked("locale") {
        options.locale = &CHAT_LOCALES[(pick / 97) % CHAT_LOCALES.len()];
    }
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
    let card = match card_options(&get) {
        Ok(card) => card,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let svg = render_chat(&ChatData::sample(), card, &options);
    self::svg(StatusCode::OK, "no-store", svg)
}
