//! The HTTP side of the languages card: its routes, its page (`page.html`,
//! next to this file), how a query is read, the card of a repository or a user,
//! and the lists the API serves about it. `src/server/main.rs` merges [`routes`] and
//! calls [`themes`], [`locales`] and [`options`].

use super::options_schema::{
    ERROR, color, color_scheme, flag, ids, integer, look, number, one_of, target, text,
};
use super::*;
use repobeats::card::{
    LANGUAGE_LOCALES, LANGUAGE_THEMES, LanguagesOptions, LanguagesSubject, render_languages,
};
use serde_json::{Value, json as value};

/// The languages page, at `/languages` without a target.
pub(crate) static PAGE: LazyLock<String> = LazyLock::new(|| compose(include_str!("page.html")));

/// `/languages` (the card or its page) and the old `/languages.html` address.
pub(crate) fn routes() -> Router<Arc<App>> {
    Router::new().route("/languages", get(languages)).route(
        "/languages.html",
        get(|RawQuery(query): RawQuery| async move { moved_page("/languages", query) }),
    )
}

/// Every theme of the languages card: `id`, `name` and its colors.
pub(crate) fn themes() -> Vec<Value> {
    LANGUAGE_THEMES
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
    locales_of(LANGUAGE_LOCALES.iter().map(|l| (l.id, l.name)))
}

/// The options of the card, for `GET /options?card=languages`.
pub(crate) fn options() -> Vec<Value> {
    let d = LanguagesOptions::default();
    // One of `repo` and `user` has to be given.
    let mut options = vec![target("repo", false), target("user", false)];
    options.extend(look(CardKind::Languages, d.theme.id));
    options.extend([
        one_of(
            "layout",
            ids(&["normal", "compact", "donut", "donut-vertical", "pie"]),
            d.layout.id(),
        ),
        integer("langs_count", Value::Null, 1, 20, ERROR),
        text("hide"),
        flag("hide_progress", d.hide_progress),
        one_of(
            "stats_format",
            ids(&["percentages", "bytes"]),
            "percentages",
        ),
        integer("card_width", d.width, 280, 1_000, ERROR),
        flag("hide_title", d.hide_title),
        flag("hide_border", d.hide_border),
        number(
            "border_radius",
            "number",
            value!(d.border_radius),
            Some(0.0),
            Some(50.0),
            ERROR,
        ),
        color("title_color", false, ERROR),
        color("text_color", false, ERROR),
        color("bg_color", true, ERROR),
        color("border_color", false, ERROR),
        color_scheme(),
        text("exclude_repo"),
        number(
            "size_weight",
            "number",
            value!(d.size_weight),
            Some(0.0),
            Some(10.0),
            ERROR,
        ),
        number(
            "count_weight",
            "number",
            value!(d.count_weight),
            Some(0.0),
            Some(10.0),
            ERROR,
        ),
        text("custom_title"),
    ]);
    // one of the two weights has to stay above 0
    for option in &mut options {
        if option["name"] == "size_weight" {
            option["not_both_zero"] = value!("count_weight");
        } else if option["name"] == "count_weight" {
            option["not_both_zero"] = value!("size_weight");
        }
    }
    options
}

/// What a languages card is about.
enum LanguagesTarget {
    Repository(RepositoryName),
    User(String),
}

pub(crate) struct LanguagesRequest {
    target: LanguagesTarget,
    card: CardOptions,
    languages: LanguagesOptions,
}

/// `repo=owner/name` (or `user=owner&repo=name`) for one repository, as for
/// the other cards. With no `repo`, `user=name` (`username` and `owner` work
/// too) is every repository that user owns, forks left out.
pub(crate) fn parse_languages_request(query: &str) -> Result<LanguagesRequest, ParamError> {
    let languages = LanguagesOptions::from_query(query)?;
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
    if get("repo").is_some() {
        let RepoRequest {
            repository, card, ..
        } = parse_repo_request(query, CardKind::Languages)?;
        return Ok(LanguagesRequest {
            target: LanguagesTarget::Repository(repository),
            card,
            languages,
        });
    }
    let user = get("user")
        .or_else(|| get("username"))
        .or_else(|| get("owner"))
        .ok_or(ParamError::Conflict(
            "give repo=owner/name for one repository, or user=name for all of a user's repositories",
        ))?;
    let login = parse_username(user).map_err(|_| invalid("user", user, "use a GitHub username"))?;
    let mut card = card_options(&get)?;
    card.kind = CardKind::Languages;
    if let Some(colors) = get("colors") {
        card.colors = Some(parse_colors(colors)?);
    }
    Ok(LanguagesRequest {
        target: LanguagesTarget::User(login),
        card,
        languages,
    })
}

