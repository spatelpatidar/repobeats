//! What the stats card knows about a user, and how it is read from GitHub.
//!
//! [`USER_QUERY`] and [`REPOSITORIES_QUERY`] are the GraphQL requests
//! `Collector::user_stats` sends. [`UserStats`] is what they return, kept whole
//! so the server can cache one fetch and draw every theme, `hide` and
//! `exclude_repo` of a user from it. [`UserStats::summarize`] turns it into the
//! numbers of one card ([`StatsData`]), with the rank.
//!
//! The numbers are the ones of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (MIT): stars of the repositories the user owns, commits of the last year (or
//! of `commits_year`, or all of them), pull requests, reviews, issues, and the
//! repositories the user contributed to.

use serde_json::Value;

use super::rank::{Rank, RankInput, calculate_rank};

/// The first GraphQL request: the numbers of the user and the first 100
/// repositories, most starred first. `$from` starts the count of commits
/// (`null` counts the last year).
pub const USER_QUERY: &str = "query($login:String!,$after:String,$from:DateTime){user(login:$login){name login commits:contributionsCollection(from:$from){totalCommitContributions} reviews:contributionsCollection{totalPullRequestReviewContributions} repositoriesContributedTo(first:1,contributionTypes:[COMMIT,ISSUE,PULL_REQUEST,REPOSITORY]){totalCount} pullRequests(first:1){totalCount} mergedPullRequests:pullRequests(states:MERGED){totalCount} openIssues:issues(states:OPEN){totalCount} closedIssues:issues(states:CLOSED){totalCount} followers{totalCount} repositoryDiscussions{totalCount} repositoryDiscussionComments(onlyAnswers:true){totalCount} repositories(first:100,ownerAffiliations:OWNER,orderBy:{direction:DESC,field:STARGAZERS},after:$after){totalCount nodes{name stargazers{totalCount}} pageInfo{hasNextPage endCursor}}}}";

/// The next pages of repositories, only the repositories.
pub const REPOSITORIES_QUERY: &str = "query($login:String!,$after:String){user(login:$login){repositories(first:100,ownerAffiliations:OWNER,orderBy:{direction:DESC,field:STARGAZERS},after:$after){totalCount nodes{name stargazers{totalCount}} pageInfo{hasNextPage endCursor}}}}";

/// The most pages of 100 repositories read for the stars: 1,000 repositories.
pub const MAX_REPOSITORY_PAGES: usize = 10;

/// One repository and its stars.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoStars {
    pub name: String,
    pub stars: u64,
}

/// One page of `user.repositories`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoriesPage {
    pub repositories: Vec<RepoStars>,
    /// The cursor of the next page, when there is one.
    pub next: Option<String>,
}

impl RepositoriesPage {
    /// Whether the next page can still add stars: repositories come most
    /// starred first, so a page with an unstarred repository is the last that
    /// matters.
    pub fn wants_more(&self) -> bool {
        self.next.is_some() && self.repositories.iter().all(|repo| repo.stars > 0)
    }
}

/// Reads the `data` of a `user.repositories` GraphQL query. `None` when the
/// user is missing or the shape is not the expected one.
pub fn parse_repositories_page(data: &Value) -> Option<RepositoriesPage> {
    let repositories = &data["user"]["repositories"];
    let repositories_list = repositories["nodes"]
        .as_array()?
        .iter()
        .filter_map(|node| {
            Some(RepoStars {
                name: node["name"].as_str()?.to_owned(),
                stars: node["stargazers"]["totalCount"].as_u64().unwrap_or(0),
            })
        })
        .collect();
    let info = &repositories["pageInfo"];
    let next = info["hasNextPage"]
        .as_bool()
        .unwrap_or(false)
        .then(|| info["endCursor"].as_str().map(str::to_owned))
        .flatten();
    Some(RepositoriesPage {
        repositories: repositories_list,
        next,
    })
}

