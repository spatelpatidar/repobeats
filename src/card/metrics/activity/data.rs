//! From an event of `GET /users/{login}/events` to the lines the card draws.
//!
//! [`Candidate::read`] applies the filters. [`Candidate::request`] names what
//! else GitHub has to be asked, and [`Candidate::build`] writes the entry.

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use serde_json::Value;

use super::options::{MetricsActivityOptions, Visibility};

/// Commits listed under one push.
const COMMITS_SHOWN: usize = 3;

#[derive(Clone, Debug, Serialize)]
pub struct MetricsActivityData {
    pub login: String,
    pub events: Vec<MetricsActivityEvent>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Icon {
    Repository,
    Branch,
    Tag,
    ReviewComment,
    Comment,
    Wiki,
    PullRequest,
    IssueOpened,
    IssueClosed,
    IssueReopened,
    Fork,
    Public,
    Review,
    Push,
    Release,
    Star,
    Member,
}

/// A piece of a line; `strong` marks a repository, number or name.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Span {
    pub text: String,
    pub strong: bool,
}

pub type Line = Vec<Span>;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Detail {
    Line(Line),
    Commit { sha: String, message: String },
    Quote(String),
}

#[derive(Clone, Debug, Serialize)]
pub struct MetricsActivityEvent {
    /// The name `filter` knows it by.
    pub kind: &'static str,
    pub icon: Icon,
    pub at: DateTime<Utc>,
    pub headline: Line,
    pub details: Vec<Detail>,
}

fn plain(text: impl Into<String>) -> Span {
    Span {
        text: text.into(),
        strong: false,
    }
}

fn strong(text: impl Into<String>) -> Span {
    Span {
        text: text.into(),
        strong: true,
    }
}

fn string(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// Markdown and HTML reduced to one line of plain text.
fn flatten(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    // HTML comments, which bots and templates use to hide notes
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        rest = rest[start..]
            .find("-->")
            .map_or("", |end| &rest[start + end + 3..]);
    }
    out.push_str(rest);

    let mut bare = String::with_capacity(out.len());
    let mut chars = out.chars().peekable();
    while let Some(c) = chars.next() {
        // a tag such as <p> or </a>, but not "a < b"
        if c == '<'
            && chars
                .peek()
                .is_some_and(|next| next.is_ascii_alphabetic() || *next == '/')
        {
            for next in chars.by_ref() {
                if next == '>' {
                    break;
                }
            }
            bare.push(' ');
        } else {
            bare.push(c);
        }
    }
    bare.lines()
        .map(|line| {
            line.trim()
                .trim_start_matches(['#', '>'])
                .trim_start_matches("```")
        })
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['`', '*'], "")
}

fn plural(count: u64, word: &str) -> String {
    format!("{count} {word}{}", if count == 1 { "" } else { "s" })
}

/// An event that passed the filters.
#[derive(Clone, Copy, Debug)]
pub struct Candidate<'a> {
    kind: &'static str,
    repo: &'a str,
    at: DateTime<Utc>,
    payload: &'a Value,
}

