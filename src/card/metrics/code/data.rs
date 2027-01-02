//! From the events of a user to one snippet: the pushes worth asking about, the
//! commits of a push that are the user's, and a file of a commit.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::Serialize;
use serde_json::Value;

use super::{
    options::{MetricsCodeOptions, Visibility},
    safety::{looks_secret, skip_file},
};

/// Characters of a line of code that fit the card.
const WIDTH_CHARS: usize = 86;

#[derive(Clone, Debug, Serialize)]
pub struct MetricsCodeData {
    pub login: String,
    pub snippet: Option<MetricsCodeSnippet>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MetricsCodeSnippet {
    pub repo: String,
    pub sha: String,
    pub message: String,
    pub filename: String,
    pub language: Option<&'static str>,
    pub additions: u64,
    pub deletions: u64,
    pub at: DateTime<Utc>,
    pub lines: Vec<MetricsCodeLine>,
    /// The diff goes on after `lines`.
    pub truncated: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    Header,
    Added,
    Removed,
    Context,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MetricsCodeLine {
    pub kind: LineKind,
    pub text: String,
}

/// The same number all day for a user, so the card does not change on every run.
pub fn daily_seed(login: &str, day: NaiveDate) -> u64 {
    // FNV-1a
    format!("{}|{day}", login.to_ascii_lowercase())
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// A push that may hold a snippet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsCodePush {
    pub repo: String,
    before: String,
    head: String,
}

impl MetricsCodePush {
    /// A push event that passes the filters.
    pub fn read(event: &Value, options: &MetricsCodeOptions, now: DateTime<Utc>) -> Option<Self> {
        if event["type"] != "PushEvent" {
            return None;
        }
        if options.visibility == Visibility::Public && event["public"].as_bool() != Some(true) {
            return None;
        }
        let at: DateTime<Utc> = event["created_at"].as_str()?.parse().ok()?;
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
        let sha = |name: &str| {
            event["payload"][name]
                .as_str()
                .filter(|sha| !sha.is_empty() && sha.chars().all(|c| c.is_ascii_hexdigit()))
        };
        Some(Self {
            repo: repo.to_owned(),
            head: sha("head")?.to_owned(),
            before: sha("before").unwrap_or_default().to_owned(),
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

/// Whether the commit was written by the user and is not a merge.
fn is_own(commit: &Value, login: &str, options: &MetricsCodeOptions) -> bool {
    if commit["parents"]
        .as_array()
        .is_some_and(|list| list.len() > 1)
    {
        return false;
    }
    let text = |value: &Value| value.as_str().unwrap_or_default().to_ascii_lowercase();
    if text(&commit["author"]["login"]) == login.to_ascii_lowercase() {
        return true;
    }
    let author = &commit["commit"]["author"];
    let (name, email) = (text(&author["name"]), text(&author["email"]));
    options
        .authoring
        .iter()
        .any(|entry| *entry == name || *entry == email)
}

impl MetricsCodeSnippet {
    /// The commits of a comparison that may be shown.
    pub fn own_commits(compare: &Value, login: &str, options: &MetricsCodeOptions) -> Vec<String> {
        compare["commits"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|commit| is_own(commit, login, options))
            .filter_map(|commit| commit["sha"].as_str().map(str::to_owned))
            .collect()
    }

    /// A snippet of one file of `commit`, chosen by `seed`. A diff that fits in
    /// `lines` is preferred; else the start of a longer one.
    pub fn from_commit(
        commit: &Value,
        repo: &str,
        login: &str,
        options: &MetricsCodeOptions,
        seed: u64,
    ) -> Option<Self> {
        if !is_own(commit, login, options) {
            return None;
        }
        let message = commit["commit"]["message"].as_str().unwrap_or_default();
        if looks_secret(message) {
            return None;
        }
        let files: Vec<(&Value, &str, Option<&'static str>)> = commit["files"]
            .as_array()?
            .iter()
            .filter_map(|file| {
                let patch = file["patch"].as_str()?;
                let name = file["filename"].as_str()?;
                let language = language(name);
                let wanted = options.languages.is_empty()
                    || language.is_some_and(|language| {
                        options
                            .languages
                            .iter()
                            .any(|wanted| wanted.eq_ignore_ascii_case(language))
                    });
                (wanted
                    && !skip_file(name)
                    && !patch.lines().any(looks_secret)
                    && patch.lines().any(|line| line.starts_with('+')))
                .then_some((file, patch, language))
            })
            .collect();
        let fitting: Vec<_> = files
            .iter()
            .filter(|(_, patch, _)| patch.lines().count() <= options.lines as usize)
            .collect();
        let pool = if fitting.is_empty() {
            files.iter().collect()
        } else {
            fitting
        };
        if pool.is_empty() {
            return None;
        }
        let &(file, patch, language) = pool[(seed % pool.len() as u64) as usize];
        let (lines, truncated) = diff_lines(patch, options.lines as usize);
        Some(Self {
            repo: repo.to_owned(),
            sha: commit["sha"].as_str()?.chars().take(8).collect(),
            message: message.lines().next().unwrap_or_default().to_owned(),
            filename: file["filename"].as_str()?.to_owned(),
            language,
            additions: file["additions"].as_u64().unwrap_or_default(),
            deletions: file["deletions"].as_u64().unwrap_or_default(),
            at: commit["commit"]["author"]["date"].as_str()?.parse().ok()?,
            lines,
            truncated,
        })
    }
}

/// The first `limit` lines of a patch, without the indent they all share.
fn diff_lines(patch: &str, limit: usize) -> (Vec<MetricsCodeLine>, bool) {
    let all: Vec<&str> = patch
        .lines()
        .filter(|line| !line.starts_with('\\'))
        .collect();
    let shown: Vec<(LineKind, String)> = all
        .iter()
        .take(limit)
        .map(|line| {
            if let Some(after) = line.strip_prefix("@@") {
                // the range only, not the line of code GitHub puts after it
                let range = after.find("@@").map_or(*line, |end| &line[..end + 4]);
                return (LineKind::Header, range.to_owned());
            }
            let kind = match line.chars().next() {
                Some('+') => LineKind::Added,
                Some('-') => LineKind::Removed,
                _ => LineKind::Context,
            };
            (
                kind,
                line.get(1..).unwrap_or_default().replace('\t', "    "),
            )
        })
        .collect();
    let indent = shown
        .iter()
        .filter(|(kind, text)| *kind != LineKind::Header && !text.trim().is_empty())
        .map(|(_, text)| text.len() - text.trim_start_matches(' ').len())
        .min()
        .unwrap_or_default();
    let lines = shown
        .into_iter()
        .map(|(kind, text)| {
            let text = if kind == LineKind::Header {
                text
            } else {
                let sign = match kind {
                    LineKind::Added => '+',
                    LineKind::Removed => '-',
                    _ => ' ',
                };
                let code = text.get(indent..).unwrap_or_default();
                format!("{sign} {code}")
            };
            MetricsCodeLine {
                kind,
                text: if text.chars().count() > WIDTH_CHARS {
                    let cut: String = text.chars().take(WIDTH_CHARS - 1).collect();
                    format!("{cut}…")
                } else {
                    text
                },
            }
        })
        .collect();
    (lines, all.len() > limit)
}

/// The language of a file, from its extension.
pub(crate) fn language(path: &str) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    if name.eq_ignore_ascii_case("Dockerfile") {
        return Some("Dockerfile");
    }
    let extension = name.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match extension.as_str() {
        "rs" => "Rust",
        "py" => "Python",
        "js" | "mjs" | "cjs" | "jsx" => "JavaScript",
        "ts" | "tsx" => "TypeScript",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "go" => "Go",
        "c" | "h" => "C",
        "cpp" | "cc" | "hpp" => "C++",
        "cs" => "C#",
        "rb" => "Ruby",
        "php" => "PHP",
        "swift" => "Swift",
        "dart" => "Dart",
        "sh" | "bash" => "Shell",
        "sql" => "SQL",
        "html" => "HTML",
        "css" => "CSS",
        "scss" => "SCSS",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "md" => "Markdown",
        "yml" | "yaml" => "YAML",
        "toml" => "TOML",
        "json" => "JSON",
        _ => return None,
    })
}
