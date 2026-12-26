//! The HTTP side of the stats card: its routes, its page (`page.html`, next
//! to this file), how a query is read, the card and the lists the API serves
//! about it. `src/server/main.rs` merges [`routes`] and calls [`themes`],
//! [`locales`] and [`options`].

use super::options_schema::{
    CLAMPED, ERROR, color, flag, ids, integer, look, many, number, one_of, target, text,
};
use super::*;
use repobeats::card::{STATS_LOCALES, STATS_THEMES, StatsOptions, render_stats};
use serde_json::{Value, json as value};

/// The stats page, at `/stats` without a username.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/stats` (the card or its page) and the old `/stats.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/stats", get(stats)).route(
        "/stats.html",
        get(|RawQuery(query): RawQuery| async move { moved("/stats", query) }),
    )
}

/// Every theme of the stats card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    STATS_THEMES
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

/// The languages of the card's words: `id` and `name`.
pub(crate) fn locales() -> Value {
    locales_of(STATS_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=stats`.
pub(crate) fn options() -> Vec<Value> {
    let d = StatsOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Stats, d.theme.id));
    let all = [
        "stars",
        "commits",
        "prs",
        "prs_merged",
        "prs_merged_percentage",
        "reviews",
        "issues",
        "discussions_started",
        "discussions_answered",
        "contribs",
    ];
    let optional = [
        "prs_merged",
        "prs_merged_percentage",
        "reviews",
        "discussions_started",
        "discussions_answered",
    ];
    options.extend([
        many("hide", ids(&all)),
        many("show", ids(&optional)),
        flag("show_icons", d.show_icons),
        flag("hide_title", d.hide_title),
        flag("hide_border", d.hide_border),
        flag("hide_rank", d.hide_rank),
        flag("include_all_commits", d.include_all_commits),
        integer("commits_year", Value::Null, 2005, 2100, ERROR),
        text("exclude_repo"),
        integer("line_height", d.line_height, 1, 200, ERROR),
        // also never narrower than what the card holds
        number(
            "card_width",
            "integer",
            Value::Null,
            None,
            Some(2_000.0),
            CLAMPED,
        ),
        flag("text_bold", d.text_bold),
        number(
            "border_radius",
            "number",
            value!(d.border_radius),
            Some(0.0),
            Some(50.0),
            ERROR,
        ),
        text("custom_title"),
        one_of("number_format", ids(&["short", "long"]), "short"),
        integer("number_precision", Value::Null, 0, 2, CLAMPED),
        one_of(
            "rank_icon",
            ids(&["default", "github", "percentile"]),
            "default",
        ),
    ]);
    for name in [
        "title_color",
        "ring_color",
        "icon_color",
        "text_color",
        "bg_color",
        "border_color",
    ] {
        options.push(color(name, name == "bg_color", ERROR));
    }
    options
}

/// `/stats`: the stats card of `username`, or the page that builds its URL.
async fn stats(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["user", "username"]) {
        return Html(PAGE.as_str()).into_response();
    }
    stats_card(&app, &query).await
}

async fn stats_card(app: &App, query: &str) -> Response {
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
    let Some(username) = get("username").or_else(|| get("user")) else {
        return failure(
            StatusCode::BAD_REQUEST,
            &ParamError::Missing("username").to_string(),
        );
    };
    let login = match parse_username(username) {
        Ok(login) => login,
        Err(_) => {
            return failure(
                StatusCode::BAD_REQUEST,
                &invalid("username", username, "use a GitHub username").to_string(),
            );
        }
    };
    let card = match card_options(&get) {
        Ok(card) => card,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let options =
        match StatsOptions::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()))) {
            Ok(options) => options,
            Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
        };
    if let Some(refusal) = refuse_owner(app, &login) {
        return refusal;
    }
    // The fetch is cached whole, so every theme, `hide`, `show` and
    // `exclude_repo` of a user is answered from one fetch. Only the year of
    // the commits and the all-commits count change what is fetched.
    let key = format!(
        "{}|{}|{}",
        login.to_ascii_lowercase(),
        options.commits_year.unwrap_or(0),
        options.include_all_commits
    );
    let user = match app.stats.get(&key, app.ttl) {
        Some(user) => user,
        None => match app
            .collector
            .user_stats(&login, options.commits_year, options.include_all_commits)
            .await
        {
            Ok(user) => {
                let user = Arc::new(user);
                app.stats.put(key, Arc::clone(&user), app.ttl);
                user
            }
            Err(error) => return github_failure(&login, &error),
        },
    };
    let data = user.summarize(&options.exclude_repo, options.include_all_commits);
    if wants_json(query) {
        return json(StatusCode::OK, DATA_CACHE, &data);
    }
    match render_stats(&data, card, &options) {
        Ok(body) => svg(StatusCode::OK, "public, max-age=1800", body),
        Err(error) => failure(StatusCode::BAD_REQUEST, &error.to_string()),
    }
}
