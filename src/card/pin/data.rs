//! What the pin card knows about a repository, and how it is read from GitHub.
//!
//! [`PinData::from_json`] reads the body of `GET /repos/{owner}/{repo}`, which
//! `Collector::pin` fetches with one request. That needs no token for a public
//! repository. The original card asks GraphQL for the same facts.
//!
//! Language colors are those of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (`languageColors.json`, MIT), kept in `language_colors.json` in this folder.

use std::{collections::HashMap, sync::OnceLock};

use serde_json::Value;

/// The color of a language the list does not know.
const UNKNOWN_COLOR: &str = "#333";

fn colors() -> &'static HashMap<String, String> {
    static COLORS: OnceLock<HashMap<String, String>> = OnceLock::new();
    COLORS.get_or_init(|| {
        serde_json::from_str::<HashMap<String, Option<String>>>(include_str!(
            "language_colors.json"
        ))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(name, color)| Some((name, color?)))
        .collect()
    })
}

/// The color GitHub shows for `name`, as `#rrggbb`. Languages the list does
/// not know get a dark grey, as in github-readme-stats.
pub fn language_color(name: &str) -> &'static str {
    colors().get(name).map_or(UNKNOWN_COLOR, String::as_str)
}

/// The main language of a repository.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PinLanguage {
    pub name: String,
    /// `#rrggbb`.
    pub color: &'static str,
}

/// Everything the pin card shows about a repository.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PinData {
    /// `octocat/hello-world`, as GitHub spells it.
    pub name_with_owner: String,
    /// `hello-world`.
    pub name: String,
    pub description: Option<String>,
    /// `None` when GitHub finds no language.
    pub language: Option<PinLanguage>,
    pub archived: bool,
    pub template: bool,
    pub stars: u64,
    pub forks: u64,
}

impl PinData {
    /// Reads the body of `GET /repos/{owner}/{repo}`. `None` when the shape is
    /// unexpected or the repository is private: like github-readme-stats, a
    /// pin card is only drawn for a public repository, so a card on a public
    /// page cannot give away a private one.
    pub fn from_json(repo: &Value) -> Option<Self> {
        if repo["private"].as_bool().unwrap_or(false) {
            return None;
        }
        let name_with_owner = repo["full_name"].as_str()?.to_owned();
        let name = repo["name"].as_str()?.to_owned();
        let description = repo["description"]
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        let language = repo["language"]
            .as_str()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(|name| PinLanguage {
                name: name.to_owned(),
                color: language_color(name),
            });
        Some(Self {
            name_with_owner,
            name,
            description,
            language,
            archived: repo["archived"].as_bool().unwrap_or(false),
            template: repo["is_template"].as_bool().unwrap_or(false),
            stars: repo["stargazers_count"].as_u64().unwrap_or(0),
            forks: repo["forks_count"].as_u64().unwrap_or(0),
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_list_has_the_colors_of_github() {
        assert!(colors().len() > 600);
        assert_eq!(language_color("Rust"), "#dea584");
        assert_eq!(language_color("C++"), "#f34b7d");
        assert_eq!(language_color("No Such Language"), "#333");
    }

    #[test]
    fn a_repository_is_read() {
        let data = PinData::from_json(&json!({
            "full_name": "octocat/hello-world",
            "name": "hello-world",
            "description": "  My first repository  ",
            "language": "Rust",
            "archived": true,
            "is_template": false,
            "private": false,
            "stargazers_count": 1250,
            "forks_count": 48
        }))
        .unwrap();
        assert_eq!(data.name_with_owner, "octocat/hello-world");
        assert_eq!(data.description.as_deref(), Some("My first repository"));
        assert_eq!(
            data.language,
            Some(PinLanguage {
                name: "Rust".to_owned(),
                color: "#dea584"
            })
        );
        assert!(data.archived && !data.template);
        assert_eq!((data.stars, data.forks), (1250, 48));
    }

    #[test]
    fn missing_facts_are_empty() {
        let data = PinData::from_json(&json!({
            "full_name": "a/b", "name": "b", "description": null, "language": null
        }))
        .unwrap();
        assert_eq!(data.description, None);
        assert_eq!(data.language, None);
        assert_eq!((data.stars, data.forks), (0, 0));
    }

    #[test]
    fn a_private_repository_is_refused() {
        assert_eq!(
            PinData::from_json(&json!({"full_name": "a/b", "name": "b", "private": true})),
            None
        );
        assert_eq!(PinData::from_json(&json!({})), None);
    }
}