impl<'a> Candidate<'a> {
    pub fn read(
        event: &'a Value,
        options: &MetricsActivityOptions,
        now: DateTime<Utc>,
    ) -> Option<Self> {
        let payload = &event["payload"];
        let action = string(&payload["action"]);
        let kind = match string(&event["type"]) {
            "PushEvent" => "push",
            "PullRequestEvent" if matches!(action, "opened" | "closed" | "merged" | "reopened") => {
                "pr"
            }
            "IssuesEvent" if matches!(action, "opened" | "closed" | "reopened") => "issue",
            "PullRequestReviewEvent" if matches!(action, "created" | "") => "review",
            "IssueCommentEvent" | "PullRequestReviewCommentEvent" | "CommitCommentEvent"
                if matches!(action, "created" | "") =>
            {
                "comment"
            }
            "ReleaseEvent" if action == "published" => "release",
            "CreateEvent" => "ref/create",
            "DeleteEvent" => "ref/delete",
            "ForkEvent" => "fork",
            "WatchEvent" => "star",
            "GollumEvent" => "wiki",
            "MemberEvent" if action == "added" => "member",
            "PublicEvent" => "public",
            _ => return None,
        };
        if !options.filter.is_empty() && !options.filter.iter().any(|wanted| wanted == kind) {
            return None;
        }
        if options.visibility == Visibility::Public && event["public"].as_bool() != Some(true) {
            return None;
        }
        let at: DateTime<Utc> = string(&event["created_at"]).parse().ok()?;
        if options.days > 0 && at < now - Duration::days(i64::from(options.days)) {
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
        Some(Self {
            kind,
            repo,
            at,
            payload,
        })
    }

    /// The REST route with what the event itself no longer says.
    pub fn request(&self) -> Option<String> {
        let repo = self.repo;
        if self.kind == "push" {
            let (before, head) = (
                string(&self.payload["before"]),
                string(&self.payload["head"]),
            );
            let is_sha = |sha: &str| !sha.is_empty() && sha.chars().all(|c| c.is_ascii_hexdigit());
            if !is_sha(head) {
                return None;
            }
            // a new branch has no commit before it
            return Some(if is_sha(before) && before.chars().any(|c| c != '0') {
                format!("/repos/{repo}/compare/{before}...{head}")
            } else {
                format!("/repos/{repo}/commits/{head}")
            });
        }
        let number = self.payload["pull_request"]["number"].as_u64()?;
        matches!(self.kind, "pr" | "review" | "comment")
            .then(|| format!("/repos/{repo}/pulls/{number}"))
    }

    /// The entry to draw, or `None` when it is about an ignored user. `extra` is
    /// the answer to [`Self::request`]; without it the entry says less.
    pub fn build(
        &self,
        extra: Option<&Value>,
        options: &MetricsActivityOptions,
    ) -> Option<MetricsActivityEvent> {
        let payload = self.payload;
        let ignored = |user: &str| {
            !user.is_empty()
                && options
                    .ignored
                    .iter()
                    .any(|entry| entry.eq_ignore_ascii_case(user))
        };
        let repo = || strong(self.repo);
        // the pull request as asked for, else what little the event has
        let pull = extra.unwrap_or(&payload["pull_request"]);
        let numbered = |item: &Value, number: u64| {
            let title = flatten(string(&item["title"]));
            strong(if title.is_empty() {
                format!("#{number}")
            } else {
                format!("#{number} {title}")
            })
        };
        let by = |item: &Value| {
            let user = string(&item["user"]["login"]);
            let mut line = Vec::new();
            if !user.is_empty() {
                line.push(plain(format!("opened by {user} ")));
            }
            line.extend([plain("in "), repo()]);
            line
        };

        let mut details = Vec::new();
        let (icon, headline) = match self.kind {
            "push" => {
                let (icon, headline) = self.push(extra, &mut details, options)?;
                (icon, headline)
            }
            "pr" => {
                if ignored(string(&pull["user"]["login"])) {
                    return None;
                }
                let number = payload["number"]
                    .as_u64()
                    .or_else(|| pull["number"].as_u64())?;
                let merged = payload["action"] == "merged"
                    || (payload["action"] == "closed" && pull["merged"] == true);
                let verb = match string(&payload["action"]) {
                    _ if merged => "Merged ",
                    "opened" => "Opened ",
                    "reopened" => "Reopened ",
                    _ => "Closed ",
                };
                let mut title = numbered(pull, number);
                if pull["title"].as_str().is_none() {
                    title = strong(format!("pull request #{number}"));
                }
                details.push(Detail::Line(by(pull)));
                if let Some(files) = pull["changed_files"].as_u64() {
                    details.push(Detail::Line(vec![plain(format!(
                        "{} changed ++{} --{}",
                        plural(files, "file"),
                        pull["additions"].as_u64().unwrap_or_default(),
                        pull["deletions"].as_u64().unwrap_or_default(),
                    ))]));
                }
                (Icon::PullRequest, vec![plain(verb), title])
            }
            "issue" => {
                let issue = &payload["issue"];
                if ignored(string(&issue["user"]["login"])) {
                    return None;
                }
                let (icon, verb) = match string(&payload["action"]) {
                    "opened" => (Icon::IssueOpened, "Opened "),
                    "reopened" => (Icon::IssueReopened, "Reopened "),
                    _ => (Icon::IssueClosed, "Closed "),
                };
                details.push(Detail::Line(by(issue)));
                (
                    icon,
                    vec![plain(verb), numbered(issue, issue["number"].as_u64()?)],
                )
            }
            "review" => {
                if ignored(string(&pull["user"]["login"])) {
                    return None;
                }
                details.push(Detail::Line(by(pull)));
                let title = numbered(pull, pull["number"].as_u64()?);
                (Icon::Review, vec![plain("Reviewed "), title])
            }
            "comment" => {
                let comment = &payload["comment"];
                let (icon, subject, item) = if let Some(commit) = comment["commit_id"]
                    .as_str()
                    .filter(|_| payload["pull_request"].is_null())
                {
                    let short: String = commit.chars().take(7).collect();
                    (Icon::Comment, strong(format!("commit {short}")), comment)
                } else if payload["issue"].is_object() {
                    let issue = &payload["issue"];
                    let icon = if issue["pull_request"].is_object() {
                        Icon::ReviewComment
                    } else {
                        Icon::Comment
                    };
                    (icon, numbered(issue, issue["number"].as_u64()?), issue)
                } else {
                    let title = numbered(pull, pull["number"].as_u64()?);
                    (Icon::ReviewComment, title, pull)
                };
                let user = string(&item["user"]["login"]);
                if ignored(user) {
                    return None;
                }
                details.push(Detail::Line(vec![plain("in "), repo()]));
                let body = flatten(string(&comment["body"]));
                if !body.is_empty() {
                    details.push(Detail::Quote(body));
                }
                (icon, vec![plain("Commented on "), subject])
            }
            "release" => {
                let release = &payload["release"];
                let name = Some(string(&release["name"]))
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| string(&release["tag_name"]));
                let verb = if release["draft"] == true {
                    "Drafted release "
                } else if release["prerelease"] == true {
                    "Pre-released "
                } else {
                    "Released "
                };
                (
                    Icon::Release,
                    vec![plain(verb), strong(flatten(name)), plain(" of "), repo()],
                )
            }
            "ref/create" | "ref/delete" => {
                let verb = if self.kind == "ref/create" {
                    "Created new "
                } else {
                    "Deleted "
                };
                let kind = string(&payload["ref_type"]);
                let icon = match kind {
                    "repository" => Icon::Repository,
                    "branch" => Icon::Branch,
                    _ => Icon::Tag,
                };
                let mut line = vec![plain(format!("{verb}{kind} "))];
                if kind != "repository" {
                    line.extend([strong(string(&payload["ref"])), plain(" in ")]);
                }
                line.push(repo());
                (icon, line)
            }
            "fork" => {
                let mut line = vec![plain("Forked "), repo()];
                if let Some(fork) = payload["forkee"]["full_name"].as_str() {
                    line.extend([plain(" to "), strong(fork)]);
                }
                (Icon::Fork, line)
            }
            "star" => (Icon::Star, vec![plain("Starred "), repo()]),
            "public" => (Icon::Public, vec![plain("Made "), repo(), plain(" public")]),
            "member" => {
                let user = string(&payload["member"]["login"]);
                if ignored(user) {
                    return None;
                }
                (
                    Icon::Member,
                    vec![
                        plain("Added "),
                        strong(user),
                        plain(" as collaborator in "),
                        repo(),
                    ],
                )
            }
            "wiki" => {
                let pages = payload["pages"].as_array()?;
                for page in pages.iter().take(COMMITS_SHOWN) {
                    details.push(Detail::Line(vec![plain(flatten(string(&page["title"])))]));
                }
                (
                    Icon::Wiki,
                    vec![
                        plain(format!(
                            "Updated {} in ",
                            plural(pages.len() as u64, "wiki page")
                        )),
                        repo(),
                    ],
                )
            }
            _ => return None,
        };
        Some(MetricsActivityEvent {
            kind: self.kind,
            icon,
            at: self.at,
            headline,
            details,
        })
    }

