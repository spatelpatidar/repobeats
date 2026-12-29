//! What the card knows about a user, and how it is read from GitHub's answers.
//! The requests are in `queries/`, sent by `Collector::metrics_achievements`.

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::{Value, json};

pub const PROFILE_QUERY: &str = include_str!("queries/profile.graphql");
pub const ORGANIZATIONS_QUERY: &str = include_str!("queries/organizations.graphql");
pub const PROJECTS_QUERY: &str = include_str!("queries/projects.graphql");
pub const PACKAGES_QUERY: &str = include_str!("queries/packages.graphql");
pub const SPONSORS_QUERY: &str = include_str!("queries/sponsors.graphql");
pub const OCTOCAT_QUERY: &str = include_str!("queries/octocat.graphql");
pub const RANKING_QUERY: &str = include_str!("queries/ranking.graphql");

/// Where a user stands among all of GitHub.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Ranking {
    /// Repositories with more stars than the user's most starred one.
    pub more_stars: u64,
    /// Users with more followers.
    pub more_followers: u64,
    /// Repositories with more forks than the user's most forked one.
    pub more_forks: u64,
    /// Users with more repositories.
    pub more_repositories: u64,
    pub all_repositories: u64,
    pub all_users: u64,
}

impl Ranking {
    pub fn from_graphql(data: &Value) -> Option<Self> {
        Some(Self {
            more_stars: data["repo_rank"]["repositoryCount"].as_u64()?,
            more_followers: data["user_rank"]["userCount"].as_u64()?,
            more_forks: data["forks_rank"]["repositoryCount"].as_u64()?,
            more_repositories: data["created_rank"]["userCount"].as_u64()?,
            all_repositories: data["all_repositories"]["repositoryCount"].as_u64()?,
            all_users: data["all_users"]["userCount"].as_u64()?,
        })
    }
}

/// The numbers of one user. An `Option` that is `None` could not be read with
/// the token in use, and its achievement is left out.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AchievementsData {
    pub login: String,
    pub created_at: DateTime<Utc>,
    pub repositories: u64,
    pub forks: u64,
    pub pull_requests: u64,
    pub reviews: u64,
    pub gists: u64,
    pub starred: u64,
    pub following: u64,
    pub followers: u64,
    /// Stars of the most starred repository.
    pub top_stars: u64,
    /// Forks of the most forked repository.
    pub top_forks: u64,
    pub languages: u64,
    pub deployments: u64,
    pub discussions: u64,
    pub answers: u64,
    pub organizations: Option<u64>,
    pub projects: Option<u64>,
    pub packages: Option<u64>,
    pub sponsoring: Option<u64>,
    pub gpg_key: Option<bool>,
    pub follows_octocat: Option<bool>,
    /// The card was drawn by a GitHub Actions run.
    pub in_actions: bool,
    pub ranking: Option<Ranking>,
}

impl AchievementsData {
    /// Reads the `data` of [`PROFILE_QUERY`]. `None` when the user does not
    /// exist or the shape is unexpected. The optional fields start empty.
    pub fn from_graphql(login: &str, data: &Value) -> Option<Self> {
        let user = &data["user"];
        let count = |name: &str| user[name]["totalCount"].as_u64().unwrap_or(0);
        let created_at = user["createdAt"].as_str()?.parse().ok()?;
        let sources = user["sources"]["nodes"].as_array()?;
        let mut languages: Vec<&str> = sources
            .iter()
            .flat_map(|node| node["languages"]["nodes"].as_array().into_iter().flatten())
            .filter_map(|language| language["name"].as_str())
            .collect();
        languages.sort_unstable();
        languages.dedup();
        Some(Self {
            login: login.to_owned(),
            created_at,
            repositories: count("developer"),
            forks: count("forker"),
            pull_requests: count("pullRequests"),
            reviews:
                user["contributionsCollection"]["pullRequestReviewContributions"]["totalCount"]
                    .as_u64()
                    .unwrap_or(0),
            gists: count("gists"),
            starred: count("starredRepositories"),
            following: count("following"),
            followers: count("followers"),
            top_stars: user["popular"]["nodes"][0]["stargazerCount"]
                .as_u64()
                .unwrap_or(0),
            top_forks: sources
                .iter()
                .filter_map(|node| node["forkCount"].as_u64())
                .max()
                .unwrap_or(0),
            languages: languages.len() as u64,
            deployments: sources
                .iter()
                .filter_map(|node| node["deployments"]["totalCount"].as_u64())
                .sum(),
            discussions: count("discussionsStarted") + count("discussionsComments"),
            answers: count("discussionAnswers"),
            organizations: None,
            projects: None,
            packages: None,
            sponsoring: None,
            gpg_key: None,
            follows_octocat: None,
            in_actions: false,
            ranking: None,
        })
    }

    /// The variables of [`RANKING_QUERY`].
    pub fn ranking_variables(&self) -> Value {
        json!({
            "stars": format!("stars:>{}", self.top_stars),
            "followers": format!("followers:>{}", self.followers),
            "forks": format!("forks:>{}", self.top_forks),
            "created": format!("repos:>{}", self.repositories),
        })
    }
}
