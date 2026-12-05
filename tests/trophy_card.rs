use chrono::{DateTime, Utc};
use repobeats::card::{
    CardOptions, TROPHY_THEMES, TrophyData, TrophyOptions, TrophyRank, render_trophy,
    select_trophies,
};
use serde_json::json;

fn now() -> DateTime<Utc> {
    "2026-12-01T00:00:00Z".parse().unwrap()
}

fn data(created: &str, score: u64) -> TrophyData {
    let count = json!({ "totalCount": score });
    TrophyData::from_graphql(&json!({ "user": {
        "createdAt": created,
        "contributionsCollection": {
            "totalCommitContributions": score,
            "restrictedContributionsCount": 0,
            "totalPullRequestReviewContributions": score,
        },
        "organizations": count, "followers": count, "openIssues": count,
        "closedIssues": count, "pullRequests": count,
        "repositories": { "totalCount": score, "nodes": [{
            "stargazerCount": score,
            "createdAt": created,
            "languages": { "nodes": [{ "name": "Rust" }, { "name": "HTML" }] },
        }] },
    } }))
    .unwrap()
}

fn titles(data: &TrophyData, query: &str) -> Vec<&'static str> {
    let options = TrophyOptions::from_query(query).unwrap();
    select_trophies(&data.stats(now()), &options)
        .iter()
        .map(|trophy| trophy.title)
        .collect()
}

fn draw(data: &TrophyData, query: &str, animate: bool) -> String {
    let card = CardOptions {
        animate,
        ..CardOptions::default()
    };
    render_trophy(
        data,
        now(),
        card,
        &TrophyOptions::from_query(query).unwrap(),
    )
}

#[test]
fn a_missing_user_is_not_data() {
    assert!(TrophyData::from_graphql(&json!({ "user": null })).is_none());
}

#[test]
fn the_age_counts_from_the_oldest_date() {
    let mut data = data("2020-06-01T00:00:00Z", 5);
    assert_eq!(data.stats(now()).created_year, 2020);
    data.repositories[0].created_at = "2007-01-01T00:00:00Z".parse().unwrap();
    let stats = data.stats(now());
    assert_eq!(stats.created_year, 2007);
    assert_eq!(stats.account_years, 19);
    assert_eq!(stats.languages, 2);
}

#[test]
fn secret_trophies_appear_only_once_earned() {
    let new = titles(&data("2025-01-01T00:00:00Z", 0), "");
    assert_eq!(new.len(), 8);
    assert!(!new.contains(&"OGUser"));

    let old = data("2007-01-01T00:00:00Z", 5000);
    let all = titles(&old, "");
    for title in [
        "AllSuperRank",
        "LongTimeUser",
        "AncientUser",
        "OGUser",
        "Organizations",
    ] {
        assert!(all.contains(&title), "{title}");
    }
    assert!(!all.contains(&"Joined2020"));
    let options = TrophyOptions::default();
    let ranks: Vec<_> = select_trophies(&old.stats(now()), &options)
        .iter()
        .map(|trophy| trophy.rank)
        .collect();
    assert!(ranks.is_sorted());
    assert_eq!(ranks[0], TrophyRank::Secret);
}

#[test]
fn titles_and_ranks_filter() {
    let data = data("2025-01-01T00:00:00Z", 5);
    assert_eq!(
        titles(&data, "title=Star,Followers"),
        ["Stars", "Followers"]
    );
    assert_eq!(
        titles(&data, "title=PR&title=Repo"),
        ["PullRequest", "Repositories"]
    );
    assert!(!titles(&data, "title=-Stars,-Commits").contains(&"Stars"));
    assert_eq!(titles(&data, "rank=B"), ["Issues", "Reviews", "Experience"]);
    assert_eq!(titles(&data, "rank=-C,-B"), ["Organizations"]);
}

#[test]
fn the_grid_follows_column_row_and_margins() {
    let data = data("2025-01-01T00:00:00Z", 5);
    let size = |query: &str| {
        let svg = draw(&data, query, false);
        let start = svg.find("viewBox=\"").unwrap() + 9;
        svg[start..].split('"').next().unwrap().to_owned()
    };
    // Five points each earns the secret Organizations trophy too: nine.
    assert_eq!(size(""), "0 0 880 220");
    assert_eq!(size("column=3"), "0 0 330 330");
    assert_eq!(size("column=3&row=2&margin-w=10&margin-h=5"), "0 0 350 225");
    assert_eq!(size("column=-1"), "0 0 990 110");
    assert_eq!(size("column=-1&title=Nothing"), "0 0 0 0");
    assert_eq!(
        draw(&data, "column=3&row=1", false)
            .matches("RankAnimation")
            .count(),
        0
    );
    assert_eq!(
        draw(&data, "column=3&row=1", false)
            .matches("-rank-progress")
            .count(),
        3
    );
}

#[test]
fn themes_frame_background_and_animation() {
    let data = data("2025-01-01T00:00:00Z", 5);
    for theme in TROPHY_THEMES {
        let svg = draw(&data, &format!("theme={}", theme.id), true);
        assert!(svg.contains(theme.background), "{}", theme.id);
    }
    let plain = draw(&data, "no-bg=true&no-frame=true", false);
    assert!(plain.contains(r#"stroke-opacity="0" fill-opacity="0""#));
    assert!(!plain.contains("@keyframes"));
    assert!(draw(&data, "", true).contains("@keyframes StarsRankAnimation"));
}

#[test]
fn wrong_values_are_errors() {
    for query in [
        "theme=nope",
        "column=0",
        "column=-2",
        "row=0",
        "row=101",
        "margin-w=-1",
        "margin-h=x",
        "no-bg=maybe",
    ] {
        assert!(TrophyOptions::from_query(query).is_err(), "{query}");
    }
}
