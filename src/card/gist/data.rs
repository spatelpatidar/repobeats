//! What the gist card knows about a gist, and how it is read from GitHub.
//!
//! [`GistData::from_json`] reads the body of `GET /gists/{id}`, which
//! `Collector::gist` fetches with one request. That needs no token for a
//! public gist. GitHub's REST API does not give the number of stars of a gist,
//! so with a token `Collector::gist` also asks GraphQL ([`GIST_COUNTS_QUERY`])
//! and [`GistData::with_counts`] adds the stars and the exact number of forks.
//! Without a token the card shows no star count.
//!
//! The name is that of the first file, the language is the one with the most
//! bytes over all the files, and the language colors are those of the pin
//! card, as in github-readme-stats.

use serde_json::Value;

use crate::card::language_color;

/// The color of a language the list does not know, and of "Unspecified".
const UNSPECIFIED_COLOR: &str = "#858585";

/// Asks for what the REST API leaves out: stars and forks of one gist.
pub const GIST_COUNTS_QUERY: &str = "
query gistCounts($login: String!, $name: String!) {
    user(login: $login) {
        gist(name: $name) {
            stargazerCount
            forks {
                totalCount
            }
        }
    }
}
";

/// The id of a gist as GitHub spells it (letters and digits), or `None`, so
/// an id from a query can never change the route that is requested.
pub fn parse_gist_id(value: &str) -> Option<String> {
    let id = value.trim();
    (!id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        .then(|| id.to_owned())
}

/// The main language of a gist.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GistLanguage {
    pub name: String,
    /// `#rrggbb`.
    pub color: &'static str,
}

/// Everything the gist card shows about a gist.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GistData {
    /// The owner's login, `anonymous` for a gist without an owner.
    pub owner: String,
    /// The name of the first file.
    pub name: String,
    /// `octocat/hello.rs`: the owner and the first file.
    pub name_with_owner: String,
    pub description: Option<String>,
    /// `Unspecified` (grey) when no file has a language.
    pub language: GistLanguage,
    /// `None` when GitHub was not asked (no token): the card leaves it out.
    pub stars: Option<u64>,
    pub forks: Option<u64>,
}

impl GistData {
    /// Reads the body of `GET /gists/{id}`. `None` when the shape is
    /// unexpected, there is no file, or the gist is secret: like the pin card,
    /// a gist card is only drawn for a public gist, so a card on a public page
    /// cannot give away a secret one.
    pub fn from_json(gist: &Value) -> Option<Self> {
        if !gist["public"].as_bool().unwrap_or(false) {
            return None;
        }
        let files = gist["files"].as_object()?;
        let owner = gist["owner"]["login"]
            .as_str()
            .map_or_else(|| "anonymous".to_owned(), str::to_owned);

        // `(name, size)` per language, in the order the files come.
        let mut sizes: Vec<(String, u64)> = Vec::new();
        let mut first_name = None;
        for (key, file) in files {
            let name = file["filename"].as_str().unwrap_or(key).to_owned();
            if first_name.is_none() {
                first_name = Some(name);
            }
            let Some(language) = file["language"].as_str().filter(|name| !name.is_empty()) else {
                continue;
            };
            let size = file["size"].as_u64().unwrap_or(0);
            match sizes.iter_mut().find(|(name, _)| name == language) {
                Some((_, total)) => *total += size,
                None => sizes.push((language.to_owned(), size)),
            }
        }
        let name = first_name?;

        // The biggest language; on a tie the one that came first.
        let mut primary: Option<&(String, u64)> = None;
        for entry in &sizes {
            if primary.is_none_or(|best| entry.1 > best.1) {
                primary = Some(entry);
            }
        }
        let language = primary.map_or_else(
            || GistLanguage {
                name: "Unspecified".to_owned(),
                color: UNSPECIFIED_COLOR,
            },
            |(name, _)| GistLanguage {
                name: name.clone(),
                color: known_color(name),
            },
        );

        let description = gist["description"]
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        Some(Self {
            name_with_owner: format!("{owner}/{name}"),
            owner,
            name,
            description,
            language,
            stars: None,
            // The REST body lists forks, at most one page of them; GraphQL
            // gives the exact number when there is a token.
            forks: gist["forks"].as_array().map(|forks| forks.len() as u64),
        })
    }

