//! Draws the trophy card from made-up data, without a token:
//! `cargo run --example trophy_preview -- "theme=onedark&column=4" > out.svg`

use chrono::Utc;
use repobeats::card::{CardOptions, TrophyData, TrophyOptions, render_trophy};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let query = std::env::args().nth(1).unwrap_or_default();
    let options = TrophyOptions::from_query(&query)?;
    let count = |number: u32| json!({ "totalCount": number });
    let data = TrophyData::from_graphql(&json!({ "user": {
        "createdAt": "2016-04-02T00:00:00Z",
        "contributionsCollection": {
            "totalCommitContributions": 1240,
            "restrictedContributionsCount": 85,
            "totalPullRequestReviewContributions": 24,
        },
        "organizations": count(4), "followers": count(130), "openIssues": count(12),
        "closedIssues": count(48), "pullRequests": count(215),
        "repositories": { "totalCount": 33, "nodes": [{
            "stargazerCount": 260,
            "createdAt": "2016-05-01T00:00:00Z",
            "languages": { "nodes": [{ "name": "Rust" }, { "name": "TypeScript" }] },
        }] },
    } }))
    .ok_or("the sample data does not parse")?;
    println!(
        "{}",
        render_trophy(&data, Utc::now(), CardOptions::default(), &options)
    );
    Ok(())
}
