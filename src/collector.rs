//! Collects repository activity with a plain access token.
//!
//! The token is whatever the caller supplies: the workflow's built-in
//! `GITHUB_TOKEN`, a personal access token, or nothing at all for public
//! repositories (anonymous requests, lower rate limit). No OAuth flow, GitHub
//! App or server is involved, and nothing is sent anywhere except api.github.com.

use std::collections::HashMap;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use http_body_util::BodyExt;
use octocrab::{
    Octocrab, Page,
    models::{issues::Issue, repos::RepoCommit},
    params::{Direction, State, issues::Sort},
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::task::JoinSet;

use crate::{
    card::{
        AchievementsData, AchievementsRanking, AvatarSource, ChatAvatar, ChatData,
        GIST_COUNTS_QUERY, GistData, HeroData, MAX_REPOSITORY_PAGES, MetricsActivityCandidate,
        MetricsActivityData, MetricsActivityOptions, MetricsCalendarData, MetricsCodeData,
        MetricsCodeOptions, MetricsCodePush, MetricsCodeSnippet, MetricsCodeVisibility,
        MetricsContributorsData, MetricsContributorsOptions, MetricsContributorsSection,
        MetricsContributorsTally, MetricsDiscussionsData, MetricsDiscussionsTally,
        MetricsFollowupData, MetricsFollowupOptions, MetricsFollowupSection, MetricsFollowupStatus,
        MetricsGistsData, MetricsHabitsData, MetricsHabitsOptions, MetricsHabitsPush,
        MetricsHabitsTally, MetricsHabitsVisibility, MetricsIssueCounts, MetricsPullCounts,
        OCTOCAT_QUERY, ORGANIZATIONS_QUERY, PACKAGES_QUERY, PROFILE_QUERY, PROJECTS_QUERY, PinData,
        RANKING_QUERY, REPOSITORIES_QUERY, SPONSORS_QUERY, TROPHY_QUERY, TrophyData, USER_QUERY,
        UserStats, daily_seed, parse_repositories_page,
    },
    domain::RepositoryName,
    model::{
        ActivitySnapshot, COLLECTION_DAYS, ContributionCalendar, EventKind, LanguageBreakdown,
        RepoOverview, RepositoryEvent, UserLanguages, parse_languages, parse_languages_page,
    },
};

#[derive(Clone)]
pub struct Collector {
    client: Octocrab,
    max_pages: u32,
    authenticated: bool,
}

/// `name` of a GraphQL answer, with or without its `data` around it.
fn answer<'a>(data: &'a Value, name: &str) -> &'a Value {
    let found = &data["data"][name];
    if found.is_null() { &data[name] } else { found }
}

impl Collector {
    /// `token` may be `None` or empty for public repositories.
    ///
    /// `api_url` overrides https://api.github.com (GitHub Enterprise Server).
    pub fn new(token: Option<&str>, api_url: Option<&str>, max_pages: u32) -> Result<Self> {
        let mut builder = Octocrab::builder();
        let authenticated = token.is_some_and(|token| !token.trim().is_empty());
        if let Some(url) = api_url.map(str::trim).filter(|url| !url.is_empty()) {
            builder = builder.base_uri(url).context("invalid GITHUB_API_URL")?;
        }
        if let Some(token) = token.map(str::trim).filter(|token| !token.is_empty()) {
            builder = builder.personal_token(token.to_owned());
        }
        Ok(Self {
            client: builder.build().context("failed to build GitHub client")?,
            max_pages,
            authenticated,
        })
    }

    pub async fn collect(&self, repository: &RepositoryName) -> Result<ActivitySnapshot> {
        let now = Utc::now();
        let since = now - Duration::days(COLLECTION_DAYS);
        let (commits, issues) = tokio::try_join!(
            self.commits(repository, since, now),
            self.issues(repository, since),
        )?;
        let mut events = Vec::with_capacity(commits.len() + issues.len());

        for commit in commits {
            let created_at = commit
                .commit
                .author
                .as_ref()
                .and_then(|author| author.date)
                .or_else(|| {
                    commit
                        .commit
                        .committer
                        .as_ref()
                        .and_then(|committer| committer.date)
                });
            let Some(created_at) = created_at else {
                continue;
            };
            let contributor = commit
                .author
                .as_ref()
                .map(|author| author.login.clone())
                .or_else(|| {
                    commit
                        .commit
                        .author
                        .as_ref()
                        .map(|author| author.name.clone())
                })
                .unwrap_or_else(|| "unknown".to_owned());
            events.push(RepositoryEvent {
                kind: EventKind::Commit,
                created_at,
                closed_at: None,
                contributor,
            });
        }

        for issue in issues {
            events.push(RepositoryEvent {
                kind: if issue.pull_request.is_some() {
                    EventKind::PullRequest
                } else {
                    EventKind::Issue
                },
                created_at: issue.created_at,
                closed_at: issue.closed_at,
                contributor: issue.user.login,
            });
        }

        Ok(ActivitySnapshot::from_events(
            repository.clone(),
            now,
            &events,
        ))
    }

