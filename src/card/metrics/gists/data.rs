//! From GitHub's answers to the numbers of the card.

use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize)]
pub struct MetricsGistsData {
    pub login: String,
    /// Every gist, forks of other people's gists included.
    pub gists: u64,
    /// The four counts below leave forks out.
    pub files: u64,
    pub comments: u64,
    pub stargazers: u64,
    pub forks: u64,
    /// There are more gists than were read.
    pub truncated: bool,
}

impl MetricsGistsData {
    pub fn new(login: &str) -> Self {
        Self {
            login: login.to_owned(),
            ..Default::default()
        }
    }

    /// A page of `gists.nodes`.
    pub fn add(&mut self, nodes: &[Value]) {
        for node in nodes {
            if node.is_null() || node["isFork"] == true {
                continue;
            }
            self.files += node["files"]
                .as_array()
                .map_or(0, |files| files.len() as u64);
            self.comments += node["comments"]["totalCount"].as_u64().unwrap_or(0);
            self.stargazers += node["stargazerCount"].as_u64().unwrap_or(0);
            self.forks += node["forks"]["totalCount"].as_u64().unwrap_or(0);
        }
    }
}
