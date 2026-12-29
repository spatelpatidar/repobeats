use chrono::{DateTime, Utc};
use repobeats::card::{
    ACHIEVEMENT_IDS, AchievementRank, AchievementsData, AchievementsOptions, CardKind, CardOptions,
    METRICS_CARDS, achievement_rank, render_metrics_achievements, select_achievements,
};
use serde_json::json;

fn now() -> DateTime<Utc> {
    "2026-01-01T00:00:00Z".parse().unwrap()
}

fn data() -> AchievementsData {
    let answer = json!({"user": {
        "createdAt": "2020-01-01T00:00:00Z",
        "developer": {"totalCount": 60},
        "popular": {"nodes": [{"stargazerCount": 7}]},
        "sources": {"nodes": [
            {"forkCount": 2, "languages": {"nodes": [{"name": "Rust"}, {"name": "Go"}]}, "deployments": {"totalCount": 3}},
            {"forkCount": 5, "languages": {"nodes": [{"name": "Rust"}]}, "deployments": {"totalCount": 1}}
        ]},
        "followers": {"totalCount": 1}
    }});
    AchievementsData::from_graphql("octo<cat>", &answer).unwrap()
}

fn options(query: &str) -> AchievementsOptions {
    AchievementsOptions::from_query(query).unwrap()
}

#[test]
fn reads_the_profile_answer() {
    let data = data();
    assert_eq!(
        (data.languages, data.top_forks, data.deployments),
        (2, 5, 4)
    );
    assert_eq!(data.organizations, None);
    assert!(AchievementsData::from_graphql("x", &json!({"user": null})).is_none());
}

#[test]
fn ranks_at_the_thresholds() {
    let steps = [1.0, 20.0, 50.0, 100.0, 250.0];
    for (value, rank) in [
        (0.0, AchievementRank::X),
        (1.0, AchievementRank::C),
        (20.0, AchievementRank::B),
        (50.0, AchievementRank::A),
        (100.0, AchievementRank::S),
    ] {
        assert_eq!(achievement_rank(value, steps).0, rank, "{value}");
    }
}

#[test]
fn filters_sorts_and_leaves_out_what_could_not_be_read() {
    let all = select_achievements(&data(), &options("threshold=X"), now());
    assert!(
        all.iter()
            .all(|a| a.id != "worker" && ACHIEVEMENT_IDS.contains(&a.id))
    );
    assert_eq!(all[0].title, "Super developer");
    let some = select_achievements(&data(), &options("only=developer,polyglot&limit=1"), now());
    assert_eq!(some.len(), 1);
    let none = select_achievements(&data(), &options("ignored=developer&threshold=S"), now());
    assert!(none.is_empty());
}

#[test]
fn renders_both_layouts_and_escapes_text() {
    for query in ["", "display=compact&theme=dracula", "threshold=S"] {
        let svg =
            render_metrics_achievements(&data(), now(), CardOptions::default(), &options(query));
        assert!(
            svg.starts_with("<svg") && svg.ends_with("</svg>"),
            "{query}"
        );
        assert!(
            svg.contains("octo&lt;cat&gt;") && !svg.contains("#primary"),
            "{query}"
        );
    }
}

#[test]
fn wrong_options_are_refused() {
    for query in [
        "display=big",
        "threshold=Z",
        "only=nope",
        "limit=101",
        "theme=nope",
    ] {
        assert!(AchievementsOptions::from_query(query).is_err(), "{query}");
    }
}

#[test]
fn the_card_name_and_the_dropdown_list_agree() {
    let kind: CardKind = serde_json::from_value(json!("metrics_achievements")).unwrap();
    assert_eq!(kind, CardKind::MetricsAchievements);
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "achievements" && card.ready)
    );
}