async fn languages(State(app): State<Arc<App>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    if !names_a_target(&query, &["repo", "user", "username", "owner"]) {
        return Html(PAGE.as_str()).into_response();
    }
    languages_card(&app, &query).await
}

/// The languages card of one repository, or of all of a user's repositories.
async fn languages_card(app: &App, query: &str) -> Response {
    let request = match parse_languages_request(query) {
        Ok(request) => request,
        Err(error) => return failure(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let LanguagesRequest {
        target,
        card,
        languages,
    } = request;
    let ttl = app.ttl;
    let body = match target {
        LanguagesTarget::Repository(repository) => {
            if let Some(refusal) = refuse_owner(app, repository.owner()) {
                return refusal;
            }
            let key = repository.to_string().to_ascii_lowercase();
            let data = match app.languages.get(&key, ttl) {
                Some(data) => data,
                None => match app.collector.languages(&repository).await {
                    Ok(data) => {
                        let data = Arc::new(data);
                        app.languages.put(key, Arc::clone(&data), ttl);
                        data
                    }
                    Err(error) => return github_failure(&repository.to_string(), &error),
                },
            };
            if wants_json(query) {
                let body = serde_json::json!({
                    "repository": repository.to_string(),
                    "languages": language_list(&data, "bytes"),
                });
                return json(StatusCode::OK, DATA_CACHE, &body);
            }
            render_languages(&repository, &data, card, &languages)
        }
        LanguagesTarget::User(login) => {
            if let Some(refusal) = refuse_owner(app, &login) {
                return refusal;
            }
            // The data is cached whole, so every `exclude_repo`, weighting,
            // theme and layout of a profile is answered from one fetch.
            let key = login.to_ascii_lowercase();
            let data = match app.user_languages.get(&key, ttl) {
                Some(data) => data,
                None => match app.collector.user_languages(&login).await {
                    Ok(data) => {
                        let data = Arc::new(data);
                        app.user_languages.put(key, Arc::clone(&data), ttl);
                        data
                    }
                    Err(error) => return github_failure(&login, &error),
                },
            };
            let breakdown = data.breakdown(
                &languages.exclude_repo,
                languages.size_weight,
                languages.count_weight,
            );
            if wants_json(query) {
                // With weights other than the default these are scores, not bytes.
                let body = serde_json::json!({
                    "user": &login,
                    "repositories": data.repository_count(&languages.exclude_repo),
                    "languages": language_list(&breakdown, "score"),
                });
                return json(StatusCode::OK, DATA_CACHE, &body);
            }
            let subject = LanguagesSubject::User {
                login: &login,
                repositories: data.repository_count(&languages.exclude_repo),
            };
            render_languages(subject, &breakdown, card, &languages)
        }
    };
    svg(StatusCode::OK, "public, max-age=1800", body)
}

fn language_list(languages: &LanguageBreakdown, value: &str) -> Vec<serde_json::Value> {
    languages
        .iter()
        .map(|(name, size)| serde_json::json!({ "name": name, value: size }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_languages_request_is_a_repository_or_a_user() {
        let target = |query: &str| parse_languages_request(query).map(|r| r.target);
        assert!(matches!(
            target("repo=octocat/hello&theme=nord"),
            Ok(LanguagesTarget::Repository(_))
        ));
        assert!(matches!(
            target("user=octocat&layout=donut&exclude_repo=a,b"),
            Ok(LanguagesTarget::User(login)) if login == "octocat"
        ));
        // A repository wins when both are given, and `user=` is its owner.
        assert!(matches!(
            target("user=octocat&repo=hello"),
            Ok(LanguagesTarget::Repository(_))
        ));
        assert!(target("layout=donut").is_err());
        assert!(target("user=-bad-").is_err());
        assert!(target("user=octocat&theme=nope").is_err());
        // Graph-only themes are not languages themes.
        assert!(target("user=octocat&theme=github-dimmed").is_ok());
    }
}