    /// Adds the numbers of the GraphQL answer (`data` of [`GIST_COUNTS_QUERY`]).
    /// An answer of another shape (a gist GraphQL cannot see) changes nothing.
    pub fn with_counts(mut self, data: &Value) -> Self {
        let gist = &data["user"]["gist"];
        if let Some(stars) = gist["stargazerCount"].as_u64() {
            self.stars = Some(stars);
        }
        if let Some(forks) = gist["forks"]["totalCount"].as_u64() {
            self.forks = Some(forks);
        }
        self
    }
}

/// The color of `name`, or the grey of github-readme-stats for a language the
/// list does not know (the pin card draws those `#333`).
fn known_color(name: &str) -> &'static str {
    match language_color(name) {
        "#333" => UNSPECIFIED_COLOR,
        color => color,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn gist() -> Value {
        json!({
            "id": "abc123",
            "public": true,
            "description": "  A few helpers  ",
            "owner": {"login": "octocat"},
            "forks": [{}, {}],
            "files": {
                "a.md": {"filename": "a.md", "language": "Markdown", "size": 10},
                "b.rs": {"filename": "b.rs", "language": "Rust", "size": 300},
                "c.rs": {"filename": "c.rs", "language": "Rust", "size": 50},
                "d.txt": {"filename": "d.txt", "language": null, "size": 9999}
            }
        })
    }

    #[test]
    fn an_id_is_letters_and_digits() {
        assert_eq!(
            parse_gist_id(" bbfce31e0217a3689c8d961a356cb10d "),
            Some("bbfce31e0217a3689c8d961a356cb10d".to_owned())
        );
        assert_eq!(parse_gist_id("12345"), Some("12345".to_owned()));
        for bad in ["", "a/b", "../x", "a b", "id?x=1", &"a".repeat(65)] {
            assert_eq!(parse_gist_id(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_gist_is_read() {
        let data = GistData::from_json(&gist()).unwrap();
        assert_eq!(data.name, "a.md");
        assert_eq!(data.name_with_owner, "octocat/a.md");
        assert_eq!(data.description.as_deref(), Some("A few helpers"));
        // Rust: 350 bytes beat Markdown: 10, and the file without a language is ignored
        assert_eq!(
            data.language,
            GistLanguage {
                name: "Rust".to_owned(),
                color: "#dea584"
            }
        );
        assert_eq!((data.stars, data.forks), (None, Some(2)));
    }

    #[test]
    fn the_first_language_wins_a_tie() {
        let data = GistData::from_json(&json!({
            "public": true,
            "files": {
                "a": {"filename": "a", "language": "Go", "size": 5},
                "b": {"filename": "b", "language": "Rust", "size": 5}
            }
        }))
        .unwrap();
        assert_eq!(data.language.name, "Go");
    }

    #[test]
    fn no_language_is_unspecified() {
        let data = GistData::from_json(&json!({
            "public": true,
            "owner": {"login": "o"},
            "files": {"notes": {"filename": "notes", "language": null, "size": 3}}
        }))
        .unwrap();
        assert_eq!(data.language.name, "Unspecified");
        assert_eq!(data.language.color, "#858585");
        assert_eq!(data.description, None);
        assert_eq!(data.forks, None);
    }

    #[test]
    fn an_unknown_language_is_grey() {
        let data = GistData::from_json(&json!({
            "public": true,
            "files": {"x": {"filename": "x", "language": "No Such Language", "size": 1}}
        }))
        .unwrap();
        assert_eq!(data.language.color, "#858585");
        assert_eq!(data.owner, "anonymous");
    }

    #[test]
    fn counts_are_added() {
        let data = GistData::from_json(&gist()).unwrap().with_counts(
            &json!({"user": {"gist": {"stargazerCount": 7, "forks": {"totalCount": 3}}}}),
        );
        assert_eq!((data.stars, data.forks), (Some(7), Some(3)));
        let data = GistData::from_json(&gist())
            .unwrap()
            .with_counts(&json!({"user": null}));
        assert_eq!((data.stars, data.forks), (None, Some(2)));
    }

    #[test]
    fn a_secret_or_empty_gist_is_refused() {
        let mut secret = gist();
        secret["public"] = json!(false);
        assert_eq!(GistData::from_json(&secret), None);
        assert_eq!(
            GistData::from_json(&json!({"public": true, "files": {}})),
            None
        );
        assert_eq!(GistData::from_json(&json!({})), None);
    }
}
