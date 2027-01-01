//! From the commits of a repository to its contributors and their categories.

use serde::Serialize;
use serde_json::Value;

use super::{glob::glob_match, options::MetricsContributorsOptions};
use crate::card::ChatAvatar;

#[derive(Clone, Debug, Serialize)]
pub struct MetricsContributorsData {
    pub repo: String,
    pub base: Option<String>,
    pub head: String,
    /// Commits counted.
    pub commits: u64,
    /// The history is longer than the commits that were read.
    pub truncated: bool,
    /// Contributors found, of which `contributors` holds the first `limit`.
    pub total: usize,
    pub contributors: Vec<MetricsContributor>,
    pub categories: Vec<MetricsCategory>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MetricsContributor {
    pub login: String,
    pub contributions: u64,
    /// Where GitHub keeps the picture.
    #[serde(skip)]
    pub avatar_url: Option<String>,
    /// The picture, to embed in the card.
    #[serde(skip)]
    pub avatar: Option<ChatAvatar>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MetricsCategory {
    pub name: String,
    pub logins: Vec<String>,
}

/// Counts the commits, one page of the commit list after the other.
#[derive(Debug, Default)]
pub struct MetricsContributorsTally {
    contributors: Vec<MetricsContributor>,
    /// `(sha, login)` of the counted commits that are not merges, newest first.
    authored: Vec<(String, String)>,
    commits: u64,
}

impl MetricsContributorsTally {
    /// Adds a page of `GET /repos/{repo}/commits`. `true` when `base` is in it:
    /// that commit and everything older stay out.
    pub fn add(
        &mut self,
        page: &[Value],
        base: Option<&str>,
        options: &MetricsContributorsOptions,
    ) -> bool {
        for commit in page {
            let sha = commit["sha"].as_str().unwrap_or_default();
            if Some(sha) == base {
                return true;
            }
            // a commit whose email belongs to no account names nobody
            let Some(login) = commit["author"]["login"].as_str() else {
                continue;
            };
            let email = commit["commit"]["author"]["email"]
                .as_str()
                .unwrap_or_default();
            let ignored = |text: &str| {
                options
                    .ignored
                    .iter()
                    .any(|entry| entry.eq_ignore_ascii_case(text))
            };
            if ignored(login) || ignored(email) {
                continue;
            }
            self.commits += 1;
            match self.contributors.iter_mut().find(|c| c.login == login) {
                Some(contributor) => contributor.contributions += 1,
                None => self.contributors.push(MetricsContributor {
                    login: login.to_owned(),
                    contributions: 1,
                    avatar_url: commit["author"]["avatar_url"].as_str().map(str::to_owned),
                    avatar: None,
                }),
            }
            if commit["parents"].as_array().is_none_or(|p| p.len() < 2) {
                self.authored.push((sha.to_owned(), login.to_owned()));
            }
        }
        false
    }

    /// The counts, most commits first, cut to `limit`.
    pub fn finish(
        mut self,
        repo: String,
        head: String,
        truncated: bool,
        options: &MetricsContributorsOptions,
    ) -> (MetricsContributorsData, Vec<(String, String)>) {
        self.contributors.sort_by(|a, b| {
            (b.contributions.cmp(&a.contributions)).then_with(|| {
                a.login
                    .to_ascii_lowercase()
                    .cmp(&b.login.to_ascii_lowercase())
            })
        });
        let total = self.contributors.len();
        self.contributors.truncate(options.limit as usize);
        let shown = &self.contributors;
        self.authored
            .retain(|(_, login)| shown.iter().any(|c| &c.login == login));
        let data = MetricsContributorsData {
            repo,
            base: options.base.clone(),
            head,
            commits: self.commits,
            truncated,
            total,
            contributors: self.contributors,
            categories: Vec::new(),
        };
        (data, self.authored)
    }
}

impl MetricsContributorsData {
    /// Puts every contributor in the categories of the files they changed.
    /// `changes` holds the login and the files of commits; each file counts for
    /// the first category that matches it.
    pub fn categorize(
        &mut self,
        changes: &[(String, Vec<String>)],
        options: &MetricsContributorsOptions,
    ) {
        let mut found = vec![Vec::<&str>::new(); options.categories.len()];
        for (login, files) in changes {
            for file in files {
                let category = options
                    .categories
                    .iter()
                    .position(|c| c.globs.iter().any(|glob| glob_match(glob, file)));
                if let Some(index) = category
                    && !found[index].contains(&login.as_str())
                {
                    found[index].push(login);
                }
            }
        }
        self.categories = options
            .categories
            .iter()
            .zip(found)
            .filter(|(_, logins)| !logins.is_empty())
            .map(|(category, logins)| MetricsCategory {
                name: category.name.clone(),
                // the order of the list of contributors
                logins: self
                    .contributors
                    .iter()
                    .filter(|c| logins.contains(&c.login.as_str()))
                    .map(|c| c.login.clone())
                    .collect(),
            })
            .collect();
    }
}
