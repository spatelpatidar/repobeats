use std::collections::HashMap;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::RepositoryName;

pub const ACTIVITY_WINDOW_DAYS: usize = 365;
pub const COLLECTION_DAYS: i64 = (ACTIVITY_WINDOW_DAYS * 2) as i64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventKind {
    Commit,
    Issue,
    PullRequest,
}

#[derive(Clone, Debug)]
pub struct RepositoryEvent {
    pub kind: EventKind,
    pub created_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    pub contributor: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DailyActivity {
    pub issues_opened: u32,
    pub issues_closed: u32,
    pub pulls_opened: u32,
    pub pulls_closed: u32,
    pub pushes: u32,
}

impl DailyActivity {
    pub fn contributions(&self) -> u32 {
        self.issues_opened + self.pulls_opened + self.pushes
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ContributorActivity {
    pub name: String,
    pub total: u32,
    pub days: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ActivitySnapshot {
    pub repository: RepositoryName,
    pub generated_at: DateTime<Utc>,
    pub current: Vec<DailyActivity>,
    pub previous: Vec<DailyActivity>,
    pub contributors: Vec<ContributorActivity>,
}

#[derive(Clone, Copy, Debug)]
pub struct ActivityPeriod<'a> {
    pub current: &'a [DailyActivity],
    pub previous: &'a [DailyActivity],
}

impl ActivitySnapshot {
    pub fn from_events(
        repository: RepositoryName,
        generated_at: DateTime<Utc>,
        events: &[RepositoryEvent],
    ) -> Self {
        let current_start =
            generated_at.date_naive() - Duration::days((ACTIVITY_WINDOW_DAYS - 1) as i64);
        let previous_start = current_start - Duration::days(ACTIVITY_WINDOW_DAYS as i64);
        let mut current = vec![DailyActivity::default(); ACTIVITY_WINDOW_DAYS];
        let mut previous = vec![DailyActivity::default(); ACTIVITY_WINDOW_DAYS];
        let mut contributors: HashMap<String, Vec<u32>> = HashMap::new();

        for event in events {
            let created = event.created_at.date_naive();
            if let Some(index) = day_index(created, current_start) {
                add_created(&mut current[index], event.kind);
                let name = normalized_contributor(&event.contributor);
                contributors.entry(name).or_insert_with(empty_days)[index] += 1;
            } else if let Some(index) = day_index(created, previous_start) {
                add_created(&mut previous[index], event.kind);
            }

            if let Some(closed_at) = event.closed_at {
                let closed = closed_at.date_naive();
                if let Some(index) = day_index(closed, current_start) {
                    add_closed(&mut current[index], event.kind);
                } else if let Some(index) = day_index(closed, previous_start) {
                    add_closed(&mut previous[index], event.kind);
                }
            }
        }

        let mut contributors = contributors
            .into_iter()
            .map(|(name, days)| ContributorActivity {
                total: days.iter().sum(),
                name,
                days,
            })
            .collect::<Vec<_>>();
        contributors.sort_by(|left, right| {
            right
                .total
                .cmp(&left.total)
                .then_with(|| left.name.cmp(&right.name))
        });
        Self {
            repository,
            generated_at,
            current,
            previous,
            contributors,
        }
    }

    pub fn period(&self, days: usize) -> Option<ActivityPeriod<'_>> {
        if days == 0 || self.current.len() < days {
            return None;
        }
        let current_start = self.current.len() - days;
        let previous = if current_start >= days {
            &self.current[current_start - days..current_start]
        } else if current_start == 0 && self.previous.len() >= days {
            &self.previous[self.previous.len() - days..]
        } else {
            return None;
        };
        Some(ActivityPeriod {
            current: &self.current[current_start..],
            previous,
        })
    }

    pub fn pushes(days: &[DailyActivity]) -> u32 {
        days.iter().map(|day| day.pushes).sum()
    }

    pub fn pulls_opened(days: &[DailyActivity]) -> u32 {
        days.iter().map(|day| day.pulls_opened).sum()
    }

    pub fn issue_ratio(days: &[DailyActivity]) -> f64 {
        let opened: u32 = days.iter().map(|day| day.issues_opened).sum();
        let closed: u32 = days.iter().map(|day| day.issues_closed).sum();
        if closed == 0 {
            f64::from(opened)
        } else {
            f64::from(opened) / f64::from(closed)
        }
    }
}

fn empty_days() -> Vec<u32> {
    vec![0; ACTIVITY_WINDOW_DAYS]
}

fn day_index(day: NaiveDate, start: NaiveDate) -> Option<usize> {
    let index = day.signed_duration_since(start).num_days();
    (0..ACTIVITY_WINDOW_DAYS as i64)
        .contains(&index)
        .then_some(index as usize)
}

fn normalized_contributor(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        "unknown".to_owned()
    } else {
        name.to_owned()
    }
}

fn add_created(day: &mut DailyActivity, kind: EventKind) {
    match kind {
        EventKind::Commit => day.pushes += 1,
        EventKind::Issue => day.issues_opened += 1,
        EventKind::PullRequest => day.pulls_opened += 1,
    }
}

fn add_closed(day: &mut DailyActivity, kind: EventKind) {
    match kind {
        EventKind::Commit => {}
        EventKind::Issue => day.issues_closed += 1,
        EventKind::PullRequest => day.pulls_closed += 1,
    }
}

/// Bytes of code per language, largest first.
pub type LanguageBreakdown = Vec<(String, u64)>;

/// Parses the body of `GET /repos/{owner}/{repo}/languages`.
pub fn parse_languages(body: &Value) -> LanguageBreakdown {
    let mut languages = body
        .as_object()
        .map(|map| {
            map.iter()
                .filter_map(|(name, bytes)| Some((name.clone(), bytes.as_u64()?)))
                .filter(|(_, bytes)| *bytes > 0)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    languages.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    languages
}

/// The languages of one repository, as a profile's repository list reports them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoLanguages {
    pub name: String,
    pub languages: LanguageBreakdown,
}

/// The language bytes of every repository a user owns (forks left out), kept
/// per repository so one fetch answers every `exclude_repo` and weighting.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UserLanguages {
    pub login: String,
    pub repositories: Vec<RepoLanguages>,
}

/// Names the user asked to leave out, compared the way GitHub does: ignoring
/// case. `owner/name` works as well as `name`.
fn is_excluded(name: &str, exclude: &[String]) -> bool {
    exclude.iter().any(|entry| {
        let entry = entry.rsplit('/').next().unwrap_or(entry);
        entry.eq_ignore_ascii_case(name)
    })
}

impl UserLanguages {
    /// Repositories that count after `exclude_repo` and that have code.
    pub fn repository_count(&self, exclude_repo: &[String]) -> usize {
        self.repositories
            .iter()
            .filter(|repo| !is_excluded(&repo.name, exclude_repo) && !repo.languages.is_empty())
            .count()
    }

