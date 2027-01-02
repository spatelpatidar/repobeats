//! From the events of a user to their habits: which pushes count, what the
//! patches of their commits say and when they push.

use std::collections::{BTreeMap, HashSet};

use chrono::{DateTime, Datelike, Duration, Timelike, Utc};
use serde::Serialize;
use serde_json::Value;

use super::options::{MetricsHabitsOptions, Visibility};
use crate::card::metrics::code::{language, skip_file};

#[derive(Clone, Debug, Default, Serialize)]
pub struct MetricsHabitsData {
    pub login: String,
    pub days: u32,
    pub utc_offset: i32,
    /// Pushes of the last `days`.
    pub pushes: u64,
    /// Commits whose changes were read.
    pub commits: u64,
    /// `spaces` or `tabs`.
    pub indent: Option<&'static str>,
    /// Characters per added line.
    pub line_length: Option<f64>,
    /// Pushes by hour of day.
    pub hours: [u64; 24],
    /// Pushes by day of week, Sunday first.
    pub weekdays: [u64; 7],
    /// Largest share first.
    pub languages: Vec<MetricsHabitsLanguage>,
    /// There were more commits than were read.
    pub truncated: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricsHabitsLanguage {
    pub name: &'static str,
    /// Of the code added, from 0 to 1.
    pub share: f64,
}

/// The index of the largest count, the first of equals; `None` when all are 0.
fn busiest(counts: &[u64]) -> Option<usize> {
    let max = *counts.iter().max()?;
    (max > 0).then(|| counts.iter().position(|count| *count == max))?
}

impl MetricsHabitsData {
    /// The hour most pushes happen in.
    pub fn hour(&self) -> Option<usize> {
        busiest(&self.hours)
    }

    /// The day most pushes happen on.
    pub fn weekday(&self) -> Option<&'static str> {
        const DAYS: [&str; 7] = [
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
        ];
        busiest(&self.weekdays).map(|day| DAYS[day])
    }
}

/// A push of the user.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsHabitsPush {
    pub repo: String,
    before: String,
    head: String,
    at: DateTime<Utc>,
}

impl MetricsHabitsPush {
    /// A push event that passes the filters.
    pub fn read(
        event: &Value,
        login: &str,
        options: &MetricsHabitsOptions,
        now: DateTime<Utc>,
    ) -> Option<Self> {
        if event["type"] != "PushEvent" {
            return None;
        }
        if options.visibility == Visibility::Public && event["public"].as_bool() != Some(true) {
            return None;
        }
        if !event["actor"]["login"]
            .as_str()?
            .eq_ignore_ascii_case(login)
        {
            return None;
        }
        let at: DateTime<Utc> = event["created_at"].as_str()?.parse().ok()?;
        if at < now - Duration::days(i64::from(options.days)) {
            return None;
        }
        let repo = event["repo"]["name"].as_str()?;
        let full = repo.to_ascii_lowercase();
        let name = full.rsplit('/').next().unwrap_or(&full);
        if options
            .skipped
            .iter()
            .any(|skip| *skip == full || skip == name)
        {
            return None;
        }
        let sha = |name: &str| {
            event["payload"][name]
                .as_str()
                .filter(|sha| !sha.is_empty() && sha.chars().all(|c| c.is_ascii_hexdigit()))
        };
        Some(Self {
            repo: repo.to_owned(),
            head: sha("head")?.to_owned(),
            before: sha("before").unwrap_or_default().to_owned(),
            at,
        })
    }

    /// The route listing the commits of the push; `None` for a new branch, whose
    /// only known commit is [`Self::head`].
    pub fn compare_route(&self) -> Option<String> {
        self.before.chars().any(|c| c != '0').then(|| {
            format!(
                "/repos/{}/compare/{}...{}",
                self.repo, self.before, self.head
            )
        })
    }

    pub fn head(&self) -> &str {
        &self.head
    }

    pub fn commit_route(&self, sha: &str) -> String {
        format!("/repos/{}/commits/{sha}", self.repo)
    }
}

