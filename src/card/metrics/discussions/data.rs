//! From GitHub's answers to the numbers of the card.

use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize)]
pub struct MetricsDiscussionsData {
    pub login: String,
    pub started: u64,
    pub comments: u64,
    pub answers: u64,
    pub discussion_upvotes: u64,
    pub comment_upvotes: u64,
    /// Most discussions first.
    pub categories: Vec<MetricsDiscussionCategory>,
    /// There is more than was read.
    pub truncated: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MetricsDiscussionCategory {
    /// The emoji and the name.
    pub name: String,
    pub discussions: u64,
}

/// Adds up the pages of discussions and comments.
#[derive(Debug, Default)]
pub struct MetricsDiscussionsTally {
    /// Leave out what is in private repositories.
    public_only: bool,
    data: MetricsDiscussionsData,
}

/// The emoji of `emojiHTML`, such as `<div><g-emoji ...>X</g-emoji></div>`. A
/// custom emoji is a picture and leaves nothing.
fn text_of(html: &str) -> String {
    let mut inside = false;
    html.chars()
        .filter(|&c| match c {
            '<' => {
                inside = true;
                false
            }
            '>' => {
                inside = false;
                false
            }
            _ => !inside,
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

impl MetricsDiscussionsTally {
    pub fn new(login: &str, public_only: bool) -> Self {
        Self {
            public_only,
            data: MetricsDiscussionsData {
                login: login.to_owned(),
                ..Default::default()
            },
        }
    }

    /// A repository GitHub does not call public counts as private.
    fn hidden(&self, repository: &Value) -> bool {
        self.public_only && repository["isPrivate"] != false
    }

    /// A page of `repositoryDiscussions.nodes`.
    pub fn discussions(&mut self, nodes: &[Value]) {
        for node in nodes {
            if node.is_null() || self.hidden(&node["repository"]) {
                continue;
            }
            self.data.started += 1;
            self.data.discussion_upvotes += node["upvoteCount"].as_u64().unwrap_or(0);
            let category = &node["category"];
            let name = format!(
                "{} {}",
                text_of(category["emojiHTML"].as_str().unwrap_or_default()),
                category["name"].as_str().unwrap_or_default()
            )
            .trim()
            .to_owned();
            if name.is_empty() {
                continue;
            }
            match self.data.categories.iter_mut().find(|c| c.name == name) {
                Some(found) => found.discussions += 1,
                None => self.data.categories.push(MetricsDiscussionCategory {
                    name,
                    discussions: 1,
                }),
            }
        }
    }

    /// A page of `repositoryDiscussionComments.nodes`.
    pub fn comments(&mut self, nodes: &[Value]) {
        for node in nodes {
            if node.is_null() || self.hidden(&node["discussion"]["repository"]) {
                continue;
            }
            self.data.comments += 1;
            self.data.answers += u64::from(node["isAnswer"] == true);
            self.data.comment_upvotes += node["upvoteCount"].as_u64().unwrap_or(0);
        }
    }

    /// `totals` are GitHub's own counts of discussions, comments and answers.
    /// They include private repositories, so they are only used when those
    /// may show.
    pub fn finish(mut self, totals: [u64; 3], truncated: bool) -> MetricsDiscussionsData {
        if !self.public_only {
            [self.data.started, self.data.comments, self.data.answers] = totals;
        }
        self.data.truncated = truncated;
        self.data
            .categories
            .sort_by(|a, b| (b.discussions.cmp(&a.discussions)).then_with(|| a.name.cmp(&b.name)));
        self.data
    }
}