/// Everything GitHub says about a user that the stats card can show.
#[derive(Clone, Debug, PartialEq)]
pub struct UserStats {
    pub login: String,
    /// The display name, or the login when the user has none.
    pub name: String,
    /// Commits of the last year, or of the year the request asked for.
    pub commits: u64,
    /// Every commit the user ever made, when it was asked for (`None` if not).
    pub all_commits: Option<u64>,
    pub reviews: u64,
    pub pull_requests: u64,
    pub merged_pull_requests: u64,
    /// Open and closed issues.
    pub issues: u64,
    pub discussions_started: u64,
    pub discussions_answered: u64,
    pub contributed_to: u64,
    pub followers: u64,
    /// The repositories the user owns, most starred first (the first
    /// [`MAX_REPOSITORY_PAGES`] pages at most).
    pub repositories: Vec<RepoStars>,
    /// How many repositories the user owns, in all.
    pub repository_count: u64,
}

impl UserStats {
    /// Reads the `data` of [`USER_QUERY`]. `None` when the user does not
    /// exist or the shape is unexpected.
    pub fn from_graphql(data: &Value) -> Option<Self> {
        let user = &data["user"];
        if user.is_null() {
            return None;
        }
        let login = user["login"].as_str()?.to_owned();
        let name = user["name"]
            .as_str()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map_or_else(|| login.clone(), str::to_owned);
        let count = |value: &Value| value["totalCount"].as_u64().unwrap_or(0);
        let page = parse_repositories_page(data)?;
        Some(Self {
            login,
            name,
            commits: user["commits"]["totalCommitContributions"]
                .as_u64()
                .unwrap_or(0),
            all_commits: None,
            reviews: user["reviews"]["totalPullRequestReviewContributions"]
                .as_u64()
                .unwrap_or(0),
            pull_requests: count(&user["pullRequests"]),
            merged_pull_requests: count(&user["mergedPullRequests"]),
            issues: count(&user["openIssues"]) + count(&user["closedIssues"]),
            discussions_started: count(&user["repositoryDiscussions"]),
            discussions_answered: count(&user["repositoryDiscussionComments"]),
            contributed_to: count(&user["repositoriesContributedTo"]),
            followers: count(&user["followers"]),
            repositories: page.repositories,
            repository_count: count(&user["repositories"]),
        })
    }

    /// The numbers of one card. `exclude_repo` names repositories whose stars
    /// are left out. `include_all_commits` shows every commit ever, when
    /// [`Self::all_commits`] has them.
    pub fn summarize(&self, exclude_repo: &[String], include_all_commits: bool) -> StatsData {
        let total_commits = match self.all_commits {
            Some(all) if include_all_commits => all,
            _ => self.commits,
        };
        let total_stars = self
            .repositories
            .iter()
            .filter(|repo| !exclude_repo.contains(&repo.name))
            .map(|repo| repo.stars)
            .sum();
        let merged_prs_percentage = if self.pull_requests == 0 {
            0.0
        } else {
            self.merged_pull_requests as f64 / self.pull_requests as f64 * 100.0
        };
        let rank = calculate_rank(RankInput {
            all_commits: include_all_commits && self.all_commits.is_some(),
            commits: total_commits,
            prs: self.pull_requests,
            issues: self.issues,
            reviews: self.reviews,
            stars: total_stars,
            followers: self.followers,
        });
        StatsData {
            login: self.login.clone(),
            name: self.name.clone(),
            total_stars,
            total_commits,
            total_prs: self.pull_requests,
            total_prs_merged: self.merged_pull_requests,
            merged_prs_percentage,
            total_reviews: self.reviews,
            total_issues: self.issues,
            total_discussions_started: self.discussions_started,
            total_discussions_answered: self.discussions_answered,
            contributed_to: self.contributed_to,
            rank,
        }
    }
}