    /// A push and its newest commits. `None` when every commit is by an ignored
    /// author.
    fn push(
        &self,
        extra: Option<&Value>,
        details: &mut Vec<Detail>,
        options: &MetricsActivityOptions,
    ) -> Option<(Icon, Line)> {
        let branch = string(&self.payload["ref"])
            .strip_prefix("refs/heads/")
            .filter(|branch| !branch.is_empty());
        if let Some(branch) = branch {
            details.push(Detail::Line(vec![plain("on branch "), strong(branch)]));
        }

        // oldest first from a comparison; a single commit for a new branch
        let commits: Vec<&Value> = match extra {
            Some(answer) => match answer["commits"].as_array() {
                Some(commits) => commits.iter().collect(),
                None => answer["sha"]
                    .is_string()
                    .then_some(answer)
                    .into_iter()
                    .collect(),
            },
            None => Vec::new(),
        };
        let total = extra.and_then(|answer| answer["total_commits"].as_u64());
        let kept: Vec<&&Value> = commits
            .iter()
            .rev()
            .filter(|commit| {
                ![
                    &commit["author"]["login"],
                    &commit["commit"]["author"]["email"],
                ]
                .iter()
                .any(|who| {
                    options
                        .ignored
                        .iter()
                        .any(|entry| entry.eq_ignore_ascii_case(string(who)))
                })
            })
            .collect();
        if !commits.is_empty() && kept.is_empty() {
            return None;
        }
        let merge = kept.first().is_some_and(|commit| {
            string(&commit["commit"]["message"]).starts_with("Merge branch ")
        });
        for commit in kept.iter().take(if merge { 1 } else { COMMITS_SHOWN }) {
            details.push(Detail::Commit {
                sha: string(&commit["sha"]).chars().take(7).collect(),
                message: string(&commit["commit"]["message"])
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
            });
        }
        let what = total.map_or_else(
            || "Pushed".to_owned(),
            |total| format!("Pushed {}", plural(total, "commit")),
        );
        Some((
            Icon::Push,
            vec![plain(format!("{what} in ")), strong(self.repo)],
        ))
    }
}