    /// One list for the whole profile, largest first. A language is ranked by
    /// `bytes ^ size_weight * repositories ^ count_weight`, where `repositories`
    /// is how many repositories use it: `(1, 0)` ranks by bytes alone, `(0, 1)`
    /// by repository count, and `(0.5, 0.5)` by both. The values are scores
    /// times 1000, not bytes, and only their ratios mean anything.
    pub fn breakdown(
        &self,
        exclude_repo: &[String],
        size_weight: f64,
        count_weight: f64,
    ) -> LanguageBreakdown {
        let mut totals: HashMap<&str, (u64, u32)> = HashMap::new();
        for repo in &self.repositories {
            if is_excluded(&repo.name, exclude_repo) {
                continue;
            }
            for (name, bytes) in &repo.languages {
                if *bytes == 0 {
                    continue;
                }
                let entry = totals.entry(name.as_str()).or_default();
                entry.0 = entry.0.saturating_add(*bytes);
                entry.1 += 1;
            }
        }
        let mut languages: LanguageBreakdown = totals
            .into_iter()
            .map(|(name, (bytes, repos))| {
                let score = (bytes as f64).powf(size_weight) * f64::from(repos).powf(count_weight);
                (name.to_owned(), (score * 1000.0).round() as u64)
            })
            .filter(|(_, score)| *score > 0)
            .collect();
        languages.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
        languages
    }
}

/// One page of a user's repositories with their languages.
#[derive(Debug, Eq, PartialEq)]
pub struct LanguagesPage {
    pub repositories: Vec<RepoLanguages>,
    /// The cursor of the next page, when there is one.
    pub next: Option<String>,
}

/// Reads the `data` of the `user.repositories` GraphQL query. `None` when
/// the user is missing or the shape is not the expected one.
pub fn parse_languages_page(data: &Value) -> Option<LanguagesPage> {
    let repositories = &data["user"]["repositories"];
    let nodes = repositories["nodes"].as_array()?;
    let repositories_list = nodes
        .iter()
        .filter_map(|node| {
            let name = node["name"].as_str()?.to_owned();
            let mut languages: LanguageBreakdown = node["languages"]["edges"]
                .as_array()
                .map(|edges| {
                    edges
                        .iter()
                        .filter_map(|edge| {
                            Some((
                                edge["node"]["name"].as_str()?.to_owned(),
                                edge["size"].as_u64()?,
                            ))
                        })
                        .filter(|(_, bytes)| *bytes > 0)
                        .collect()
                })
                .unwrap_or_default();
            languages
                .sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
            Some(RepoLanguages { name, languages })
        })
        .collect();
    let info = &repositories["pageInfo"];
    let next = info["hasNextPage"]
        .as_bool()
        .unwrap_or(false)
        .then(|| info["endCursor"].as_str().map(str::to_owned))
        .flatten();
    Some(LanguagesPage {
        repositories: repositories_list,
        next,
    })
}

/// Headline facts about a repository.
#[derive(Clone, Debug)]
pub struct RepoOverview {
    pub repository: RepositoryName,
    pub generated_at: DateTime<Utc>,
    pub description: Option<String>,
    pub stars: u64,
    pub forks: u64,
    pub open_issues: u64,
    pub watchers: u64,
    pub license: Option<String>,
    pub language: Option<String>,
    pub pushed_at: Option<DateTime<Utc>>,
    pub latest_release: Option<String>,
}

impl RepoOverview {
    /// Builds an overview from the body of `GET /repos/{owner}/{repo}`.
    pub fn from_json(
        repository: RepositoryName,
        generated_at: DateTime<Utc>,
        repo: &Value,
        latest_release: Option<String>,
    ) -> Self {
        let text = |value: &Value| {
            value
                .as_str()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        let count = |key: &str| repo[key].as_u64().unwrap_or(0);
        let license = match repo["license"]["spdx_id"].as_str() {
            Some(id) if id != "NOASSERTION" && !id.is_empty() => Some(id.to_owned()),
            _ => text(&repo["license"]["name"]),
        };
        Self {
            repository,
            generated_at,
            description: text(&repo["description"]),
            stars: count("stargazers_count"),
            forks: count("forks_count"),
            open_issues: count("open_issues_count"),
            watchers: repo["subscribers_count"]
                .as_u64()
                .unwrap_or_else(|| count("watchers_count")),
            license,
            language: text(&repo["language"]),
            pushed_at: repo["pushed_at"]
                .as_str()
                .and_then(|value| value.parse().ok()),
            latest_release,
        }
    }
}

/// A user's contribution calendar: one count per day, the same numbers as the
/// green squares on their profile (commits, issues, pull requests, reviews).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContributionCalendar {
    pub login: String,
    /// Display name, when the user has set one.
    pub name: Option<String>,
    /// Oldest first, one entry per day.
    pub days: Vec<(NaiveDate, u32)>,
}

impl ContributionCalendar {
    /// Reads the `data` of the `contributionCalendar` GraphQL query, which is
    /// what octocrab hands back. `None` when the user does not exist or the
    /// shape is unexpected.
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
            .map(str::to_owned);
        let weeks = user["contributionsCollection"]["contributionCalendar"]["weeks"].as_array()?;
        let mut days = Vec::new();
        for week in weeks {
            for day in week["contributionDays"].as_array()? {
                let date = NaiveDate::parse_from_str(day["date"].as_str()?, "%Y-%m-%d").ok()?;
                let count = u32::try_from(day["contributionCount"].as_u64()?).unwrap_or(u32::MAX);
                days.push((date, count));
            }
        }
        days.sort_by_key(|(date, _)| *date);
        days.dedup_by_key(|(date, _)| *date);
        Some(Self { login, name, days })
    }
}