/// The numbers of one stats card, with the rank.
#[derive(Clone, Debug, PartialEq)]
pub struct StatsData {
    pub login: String,
    pub name: String,
    pub total_stars: u64,
    pub total_commits: u64,
    pub total_prs: u64,
    pub total_prs_merged: u64,
    /// 0 to 100.
    pub merged_prs_percentage: f64,
    pub total_reviews: u64,
    pub total_issues: u64,
    pub total_discussions_started: u64,
    pub total_discussions_answered: u64,
    pub contributed_to: u64,
    pub rank: Rank,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Value {
        json!({ "user": {
            "name": "The Octocat",
            "login": "octocat",
            "commits": { "totalCommitContributions": 120 },
            "reviews": { "totalPullRequestReviewContributions": 7 },
            "repositoriesContributedTo": { "totalCount": 9 },
            "pullRequests": { "totalCount": 40 },
            "mergedPullRequests": { "totalCount": 30 },
            "openIssues": { "totalCount": 3 },
            "closedIssues": { "totalCount": 12 },
            "followers": { "totalCount": 55 },
            "repositoryDiscussions": { "totalCount": 2 },
            "repositoryDiscussionComments": { "totalCount": 4 },
            "repositories": {
                "totalCount": 3,
                "nodes": [
                    { "name": "hello", "stargazers": { "totalCount": 100 } },
                    { "name": "world", "stargazers": { "totalCount": 20 } },
                    { "name": "empty", "stargazers": { "totalCount": 0 } }
                ],
                "pageInfo": { "hasNextPage": false, "endCursor": null }
            }
        }})
    }

    #[test]
    fn reads_the_user() {
        let stats = UserStats::from_graphql(&sample()).unwrap();
        assert_eq!(stats.name, "The Octocat");
        assert_eq!(stats.commits, 120);
        assert_eq!(stats.issues, 15);
        assert_eq!(stats.pull_requests, 40);
        assert_eq!(stats.repositories.len(), 3);
        assert_eq!(stats.repository_count, 3);
        assert_eq!(stats.all_commits, None);
    }

    #[test]
    fn the_login_is_the_name_when_there_is_none() {
        let mut data = sample();
        data["user"]["name"] = Value::Null;
        assert_eq!(UserStats::from_graphql(&data).unwrap().name, "octocat");
    }

    #[test]
    fn a_missing_user_is_none() {
        assert!(UserStats::from_graphql(&json!({ "user": null })).is_none());
        assert!(UserStats::from_graphql(&json!({})).is_none());
    }

    #[test]
    fn summarizes_with_excluded_repositories() {
        let stats = UserStats::from_graphql(&sample()).unwrap();
        let all = stats.summarize(&[], false);
        assert_eq!(all.total_stars, 120);
        assert_eq!(all.total_commits, 120);
        assert!((all.merged_prs_percentage - 75.0).abs() < 1e-9);
        let without = stats.summarize(&["hello".to_owned()], false);
        assert_eq!(without.total_stars, 20);
    }

    #[test]
    fn all_commits_replace_the_yearly_count_only_when_asked() {
        let mut stats = UserStats::from_graphql(&sample()).unwrap();
        stats.all_commits = Some(4_000);
        assert_eq!(stats.summarize(&[], false).total_commits, 120);
        assert_eq!(stats.summarize(&[], true).total_commits, 4_000);
        stats.all_commits = None;
        assert_eq!(stats.summarize(&[], true).total_commits, 120);
    }

    #[test]
    fn no_pull_requests_is_zero_percent() {
        let mut data = sample();
        data["user"]["pullRequests"]["totalCount"] = json!(0);
        data["user"]["mergedPullRequests"]["totalCount"] = json!(0);
        let stats = UserStats::from_graphql(&data).unwrap();
        assert_eq!(stats.summarize(&[], false).merged_prs_percentage, 0.0);
    }

    #[test]
    fn paging_stops_at_the_first_unstarred_page() {
        let more = json!({ "user": { "repositories": {
            "nodes": [{ "name": "a", "stargazers": { "totalCount": 5 } }],
            "pageInfo": { "hasNextPage": true, "endCursor": "abc" }
        }}});
        let page = parse_repositories_page(&more).unwrap();
        assert_eq!(page.next.as_deref(), Some("abc"));
        assert!(page.wants_more());
        let last = json!({ "user": { "repositories": {
            "nodes": [
                { "name": "a", "stargazers": { "totalCount": 5 } },
                { "name": "b", "stargazers": { "totalCount": 0 } }
            ],
            "pageInfo": { "hasNextPage": true, "endCursor": "abc" }
        }}});
        assert!(!parse_repositories_page(&last).unwrap().wants_more());
    }
}