/// Reads commits and adds them up.
#[derive(Debug)]
pub struct MetricsHabitsTally<'a> {
    login: &'a str,
    options: &'a MetricsHabitsOptions,
    data: MetricsHabitsData,
    /// A commit pushed to two branches counts once.
    seen: HashSet<String>,
    /// Files indented with spaces and with tabs.
    spaces: u64,
    tabs: u64,
    lines: u64,
    characters: u64,
    /// Bytes added per language.
    languages: BTreeMap<&'static str, u64>,
}

impl<'a> MetricsHabitsTally<'a> {
    pub fn new(login: &'a str, options: &'a MetricsHabitsOptions) -> Self {
        Self {
            login,
            options,
            data: MetricsHabitsData {
                login: login.to_owned(),
                days: options.days,
                utc_offset: options.utc_offset,
                ..Default::default()
            },
            seen: HashSet::new(),
            spaces: 0,
            tabs: 0,
            lines: 0,
            characters: 0,
            languages: BTreeMap::new(),
        }
    }

    /// Counts the time of a push.
    pub fn push(&mut self, push: &MetricsHabitsPush) {
        let at = push.at + Duration::hours(i64::from(self.options.utc_offset));
        self.data.pushes += 1;
        self.data.hours[at.hour() as usize] += 1;
        self.data.weekdays[at.weekday().num_days_from_sunday() as usize] += 1;
    }

    /// Whether the commit was written by the user, is not a merge and was not
    /// read before.
    pub fn wants(&self, commit: &Value) -> bool {
        if commit["parents"]
            .as_array()
            .is_some_and(|list| list.len() > 1)
        {
            return false;
        }
        if commit["sha"]
            .as_str()
            .is_none_or(|sha| self.seen.contains(sha))
        {
            return false;
        }
        let text = |value: &Value| value.as_str().unwrap_or_default().to_ascii_lowercase();
        if text(&commit["author"]["login"]) == self.login.to_ascii_lowercase() {
            return true;
        }
        let author = &commit["commit"]["author"];
        let (name, email) = (text(&author["name"]), text(&author["email"]));
        self.options
            .authoring
            .iter()
            .any(|entry| *entry == name || *entry == email)
    }

    /// Counts a commit, without its files.
    pub fn commit(&mut self, commit: &Value) {
        if let Some(sha) = commit["sha"].as_str()
            && self.seen.insert(sha.to_owned())
        {
            self.data.commits += 1;
        }
    }

    /// The `files` of a commit or a comparison.
    pub fn files(&mut self, files: &Value) {
        for file in files.as_array().into_iter().flatten() {
            let (Some(name), Some(patch)) = (file["filename"].as_str(), file["patch"].as_str())
            else {
                continue;
            };
            if skip_file(name) {
                continue;
            }
            // linguist counts code and markup, not data or prose
            let language = language(name).filter(|language| {
                !matches!(*language, "Markdown" | "JSON" | "YAML" | "TOML" | "SQL")
            });
            let (mut spaces, mut tabs) = (0, 0);
            for line in patch.lines().filter_map(|line| line.strip_prefix('+')) {
                self.lines += 1;
                self.characters += line.chars().count() as u64;
                if let Some(language) = language {
                    *self.languages.entry(language).or_default() += line.len() as u64;
                }
                spaces += u64::from(line.starts_with("  "));
                tabs += u64::from(line.starts_with('\t'));
            }
            if spaces > tabs {
                self.spaces += 1;
            } else if tabs > spaces {
                self.tabs += 1;
            }
        }
    }

    /// Marks that commits were left unread.
    pub fn truncated(&mut self) {
        self.data.truncated = true;
    }

    pub fn finish(mut self) -> MetricsHabitsData {
        self.data.indent = match self.spaces.cmp(&self.tabs) {
            std::cmp::Ordering::Greater => Some("spaces"),
            std::cmp::Ordering::Less => Some("tabs"),
            std::cmp::Ordering::Equal => None,
        };
        self.data.line_length =
            (self.characters > 0).then(|| self.characters as f64 / self.lines as f64);
        let total: u64 = self.languages.values().sum();
        if total > 0 {
            self.data.languages = self
                .languages
                .into_iter()
                .filter(|(_, bytes)| *bytes > 0)
                .map(|(name, bytes)| MetricsHabitsLanguage {
                    name,
                    share: bytes as f64 / total as f64,
                })
                .collect();
            self.data
                .languages
                .sort_by(|a, b| b.share.total_cmp(&a.share));
        }
        self.data
    }
}
