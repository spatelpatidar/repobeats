//! What the trophy card knows about a user, and how it is read from GitHub.
//!
//! [`TrophyData`] is the answer to [`TROPHY_QUERY`], kept whole so the server
//! can cache one fetch and draw every theme and filter of a user from it.
//! [`TrophyData::stats`] turns it into the numbers the trophies are awarded for.

use chrono::{DateTime, Datelike, Utc};
use serde_json::Value;

/// The GraphQL request. Stars, languages and the oldest repository come from
/// the 50 most starred repositories the user owns.
pub const TROPHY_QUERY: &str = "query($login:String!){user(login:$login){createdAt contributionsCollection{totalCommitContributions restrictedContributionsCount totalPullRequestReviewContributions} organizations(first:1){totalCount} followers(first:1){totalCount} openIssues:issues(states:OPEN){totalCount} closedIssues:issues(states:CLOSED){totalCount} pullRequests(first:1){totalCount} repositories(first:50,ownerAffiliations:OWNER,orderBy:{direction:DESC,field:STARGAZERS}){totalCount nodes{languages(first:2,orderBy:{direction:DESC,field:SIZE}){nodes{name}} stargazerCount createdAt}}}}";

/// One of the repositories in the answer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrophyRepository {
    pub stars: u64,
    pub created_at: DateTime<Utc>,
    /// The two largest languages.
    pub languages: Vec<String>,
}

/// Everything GitHub says about a user that a trophy depends on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrophyData {
    pub created_at: DateTime<Utc>,
    /// Public commits of the last year.
    pub commits: u64,
    /// Contributions of the last year in repositories the token cannot show.
    pub restricted_contributions: u64,
    pub reviews: u64,
    pub organizations: u64,
    pub followers: u64,
    /// Open and closed issues.
    pub issues: u64,
    pub pull_requests: u64,
    /// How many repositories the user owns, in all.
    pub repository_count: u64,
    pub repositories: Vec<TrophyRepository>,
}

impl TrophyData {
    /// Reads the `data` of [`TROPHY_QUERY`]. `None` when the user does not
    /// exist or the shape is unexpected.
    pub fn from_graphql(data: &Value) -> Option<Self> {
        let user = &data["user"];
        let date = |value: &Value| value.as_str()?.parse::<DateTime<Utc>>().ok();
        let count = |value: &Value| value["totalCount"].as_u64().unwrap_or(0);
        let contributions = &user["contributionsCollection"];
        let number = |name: &str| contributions[name].as_u64().unwrap_or(0);
        let created_at = date(&user["createdAt"])?;
        let repositories = user["repositories"]["nodes"]
            .as_array()?
            .iter()
            .filter_map(|node| {
                Some(TrophyRepository {
                    stars: node["stargazerCount"].as_u64().unwrap_or(0),
                    created_at: date(&node["createdAt"])?,
                    languages: node["languages"]["nodes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|language| language["name"].as_str().map(str::to_owned))
                        .collect(),
                })
            })
            .collect();
        Some(Self {
            created_at,
            commits: number("totalCommitContributions"),
            restricted_contributions: number("restrictedContributionsCount"),
            reviews: number("totalPullRequestReviewContributions"),
            organizations: count(&user["organizations"]),
            followers: count(&user["followers"]),
            issues: count(&user["openIssues"]) + count(&user["closedIssues"]),
            pull_requests: count(&user["pullRequests"]),
            repository_count: count(&user["repositories"]),
            repositories,
        })
    }

    /// The numbers the trophies are awarded for, as of `now`. The age of the
    /// account counts from its creation, or from the oldest repository when
    /// that is older (an imported history).
    pub fn stats(&self, now: DateTime<Utc>) -> TrophyStats {
        let earliest = self
            .repositories
            .iter()
            .map(|repository| repository.created_at)
            .fold(self.created_at, DateTime::min);
        let age = (now - earliest).num_milliseconds().max(0);
        // Whole calendar years of the age, counted from 1970.
        let years = DateTime::from_timestamp_millis(age).map_or(0, |at| at.year() - 1970);
        let mut languages: Vec<&str> = self
            .repositories
            .iter()
            .flat_map(|repository| repository.languages.iter().map(String::as_str))
            .collect();
        languages.sort_unstable();
        languages.dedup();
        TrophyStats {
            stars: self.repositories.iter().map(|repo| repo.stars).sum(),
            commits: self.commits + self.restricted_contributions,
            followers: self.followers,
            issues: self.issues,
            pull_requests: self.pull_requests,
            repositories: self.repository_count,
            reviews: self.reviews,
            organizations: self.organizations,
            languages: languages.len() as u64,
            account_years: u64::try_from(years).unwrap_or(0),
            // In steps of 100 days.
            account_hundred_days: (age / (100 * 24 * 60 * 60 * 1_000)) as u64,
            created_year: earliest.year(),
        }
    }
}

/// The numbers the trophies are awarded for.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TrophyStats {
    pub stars: u64,
    pub commits: u64,
    pub followers: u64,
    pub issues: u64,
    pub pull_requests: u64,
    pub repositories: u64,
    pub reviews: u64,
    pub organizations: u64,
    pub languages: u64,
    /// Full years since the account (or its oldest repository) began.
    pub account_years: u64,
    /// The same age in steps of 100 days.
    pub account_hundred_days: u64,
    /// The year it began.
    pub created_year: i32,
}