    /// One GraphQL request: the contribution calendar of `username` from
    /// `from` to `to` (UTC, inclusive, at most a year apart). This is the
    /// calendar on the user's profile, public contributions only unless the
    /// token belongs to that user. GraphQL refuses anonymous requests.
    pub async fn contributions(
        &self,
        username: &str,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<ContributionCalendar> {
        if !self.authenticated {
            bail!(
                "the profile graph needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        const QUERY: &str = "query($login:String!,$from:DateTime!,$to:DateTime!){user(login:$login){login name contributionsCollection(from:$from,to:$to){contributionCalendar{weeks{contributionDays{date contributionCount}}}}}}";
        let payload = serde_json::json!({
            "query": QUERY,
            "variables": {
                "login": username,
                "from": format!("{from}T00:00:00Z"),
                "to": format!("{to}T23:59:59Z"),
            },
        });
        // octocrab returns the `data` part, and turns GraphQL errors into `Err`.
        let data: Value = match self.client.graphql(&payload).await {
            Ok(data) => data,
            Err(octocrab::Error::Graphql { source, .. }) => {
                let message = source
                    .0
                    .first()
                    .map_or_else(String::new, |error| error.message.clone());
                if message.contains("Could not resolve to a User") {
                    bail!(
                        "GitHub returned 404 for contributions: user `{username}` does not exist"
                    );
                }
                if message.to_ascii_lowercase().contains("rate limit") {
                    bail!("GitHub refused the contributions request (403): rate limit hit");
                }
                bail!("GitHub GraphQL error: {message}");
            }
            Err(error) => {
                let hint = request_hint("contributions", &error);
                return Err(anyhow::Error::new(error).context(hint));
            }
        };
        ContributionCalendar::from_graphql(&data)
            .context("GitHub sent a contribution calendar in an unexpected shape")
    }

    /// Every day with its contribution count since the account was made, for
    /// the streak card: one GraphQL request for the years the user has
    /// contributions in, then one per year (8 at a time). Needs a token.
    pub async fn streak_contributions(
        &self,
        username: &str,
        today: NaiveDate,
    ) -> Result<Vec<(NaiveDate, u32)>> {
        if !self.authenticated {
            bail!(
                "the streak card needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let years = self.contribution_years(username, today).await?;
        self.days_of_years(username, &years, today).await
    }

    /// The years `username` has contributions in, oldest first.
    async fn contribution_years(&self, username: &str, today: NaiveDate) -> Result<Vec<i32>> {
        const QUERY: &str =
            "query($login:String!){user(login:$login){contributionsCollection{contributionYears}}}";
        let payload = serde_json::json!({ "query": QUERY, "variables": { "login": username } });
        let data: Value = match self.client.graphql(&payload).await {
            Ok(data) => data,
            Err(octocrab::Error::Graphql { source, .. }) => {
                let message = source
                    .0
                    .first()
                    .map_or_else(String::new, |error| error.message.clone());
                if message.contains("Could not resolve to a User") {
                    bail!(
                        "GitHub returned 404 for contributions: user `{username}` does not exist"
                    );
                }
                if message.to_ascii_lowercase().contains("rate limit") {
                    bail!("GitHub refused the contributions request (403): rate limit hit");
                }
                bail!("GitHub GraphQL error: {message}");
            }
            Err(error) => {
                let hint = request_hint("contributions", &error);
                return Err(anyhow::Error::new(error).context(hint));
            }
        };
        let mut years: Vec<i32> = data["user"]["contributionsCollection"]["contributionYears"]
            .as_array()
            .context("GitHub sent the contribution years in an unexpected shape")?
            .iter()
            .filter_map(|year| year.as_i64().and_then(|year| i32::try_from(year).ok()))
            .filter(|year| (2005..=today.year()).contains(year))
            .collect();
        years.sort_unstable();
        years.dedup();

        Ok(years)
    }

    /// Every day of `years` up to `today`, oldest first.
    async fn days_of_years(
        &self,
        username: &str,
        years: &[i32],
        today: NaiveDate,
    ) -> Result<Vec<(NaiveDate, u32)>> {
        let mut days: Vec<(NaiveDate, u32)> = Vec::new();
        for batch in years.chunks(8) {
            let mut set = JoinSet::new();
            for &year in batch {
                let collector = self.clone();
                let username = username.to_owned();
                set.spawn(async move {
                    let from = NaiveDate::from_ymd_opt(year, 1, 1).context("invalid year")?;
                    let to = NaiveDate::from_ymd_opt(year, 12, 31)
                        .context("invalid year")?
                        .min(today);
                    collector.contributions(&username, from, to).await
                });
            }
            while let Some(done) = set.join_next().await {
                let calendar = done.context("a contribution request stopped unexpectedly")??;
                days.extend(calendar.days);
            }
        }
        days.sort_by_key(|(date, _)| *date);
        days.dedup_by_key(|(date, _)| *date);
        Ok(days)
    }

    /// The calendar of the last `limit` years of `login`, or of every year when
    /// `limit` is zero. Years before the first contribution are left out.
    pub async fn metrics_calendar(
        &self,
        login: &str,
        limit: u32,
        today: NaiveDate,
    ) -> Result<MetricsCalendarData> {
        if !self.authenticated {
            bail!(
                "the metrics_calendar card needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let last = today.year();
        let oldest = self
            .contribution_years(login, today)
            .await?
            .first()
            .copied()
            .unwrap_or(last);
        let first = match i32::try_from(limit) {
            Ok(limit) if limit > 0 => (last - limit + 1).max(oldest),
            _ => oldest,
        };
        let years: Vec<i32> = (first..=last).collect();
        let days = self.days_of_years(login, &years, today).await?;
        Ok(MetricsCalendarData::new(login, &days, first, last))
    }

    /// The numbers of the stats card for `login`: one GraphQL request for the
    /// counts and the first 100 repositories (most starred first), then one
    /// request per further page while the repositories still have stars, at
    /// most [`MAX_REPOSITORY_PAGES`]. `commits_year` counts the commits of that
    /// year instead of the last year, and `include_all_commits` adds the number
    /// of every commit ever (a search request). GraphQL refuses anonymous
    /// requests, so this needs a token.
    pub async fn user_stats(
        &self,
        login: &str,
        commits_year: Option<i32>,
        include_all_commits: bool,
    ) -> Result<UserStats> {
        if !self.authenticated {
            bail!(
                "the stats card needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let from = commits_year.map(|year| format!("{year}-01-01T00:00:00Z"));
        let payload = serde_json::json!({
            "query": USER_QUERY,
            "variables": { "login": login, "after": null, "from": from },
        });
        let data = self.graphql_data(&payload, "stats", login).await?;
        let mut stats = UserStats::from_graphql(&data).with_context(|| {
            format!("GitHub returned 404 for stats: user `{login}` does not exist")
        })?;
        let mut next = parse_repositories_page(&data)
            .filter(|page| page.wants_more())
            .and_then(|page| page.next);
        for _ in 1..MAX_REPOSITORY_PAGES {
            let Some(cursor) = next.take() else {
                break;
            };
            let payload = serde_json::json!({
                "query": REPOSITORIES_QUERY,
                "variables": { "login": login, "after": cursor },
            });
            let data = self.graphql_data(&payload, "stats", login).await?;
            let Some(page) = parse_repositories_page(&data) else {
                break;
            };
            if page.wants_more() {
                next = page.next;
            }
            stats.repositories.extend(page.repositories);
        }
        if include_all_commits {
            stats.all_commits = Some(self.total_commits(login).await?);
        }
        Ok(stats)
    }

    /// What the trophy card needs about `login`, in one GraphQL request, which
    /// GitHub refuses without a token.
    pub async fn trophy(&self, login: &str) -> Result<TrophyData> {
        if !self.authenticated {
            bail!(
                "the trophy card needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let payload = serde_json::json!({
            "query": TROPHY_QUERY,
            "variables": { "login": login },
        });
        let data = self.graphql_data(&payload, "trophy", login).await?;
        TrophyData::from_graphql(&data).with_context(|| {
            format!("GitHub returned 404 for trophy: user `{login}` does not exist")
        })
    }

    /// What the `metrics_achievements` card needs about `login`. The profile is
    /// required; what needs an extra token scope is left out when refused.
    pub async fn metrics_achievements(&self, login: &str) -> Result<AchievementsData> {
        if !self.authenticated {
            bail!(
                "the metrics_achievements card needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let variables = serde_json::json!({ "login": login });
        let payload = serde_json::json!({ "query": PROFILE_QUERY, "variables": variables });
        let data = self.graphql_data(&payload, "achievements", login).await?;
        let mut data = AchievementsData::from_graphql(login, &data).with_context(|| {
            format!("GitHub returned 404 for achievements: user `{login}` does not exist")
        })?;

        let count = async |query: &str, field: &str| {
            let answer = self.optional_graphql(query, &variables, field).await?;
            answer["user"][field]["totalCount"].as_u64()
        };
        data.organizations = count(ORGANIZATIONS_QUERY, "organizations").await;
        data.projects = count(PROJECTS_QUERY, "projectsV2").await;
        data.packages = count(PACKAGES_QUERY, "packages").await;
        data.sponsoring = count(SPONSORS_QUERY, "sponsorshipsAsSponsor").await;

        data.follows_octocat = self
            .optional_graphql(OCTOCAT_QUERY, &serde_json::json!({}), "octocat")
            .await
            .and_then(|answer| {
                let own = answer["viewer"]["login"]
                    .as_str()?
                    .eq_ignore_ascii_case(login);
                Some(own && answer["user"]["viewerIsFollowing"].as_bool()?)
            });
        let keys: std::result::Result<Value, _> = self
            .client
            .get(format!("/users/{login}/gpg_keys"), None::<&()>)
            .await;
        data.gpg_key = keys
            .ok()
            .and_then(|keys| Some(!keys.as_array()?.is_empty()));
        data.in_actions = std::env::var("GITHUB_ACTIONS").is_ok_and(|value| value == "true");
        data.ranking = self
            .optional_graphql(RANKING_QUERY, &data.ranking_variables(), "ranking")
            .await
            .and_then(|answer| AchievementsRanking::from_graphql(&answer));
        Ok(data)
    }

    /// A GraphQL request a card can do without.
    /// The recent events of `login` for the `metrics_activity` card. Pages are
    /// read until the card is full; GitHub keeps 300 events at most. A push or
    /// pull request is asked for once more, since its event no longer says what
    /// it holds.
    pub async fn metrics_activity(
        &self,
        login: &str,
        options: &MetricsActivityOptions,
    ) -> Result<MetricsActivityData> {
        let now = Utc::now();
        let limit = options.limit as usize;
        let mut events = Vec::new();
        for page in 1..=3 {
            let route = format!("/users/{login}/events?per_page=100&page={page}");
            let answer = match self.get_json(&route, "events").await {
                Ok(answer) => answer,
                Err(error) if page == 1 => return Err(error),
                Err(error) => {
                    eprintln!("repobeats: older events left out: {error:#}");
                    break;
                }
            };
            let list = answer.as_array().map(Vec::as_slice).unwrap_or_default();
            for raw in list {
                if events.len() == limit {
                    break;
                }
                let Some(candidate) = MetricsActivityCandidate::read(raw, options, now) else {
                    continue;
                };
                let extra = match candidate.request() {
                    Some(route) => self
                        .get_json(&route, "event details")
                        .await
                        .inspect_err(|error| {
                            eprintln!("repobeats: details of an event left out: {error:#}");
                        })
                        .ok(),
                    None => None,
                };
                events.extend(candidate.build(extra.as_ref(), options));
            }
            if events.len() == limit || list.len() < 100 {
                break;
            }
        }
        Ok(MetricsActivityData {
            login: login.to_owned(),
            events,
        })
    }

    /// A snippet from a recent commit of `login` for the `metrics_code` card.
    /// The pushes are tried in an order that changes once a day, until a commit
    /// holds a file that can be shown.
    pub async fn metrics_code(
        &self,
        login: &str,
        options: &MetricsCodeOptions,
    ) -> Result<MetricsCodeData> {
        /// Pushes asked about before giving up.
        const PUSHES: usize = 8;

        let now = Utc::now();
        let mut pushes = Vec::new();
        for page in 1..=3 {
            let route = format!("/users/{login}/events?per_page=100&page={page}");
            let answer = match self.get_json(&route, "events").await {
                Ok(answer) => answer,
                Err(error) if page == 1 => return Err(error),
                Err(error) => {
                    eprintln!("repobeats: older events left out: {error:#}");
                    break;
                }
            };
            let list = answer.as_array().map(Vec::as_slice).unwrap_or_default();
            pushes.extend(
                list.iter()
                    .filter_map(|event| MetricsCodePush::read(event, options, now)),
            );
            if list.len() < 100 {
                break;
            }
        }

        let seed = daily_seed(login, now.date_naive());
        let start = match pushes.len() {
            0 => 0,
            count => (seed % count as u64) as usize,
        };
        pushes.rotate_left(start);
        let mut snippet = None;
        for push in pushes.iter().take(PUSHES) {
            // an event says the repository was public then; ask what it is now
            if options.visibility == MetricsCodeVisibility::Public {
                let route = format!("/repos/{}", push.repo);
                match self.get_json(&route, "repository").await {
                    Ok(repo) if repo["private"] == false => {}
                    _ => continue,
                }
            }
            let shas = match push.compare_route() {
                Some(route) => match self.get_json(&route, "commits of a push").await {
                    Ok(compare) => MetricsCodeSnippet::own_commits(&compare, login, options),
                    Err(error) => {
                        eprintln!("repobeats: a push left out: {error:#}");
                        continue;
                    }
                },
                None => vec![push.head().to_owned()],
            };
            // two commits of a push are enough to find something in
            for offset in 0..shas.len().min(2) {
                let index = (seed as usize).wrapping_add(offset) % shas.len();
                let route = push.commit_route(&shas[index]);
                match self.get_json(&route, "commit").await {
                    Ok(commit) => {
                        snippet = MetricsCodeSnippet::from_commit(
                            &commit, &push.repo, login, options, seed,
                        );
                    }
                    Err(error) => eprintln!("repobeats: a commit left out: {error:#}"),
                }
                if snippet.is_some() {
                    break;
                }
            }
            if snippet.is_some() {
                break;
            }
        }
        Ok(MetricsCodeData {
            login: login.to_owned(),
            snippet,
        })
    }

    /// Who authored the commits of `repository`, for the `metrics_contributors`
    /// card: the repository, up to ten pages of its commits, one request per
    /// picture, and with the `categories` section one request per commit of the
    /// newest ones. `public_only` refuses a private repository like a missing
    /// one.
    pub async fn metrics_contributors(
        &self,
        repository: &RepositoryName,
        options: &MetricsContributorsOptions,
        public_only: bool,
    ) -> Result<MetricsContributorsData> {
        /// Pages of 100 commits read at most.
        const PAGES: usize = 10;
        /// Commits whose files are read for the categories.
        const FILES_OF: usize = 50;

        let repo = self
            .get_json(&format!("/repos/{repository}"), "repository")
            .await?;
        if public_only && repo["private"] != false {
            bail!(
                "GitHub returned 404 for contributors: repository `{repository}` was not found or is private"
            );
        }
        let base = match &options.base {
            Some(base) => {
                let route = format!("/repos/{repository}/commits/{base}");
                let commit = self.get_json(&route, "base commit").await?;
                let sha = commit["sha"]
                    .as_str()
                    .context("GitHub sent the base commit in an unexpected shape")?;
                Some(sha.to_owned())
            }
            None => None,
        };
        let head = options.head.as_ref().map_or_else(String::new, |head| {
            let encoded: String = form_urlencoded::byte_serialize(head.as_bytes()).collect();
            format!("&sha={encoded}")
        });

        let mut tally = MetricsContributorsTally::default();
        let mut truncated = false;
        for page in 1..=PAGES {
            let route = format!("/repos/{repository}/commits?per_page=100&page={page}{head}");
            let answer = match self.client.get::<Value, _, ()>(&route, None::<&()>).await {
                Ok(answer) => answer,
                // 409 means the repository has no commits yet.
                Err(error) if status(&error) == Some(409) => break,
                Err(error) => {
                    let hint = request_hint("commits", &error);
                    return Err(anyhow::Error::new(error).context(hint));
                }
            };
            let list = answer.as_array().map(Vec::as_slice).unwrap_or_default();
            if tally.add(list, base.as_deref(), options) || list.len() < 100 {
                break;
            }
            truncated = page == PAGES;
        }

        let shown_head = options
            .head
            .clone()
            .or_else(|| repo["default_branch"].as_str().map(str::to_owned))
            .unwrap_or_else(|| "HEAD".to_owned());
        let name = repo["full_name"]
            .as_str()
            .map_or_else(|| repository.to_string(), str::to_owned);
        let (mut data, authored) = tally.finish(name, shown_head, truncated, options);

        if options.shows(MetricsContributorsSection::Categories) {
            let mut changes = Vec::new();
            for (sha, login) in authored.into_iter().take(FILES_OF) {
                let route = format!("/repos/{repository}/commits/{sha}");
                match self.get_json(&route, "files of a commit").await {
                    Ok(commit) => {
                        let files = commit["files"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|file| file["filename"].as_str().map(str::to_owned))
                            .collect();
                        changes.push((login, files));
                    }
                    Err(error) => {
                        eprintln!("repobeats: the files of a commit left out: {error:#}");
                        // the rate limit is spent: the rest would fail too
                        if format!("{error}").contains("403") {
                            break;
                        }
                    }
                }
            }
            data.categorize(&changes, options);
        }

        for contributor in &mut data.contributors {
            let Some(url) = &contributor.avatar_url else {
                continue;
            };
            let separator = if url.contains('?') { '&' } else { '?' };
            match self.picture(&format!("{url}{separator}s=44")).await {
                Ok(picture) => contributor.avatar = Some(picture),
                Err(error) => eprintln!("repobeats: an avatar left out: {error:#}"),
            }
        }
        Ok(data)
    }

    /// The discussions of `login` for the `metrics_discussions` card: their
    /// totals, then up to ten pages of discussions and of comments.
    /// `public_only` leaves out what is in private repositories. GraphQL
    /// refuses anonymous requests, so this needs a token.
    pub async fn metrics_discussions(
        &self,
        login: &str,
        public_only: bool,
    ) -> Result<MetricsDiscussionsData> {
        const PAGES: usize = 10;
        const TOTALS: &str = "query($login:String!){user(login:$login){started:repositoryDiscussions{totalCount}comments:repositoryDiscussionComments{totalCount}answers:repositoryDiscussionComments(onlyAnswers:true){totalCount}}}";
        const DISCUSSIONS: &str = "query($login:String!,$after:String){user(login:$login){list:repositoryDiscussions(first:100,after:$after,orderBy:{field:CREATED_AT,direction:DESC}){pageInfo{hasNextPage endCursor}nodes{upvoteCount category{emojiHTML name}repository{isPrivate}}}}}";
        const COMMENTS: &str = "query($login:String!,$after:String){user(login:$login){list:repositoryDiscussionComments(first:100,after:$after){pageInfo{hasNextPage endCursor}nodes{upvoteCount isAnswer discussion{repository{isPrivate}}}}}}";

        if !self.authenticated {
            bail!(
                "the metrics_discussions card needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let payload = serde_json::json!({ "query": TOTALS, "variables": { "login": login } });
        let data = self.graphql_data(&payload, "discussions", login).await?;
        let user = answer(&data, "user");
        if user.is_null() {
            bail!("GitHub returned 404 for discussions: user `{login}` does not exist");
        }
        let totals = ["started", "comments", "answers"]
            .map(|name| user[name]["totalCount"].as_u64().unwrap_or(0));

        let mut tally = MetricsDiscussionsTally::new(login, public_only);
        let mut truncated = false;
        for (query, comments) in [(DISCUSSIONS, false), (COMMENTS, true)] {
            let mut after: Option<String> = None;
            for page in 1..=PAGES {
                let payload = serde_json::json!({
                    "query": query,
                    "variables": { "login": login, "after": after },
                });
                let data = self.graphql_data(&payload, "discussions", login).await?;
                let list = &answer(&data, "user")["list"];
                let nodes = list["nodes"]
                    .as_array()
                    .context("GitHub sent the discussions in an unexpected shape")?;
                if comments {
                    tally.comments(nodes);
                } else {
                    tally.discussions(nodes);
                }
                if list["pageInfo"]["hasNextPage"] != true {
                    break;
                }
                after = list["pageInfo"]["endCursor"].as_str().map(str::to_owned);
                truncated |= page == PAGES;
            }
        }
        Ok(tally.finish(totals, truncated))
    }

    /// The counts of the `metrics_followup` card: up to five pages of the
    /// repositories `login` owns, and one search request for what the user
    /// opened. With `indepth` the repositories are searched one by one, at most
    /// twenty. `public_only` counts public repositories only. This needs a
    /// token.
    pub async fn metrics_followup(
        &self,
        login: &str,
        options: &MetricsFollowupOptions,
        public_only: bool,
    ) -> Result<MetricsFollowupData> {
        const PAGES: usize = 5;
        /// Repositories searched one by one.
        const INDEPTH: usize = 20;
        const NAME: &str = "query($login:String!){repositoryOwner(login:$login){login ... on User{name}... on Organization{name}}}";

        if !self.authenticated {
            bail!(
                "the metrics_followup card needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let payload = serde_json::json!({ "query": NAME, "variables": { "login": login } });
        let data = self.graphql_data(&payload, "follow-up", login).await?;
        let owner = answer(&data, "repositoryOwner");
        let Some(found) = owner["login"].as_str() else {
            bail!("GitHub returned 404 for follow-up: user `{login}` does not exist");
        };
        let mut result = MetricsFollowupData {
            login: found.to_owned(),
            name: owner["name"]
                .as_str()
                .filter(|name| !name.trim().is_empty())
                .unwrap_or(found)
                .to_owned(),
            ..Default::default()
        };

        if options.shows(MetricsFollowupSection::Repositories) {
            let mut filters = String::new();
            if public_only {
                filters.push_str(",privacy:PUBLIC");
            }
            if !options.archived {
                filters.push_str(",isArchived:false");
            }
            let query = format!(
                "query($login:String!,$after:String){{repositoryOwner(login:$login){{repositories(ownerAffiliations:OWNER,isFork:false{filters},first:100,after:$after,orderBy:{{field:PUSHED_AT,direction:DESC}}){{pageInfo{{hasNextPage endCursor}}nodes{{nameWithOwner isPrivate io:issues(states:OPEN){{totalCount}}ic:issues(states:CLOSED){{totalCount}}po:pullRequests(states:OPEN){{totalCount}}pc:pullRequests(states:CLOSED){{totalCount}}pm:pullRequests(states:MERGED){{totalCount}}}}}}}}}}"
            );
            let mut after: Option<String> = None;
            let mut totals = MetricsFollowupStatus::default();
            // repositories with anything to search, in the order pushed
            let mut busy = Vec::new();
            for page in 1..=PAGES {
                let payload = serde_json::json!({
                    "query": query,
                    "variables": { "login": login, "after": after },
                });
                let data = self.graphql_data(&payload, "follow-up", login).await?;
                let list = &answer(&data, "repositoryOwner")["repositories"];
                let nodes = list["nodes"]
                    .as_array()
                    .context("GitHub sent the repositories in an unexpected shape")?;
                for node in nodes {
                    if public_only && node["isPrivate"] != false {
                        continue;
                    }
                    let count = |name: &str| node[name]["totalCount"].as_u64().unwrap_or(0);
                    let issues = MetricsIssueCounts {
                        open: count("io"),
                        closed: count("ic"),
                        ..Default::default()
                    };
                    let pulls = MetricsPullCounts {
                        open: count("po"),
                        closed: count("pc"),
                        merged: count("pm"),
                        drafts: 0,
                    };
                    result.counted += 1;
                    totals.issues.add(issues);
                    totals.pulls.add(pulls);
                    if issues.total() + pulls.total() > 0
                        && let Some(name) = node["nameWithOwner"].as_str()
                    {
                        busy.push(name.to_owned());
                    }
                }
                if list["pageInfo"]["hasNextPage"] != true {
                    break;
                }
                after = list["pageInfo"]["endCursor"].as_str().map(str::to_owned);
                result.truncated = page == PAGES;
            }

            if options.indepth {
                // the searches give drafts and skipped too, so the totals come
                // from the same repositories as the community's numbers
                let mut all = MetricsFollowupStatus::default();
                let mut community = MetricsFollowupStatus::default();
                result.truncated |= busy.len() > INDEPTH;
                result.counted = busy.len().min(INDEPTH) as u64;
                for repository in busy.into_iter().take(INDEPTH) {
                    let insiders = self.insiders(&repository, public_only).await;
                    let without: String = insiders
                        .iter()
                        .map(|login| format!(" -author:{login}"))
                        .collect();
                    let scopes = [
                        format!("repo:{repository}"),
                        format!("repo:{repository}{without}"),
                    ];
                    let [every, outside] = self.statuses(login, &scopes).await?;
                    all.issues.add(every.issues);
                    all.pulls.add(every.pulls);
                    community.issues.add(outside.issues);
                    community.pulls.add(outside.pulls);
                }
                result.repositories = Some(all);
                result.community = Some(community);
            } else {
                result.repositories = Some(totals);
            }
        }

        if options.shows(MetricsFollowupSection::User) {
            let mut scope = format!("author:{found}", found = result.login);
            if public_only {
                scope.push_str(" is:public");
            }
            if !options.archived {
                scope.push_str(" archived:false");
            }
            let [status] = self.statuses(login, &[scope]).await?;
            result.user = Some(status);
        }
        Ok(result)
    }

    /// Who counts as an insider of `repository`: its collaborators, which
    /// GitHub only lists to who may push to it, or else just the owner. The
    /// server (`public_only`) does not ask, as the list is not public.
    async fn insiders(&self, repository: &str, public_only: bool) -> Vec<String> {
        const QUERY: &str = "query($owner:String!,$name:String!){repository(owner:$owner,name:$name){collaborators(first:50){nodes{login}}}}";
        let Some((owner, name)) = repository.split_once('/') else {
            return Vec::new();
        };
        if !public_only {
            let variables = serde_json::json!({ "owner": owner, "name": name });
            if let Some(data) = self
                .optional_graphql(QUERY, &variables, "the collaborators")
                .await
            {
                let list: Vec<String> = data["repository"]["collaborators"]["nodes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|node| node["login"].as_str().map(str::to_owned))
                    .collect();
                if !list.is_empty() {
                    return list;
                }
            }
        }
        vec![owner.to_owned()]
    }

    /// The issues and pull requests of each of `scopes` (search qualifiers),
    /// from one request with a search per number. The parts do not overlap.
    async fn statuses<const N: usize>(
        &self,
        login: &str,
        scopes: &[String; N],
    ) -> Result<[MetricsFollowupStatus; N]> {
        const PARTS: [&str; 8] = [
            "is:issue is:open draft:false",
            "is:issue is:open draft:true",
            "is:issue is:closed -label:wontfix -label:duplicate",
            "is:issue is:closed label:wontfix,duplicate",
            "is:pr is:open draft:false",
            "is:pr is:open draft:true",
            "is:pr is:closed is:unmerged",
            "is:pr is:merged",
        ];
        let mut variables = serde_json::Map::new();
        let mut arguments = Vec::new();
        let mut fields = String::new();
        for (s, scope) in scopes.iter().enumerate() {
            for (p, part) in PARTS.iter().enumerate() {
                let name = format!("q{}", s * PARTS.len() + p);
                variables.insert(name.clone(), format!("{scope} {part}").into());
                arguments.push(format!("${name}:String!"));
                fields.push_str(&format!(
                    "{name}:search(query:${name},type:ISSUE,first:0){{issueCount}}"
                ));
            }
        }
        let query = format!("query({}){{{fields}}}", arguments.join(","));
        let payload = serde_json::json!({ "query": query, "variables": variables });
        let data = self.graphql_data(&payload, "follow-up", login).await?;
        let data = if data["data"].is_null() {
            &data
        } else {
            &data["data"]
        };
        let mut result = [MetricsFollowupStatus::default(); N];
        for (s, status) in result.iter_mut().enumerate() {
            let mut counts = [0; 8];
            for (p, count) in counts.iter_mut().enumerate() {
                let name = format!("q{}", s * PARTS.len() + p);
                *count = data[name.as_str()]["issueCount"]
                    .as_u64()
                    .context("GitHub sent a search count in an unexpected shape")?;
            }
            let [
                open,
                drafts,
                closed,
                skipped,
                pr_open,
                pr_drafts,
                pr_closed,
                merged,
            ] = counts;
            status.issues = MetricsIssueCounts {
                open,
                closed,
                drafts,
                skipped,
            };
            status.pulls = MetricsPullCounts {
                open: pr_open,
                closed: pr_closed,
                merged,
                drafts: pr_drafts,
            };
        }
        Ok(result)
    }

    /// The gists of `login`, up to 1,000. `public_only` leaves secret gists
    /// out. This needs a token.
    pub async fn metrics_gists(&self, login: &str, public_only: bool) -> Result<MetricsGistsData> {
        const PAGES: usize = 10;
        const GISTS: &str = "query($login:String!,$after:String,$privacy:GistPrivacy!){user(login:$login){gists(first:100,after:$after,privacy:$privacy,orderBy:{field:UPDATED_AT,direction:DESC}){totalCount pageInfo{hasNextPage endCursor}nodes{isFork stargazerCount forks{totalCount}comments{totalCount}files(limit:100){name}}}}}";

        if !self.authenticated {
            bail!(
                "the metrics_gists card needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let privacy = if public_only { "PUBLIC" } else { "ALL" };
        let mut gists = MetricsGistsData::new(login);
        let mut after: Option<String> = None;
        for page in 1..=PAGES {
            let payload = serde_json::json!({
                "query": GISTS,
                "variables": { "login": login, "after": after, "privacy": privacy },
            });
            let data = self.graphql_data(&payload, "gists", login).await?;
            let user = answer(&data, "user");
            if user.is_null() {
                bail!("GitHub returned 404 for gists: user `{login}` does not exist");
            }
            let list = &user["gists"];
            let nodes = list["nodes"]
                .as_array()
                .context("GitHub sent the gists in an unexpected shape")?;
            gists.gists = list["totalCount"].as_u64().unwrap_or(0);
            gists.add(nodes);
            if list["pageInfo"]["hasNextPage"] != true {
                break;
            }
            after = list["pageInfo"]["endCursor"].as_str().map(str::to_owned);
            gists.truncated = page == PAGES;
        }
        Ok(gists)
    }

    /// When `login` pushes and what their recent commits look like, for the
    /// `metrics_habits` card: up to three pages of events, then at most 60
    /// requests for the commits, newest first.
    pub async fn metrics_habits(
        &self,
        login: &str,
        options: &MetricsHabitsOptions,
    ) -> Result<MetricsHabitsData> {
        /// Requests for commits and comparisons.
        const REQUESTS: usize = 60;
        /// Repositories asked whether they are still public.
        const REPOSITORIES: usize = 30;

        let now = Utc::now();
        let from = options.from.min(300) as usize;
        let mut pushes = Vec::new();
        for page in 1..=from.div_ceil(100) {
            let route = format!("/users/{login}/events?per_page=100&page={page}");
            let answer = match self.get_json(&route, "events").await {
                Ok(answer) => answer,
                Err(error) if page == 1 => return Err(error),
                Err(error) => {
                    eprintln!("repobeats: older events left out: {error:#}");
                    break;
                }
            };
            let list = answer.as_array().map(Vec::as_slice).unwrap_or_default();
            pushes.extend(
                list.iter()
                    .take(from - (page - 1) * 100)
                    .filter_map(|event| MetricsHabitsPush::read(event, login, options, now)),
            );
            if list.len() < 100 {
                break;
            }
        }

        // an event says the repository was public then; ask what it is now
        if options.visibility == MetricsHabitsVisibility::Public {
            let mut public: HashMap<String, bool> = HashMap::new();
            for push in &pushes {
                if public.len() < REPOSITORIES && !public.contains_key(&push.repo) {
                    let route = format!("/repos/{}", push.repo);
                    let is_public = self
                        .get_json(&route, "repository")
                        .await
                        .is_ok_and(|repo| repo["private"] == false);
                    public.insert(push.repo.clone(), is_public);
                }
            }
            pushes.retain(|push| public.get(&push.repo) == Some(&true));
        }

        let mut tally = MetricsHabitsTally::new(login, options);
        for push in &pushes {
            tally.push(push);
        }
        let mut budget = REQUESTS;
        let patches = options.facts || options.charts;
        for push in pushes.iter().filter(|_| patches) {
            if budget == 0 {
                tally.truncated();
                break;
            }
            let shas: Vec<String> = match push.compare_route() {
                Some(route) => {
                    budget -= 1;
                    let compare = match self.get_json(&route, "commits of a push").await {
                        Ok(compare) => compare,
                        Err(error) => {
                            eprintln!("repobeats: a push left out: {error:#}");
                            continue;
                        }
                    };
                    let all = compare["commits"]
                        .as_array()
                        .map(Vec::as_slice)
                        .unwrap_or_default();
                    // when every commit is the user's and new, the changes of the
                    // comparison are theirs: no request per commit
                    if !all.is_empty() && all.iter().all(|commit| tally.wants(commit)) {
                        all.iter().for_each(|commit| tally.commit(commit));
                        tally.files(&compare["files"]);
                        continue;
                    }
                    all.iter()
                        .filter(|commit| tally.wants(commit))
                        .filter_map(|commit| commit["sha"].as_str().map(str::to_owned))
                        .collect()
                }
                None => vec![push.head().to_owned()],
            };
            for sha in shas {
                if budget == 0 {
                    tally.truncated();
                    break;
                }
                budget -= 1;
                match self.get_json(&push.commit_route(&sha), "commit").await {
                    Ok(commit) if tally.wants(&commit) => {
                        tally.commit(&commit);
                        tally.files(&commit["files"]);
                    }
                    Ok(_) => {}
                    Err(error) => eprintln!("repobeats: a commit left out: {error:#}"),
                }
            }
        }
        Ok(tally.finish())
    }

    async fn optional_graphql(&self, query: &str, variables: &Value, what: &str) -> Option<Value> {
        let payload = serde_json::json!({ "query": query, "variables": variables });
        match self.client.graphql::<Value>(&payload).await {
            Ok(mut answer) => Some(match answer.get_mut("data") {
                Some(data) => data.take(),
                None => answer,
            }),
            Err(error) => {
                eprintln!("repobeats: {what} left out: {error}");
                None
            }
        }
    }

    /// Every commit `login` ever authored, from the commit search.
    async fn total_commits(&self, login: &str) -> Result<u64> {
        let body: Value = self
            .client
            .get(
                "/search/commits",
                Some(&[
                    ("q", format!("author:{login}")),
                    ("per_page", "1".to_owned()),
                ]),
            )
            .await
            .map_err(|error| {
                let hint = request_hint("the number of commits", &error);
                anyhow::Error::new(error).context(hint)
            })?;
        body["total_count"]
            .as_u64()
            .context("GitHub sent the number of commits in an unexpected shape")
    }

    /// Sends a GraphQL request and returns its `data`. A missing user, a rate
    /// limit and any other GraphQL error become a message that names `what`.
    async fn graphql_data(&self, payload: &Value, what: &str, login: &str) -> Result<Value> {
        match self.client.graphql(payload).await {
            Ok(data) => Ok(data),
            Err(octocrab::Error::Graphql { source, .. }) => {
                let message = source
                    .0
                    .first()
                    .map_or_else(String::new, |error| error.message.clone());
                if message.contains("Could not resolve to a User") {
                    bail!("GitHub returned 404 for {what}: user `{login}` does not exist");
                }
                if message.to_ascii_lowercase().contains("rate limit") {
                    bail!("GitHub refused the {what} request (403): rate limit hit");
                }
                bail!("GitHub GraphQL error: {message}");
            }
            Err(error) => {
                let hint = request_hint(what, &error);
                Err(anyhow::Error::new(error).context(hint))
            }
        }
    }

    /// The languages of every repository `login` owns, forks left out: one
    /// GraphQL request per 100 repositories, at most 10 requests (the 1,000
    /// most recently pushed). GraphQL refuses anonymous requests, so this
    /// needs a token. Private repositories show only to a token that can see
    /// them.
    pub async fn user_languages(&self, login: &str) -> Result<UserLanguages> {
        const PAGES: usize = 10;
        const QUERY: &str = "query($login:String!,$after:String){user(login:$login){repositories(ownerAffiliations:OWNER,isFork:false,first:100,after:$after,orderBy:{field:PUSHED_AT,direction:DESC}){pageInfo{hasNextPage endCursor}nodes{name languages(first:10,orderBy:{field:SIZE,direction:DESC}){edges{size node{name}}}}}}}";
        if !self.authenticated {
            bail!(
                "the language card for a profile needs a GitHub token (REPOBEATS_TOKEN or GITHUB_TOKEN): GitHub's GraphQL API refuses anonymous requests"
            );
        }
        let mut repositories = Vec::new();
        let mut after: Option<String> = None;
        for _ in 0..PAGES {
            let payload = serde_json::json!({
                "query": QUERY,
                "variables": { "login": login, "after": after },
            });
            // octocrab returns the `data` part, and turns GraphQL errors into `Err`.
            let data: Value = match self.client.graphql(&payload).await {
                Ok(data) => data,
                Err(octocrab::Error::Graphql { source, .. }) => {
                    let message = source
                        .0
                        .first()
                        .map_or_else(String::new, |error| error.message.clone());
                    if message.contains("Could not resolve to a User") {
                        bail!("GitHub returned 404 for languages: user `{login}` does not exist");
                    }
                    if message.to_ascii_lowercase().contains("rate limit") {
                        bail!("GitHub refused the languages request (403): rate limit hit");
                    }
                    bail!("GitHub GraphQL error: {message}");
                }
                Err(error) => {
                    let hint = request_hint("languages", &error);
                    return Err(anyhow::Error::new(error).context(hint));
                }
            };
            let Some(page) = parse_languages_page(&data) else {
                bail!("GitHub returned 404 for languages: user `{login}` does not exist");
            };
            repositories.extend(page.repositories);
            match page.next {
                Some(cursor) => after = Some(cursor),
                None => break,
            }
        }
        Ok(UserLanguages {
            login: login.to_owned(),
            repositories,
        })
    }

    /// One request: bytes of code per language.
    pub async fn languages(&self, repository: &RepositoryName) -> Result<LanguageBreakdown> {
        let route = format!("/repos/{repository}/languages");
        let body = self.get_json(&route, "languages").await?;
        Ok(parse_languages(&body))
    }

    /// Two requests: repository details and the latest release (none is fine).
    pub async fn overview(&self, repository: &RepositoryName) -> Result<RepoOverview> {
        let now = Utc::now();
        let repo = self
            .get_json(&format!("/repos/{repository}"), "repository")
            .await?;
        let release = match self
            .client
            .get::<Value, _, ()>(format!("/repos/{repository}/releases/latest"), None::<&()>)
            .await
        {
            Ok(body) => body["tag_name"]
                .as_str()
                .or_else(|| body["name"].as_str())
                .map(str::to_owned),
            Err(error) if status(&error) == Some(404) => None,
            Err(error) => {
                let hint = request_hint("latest release", &error);
                return Err(anyhow::Error::new(error).context(hint));
            }
        };
        Ok(RepoOverview::from_json(
            repository.clone(),
            now,
            &repo,
            release,
        ))
    }

    /// One request: the facts of the pin card (description, language, stars,
    /// forks). A private repository is refused like a missing one, so a pin
    /// card never gives one away.
    pub async fn pin(&self, repository: &RepositoryName) -> Result<PinData> {
        let repo = self
            .get_json(&format!("/repos/{repository}"), "repository")
            .await?;
        PinData::from_json(&repo).with_context(|| {
            format!(
                "GitHub returned 404 for pin: repository `{repository}` was not found or is private"
            )
        })
    }

    /// The facts of the gist card (description, language, stars, forks).
    ///
    /// One REST request gives the description, the files and the owner and
    /// needs no token. The REST API has no star count, so with a token a
    /// second request (GraphQL) adds the stars and the exact number of forks;
    /// if that one fails the card is drawn without them. A secret gist is
    /// refused like a missing one, so a gist card never gives one away.
    pub async fn gist(&self, id: &str) -> Result<GistData> {
        let body = self
            .client
            .get::<Value, _, ()>(format!("/gists/{id}"), None::<&()>)
            .await
            .map_err(|error| {
                if status(&error) == Some(404) {
                    anyhow::anyhow!(
                        "GitHub returned 404 for gist: gist `{id}` was not found or is not public"
                    )
                } else {
                    let hint = request_hint("gist", &error);
                    anyhow::Error::new(error).context(hint)
                }
            })?;
        let data = GistData::from_json(&body).with_context(|| {
            format!("GitHub returned 404 for gist: gist `{id}` was not found or is not public")
        })?;
        if !self.authenticated || data.owner == "anonymous" {
            return Ok(data);
        }
        let payload = serde_json::json!({
            "query": GIST_COUNTS_QUERY,
            "variables": { "login": data.owner, "name": id },
        });
        Ok(match self.client.graphql::<Value>(&payload).await {
            Ok(answer) => data.with_counts(&answer),
            Err(_) => data,
        })
    }

    /// The hero card's facts: the profile (one request, no token needed for a
    /// public profile) and the profile photo.
    ///
    /// The photo is fetched with a separate client that has no token, so the
    /// token never goes to the avatar host. If the photo cannot be fetched the
    /// card is still drawn, with an empty portrait.
    pub async fn hero(&self, login: &str) -> Result<HeroData> {
        let user = self
            .client
            .get::<Value, _, ()>(format!("/users/{login}"), None::<&()>)
            .await
            .map_err(|error| {
                if status(&error) == Some(404) {
                    anyhow::anyhow!("GitHub returned 404 for hero: user `{login}` was not found")
                } else {
                    let hint = request_hint("profile", &error);
                    anyhow::Error::new(error).context(hint)
                }
            })?;
        let data = HeroData::from_json(&user)
            .with_context(|| format!("GitHub returned no profile for user `{login}`"))?;
        let Some(url) = HeroData::avatar_url(&user) else {
            return Ok(data);
        };
        Ok(match self.download(&url).await {
            Ok(bytes) => data.with_avatar(bytes),
            Err(error) => {
                eprintln!("repobeats: the profile photo of {login} was not fetched: {error:#}");
                data
            }
        })
    }

    /// The bytes behind a public `https://` address, at most 2 MB (a 400 px
    /// avatar is far smaller, and the server keeps it in memory).
    async fn download(&self, url: &str) -> Result<Vec<u8>> {
        use http_body_util::BodyExt as _;
        const LIMIT: usize = 2 * 1024 * 1024;
        let client = Octocrab::builder()
            .build()
            .context("failed to build the photo client")?;
        let response = client
            ._get(url)
            .await
            .with_context(|| format!("request to {url} failed"))?;
        if !response.status().is_success() {
            bail!("{url} answered {}", response.status());
        }
        let bytes = response
            .into_body()
            .collect()
            .await
            .context("the photo was cut off")?
            .to_bytes();
        if bytes.len() > LIMIT {
            bail!("the photo is larger than 2 MB");
        }
        Ok(bytes.to_vec())
    }

    /// The facts of the chat card: the profile (one request, no token needed),
    /// the owned repositories for the default conversation (one request, left
    /// out if it fails) and the avatar picture (one request to GitHub's image
    /// server, or to the `https://` address the user gave; the card is drawn
    /// with the initials if it fails).
    pub async fn chat(&self, login: &str, avatar: &AvatarSource) -> Result<ChatData> {
        let user = self
            .client
            .get::<Value, _, ()>(format!("/users/{login}"), None::<&()>)
            .await
            .map_err(|error| {
                if status(&error) == Some(404) {
                    anyhow::anyhow!("GitHub returned 404 for chat: user `{login}` was not found")
                } else {
                    let hint = request_hint("user", &error);
                    anyhow::Error::new(error).context(hint)
                }
            })?;
        let mut data = ChatData::from_json(&user)
            .with_context(|| format!("GitHub returned no profile for chat: user `{login}`"))?;
        match self
            .client
            .get::<Value, _, ()>(
                format!("/users/{login}/repos?per_page=100&sort=pushed&type=owner"),
                None::<&()>,
            )
            .await
        {
            Ok(repos) => data = data.with_repos(&repos),
            Err(error) => {
                eprintln!("repobeats: could not read the repositories of {login}: {error}")
            }
        }
        let url = match avatar {
            AvatarSource::Hidden => None,
            AvatarSource::Url(url) => Some(url.clone()),
            AvatarSource::GitHub => data.avatar_url.as_ref().map(|url| {
                let separator = if url.contains('?') { '&' } else { '?' };
                format!("{url}{separator}s=160")
            }),
        };
        if let Some(url) = url {
            match self.picture(&url).await {
                Ok(picture) => data.avatar = Some(picture),
                Err(error) => eprintln!("repobeats: no avatar, drawing the initials: {error:#}"),
            }
        }
        Ok(data)
    }

    /// A picture of at most 2 MB. Follows one redirect. The token is never sent
    /// outside GitHub.
    async fn picture(&self, url: &str) -> Result<ChatAvatar> {
        const LIMIT: usize = 2 * 1024 * 1024;
        let mut target = url.to_owned();
        for _ in 0..2 {
            let response = self
                .client
                ._get(target.clone())
                .await
                .with_context(|| format!("request for {target} failed"))?;
            if response.status().is_redirection() {
                let location = response
                    .headers()
                    .get("location")
                    .and_then(|value| value.to_str().ok())
                    .filter(|location| location.starts_with("https://"))
                    .context("redirect without an https location")?;
                target = location.to_owned();
                continue;
            }
            if !response.status().is_success() {
                bail!("{target} answered {}", response.status());
            }
            let bytes = response
                .into_body()
                .collect()
                .await
                .map_err(|error| anyhow::anyhow!("reading {target} failed: {error}"))?
                .to_bytes();
            if bytes.len() > LIMIT {
                bail!("{target} is larger than 2 MB");
            }
            return ChatAvatar::from_bytes(&bytes)
                .with_context(|| format!("{target} is not a PNG, JPEG, GIF or WebP picture"));
        }
        bail!("too many redirects for {url}")
    }

    async fn get_json(&self, route: &str, what: &str) -> Result<Value> {
        self.client
            .get::<Value, _, ()>(route, None::<&()>)
            .await
            .map_err(|error| {
                let hint = request_hint(what, &error);
                anyhow::Error::new(error).context(hint)
            })
    }

    async fn commits(
        &self,
        repository: &RepositoryName,
        since: DateTime<Utc>,
        until: DateTime<Utc>,
    ) -> Result<Vec<RepoCommit>> {
        let first = self
            .client
            .repos(repository.owner(), repository.name())
            .list_commits()
            .since(since)
            .until(until)
            .per_page(100_u8)
            .send()
            .await;
        let page = match first {
            Ok(page) => page,
            // 409 means the repository has no commits yet.
            Err(error) if status(&error) == Some(409) => return Ok(Vec::new()),
            Err(error) => {
                let hint = request_hint("commits", &error);
                return Err(anyhow::Error::new(error).context(hint));
            }
        };
        self.collect_pages(page).await
    }

    async fn issues(
        &self,
        repository: &RepositoryName,
        since: DateTime<Utc>,
    ) -> Result<Vec<Issue>> {
        let page = self
            .client
            .issues(repository.owner(), repository.name())
            .list()
            .state(State::All)
            .since(since)
            .sort(Sort::Updated)
            .direction(Direction::Descending)
            .per_page(100_u8)
            .send()
            .await
            .map_err(|error| {
                let hint = request_hint("issues", &error);
                anyhow::Error::new(error).context(hint)
            })?;
        self.collect_pages(page).await
    }

    async fn collect_pages<T>(&self, mut page: Page<T>) -> Result<Vec<T>>
    where
        T: DeserializeOwned,
    {
        let mut items = Vec::new();
        for page_number in 1..=self.max_pages {
            items.append(&mut page.items);
            if page.next.is_none() {
                return Ok(items);
            }
            if page_number == self.max_pages {
                bail!(
                    "pagination exceeded max_pages ({}); raise `max_pages` to include more history",
                    self.max_pages
                );
            }
            page = self
                .client
                .get_page(&page.next)
                .await
                .context("GitHub pagination request failed")?
                .context("GitHub pagination omitted the next page")?;
        }
        Ok(items)
    }
}

fn status(error: &octocrab::Error) -> Option<u16> {
    match error {
        octocrab::Error::GitHub { source, .. } => Some(source.status_code.as_u16()),
        _ => None,
    }
}

fn request_hint(what: &str, error: &octocrab::Error) -> String {
    match status(error) {
        Some(401) => format!(
            "GitHub rejected the token while reading {what} (401): it is invalid or expired"
        ),
        Some(403) => format!(
            "GitHub refused the {what} request (403): rate limit hit, or the token lacks read access"
        ),
        Some(404) => format!(
            "GitHub returned 404 for {what}: the repository does not exist, or the token cannot see it (private repositories need a token with read access to contents, issues and pull requests)"
        ),
        _ => format!("GitHub {what} request failed"),
    }
}
