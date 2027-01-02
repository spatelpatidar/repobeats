use chrono::{TimeZone, Utc};
use repobeats::card::{
    CardOptions, METRICS_CARDS, MetricsHabitsData, MetricsHabitsOptions, MetricsHabitsPush,
    MetricsHabitsTally, render_metrics_habits,
};
use serde_json::{Value, json};

fn options(query: &str) -> MetricsHabitsOptions {
    MetricsHabitsOptions::from_query(query).unwrap()
}

fn push(repo: &str, actor: &str, public: bool, at: &str) -> Value {
    json!({"type": "PushEvent", "public": public, "actor": {"login": actor},
        "created_at": at, "repo": {"name": repo},
        "payload": {"head": "ab12", "before": "cd34"}})
}

fn read(event: &Value, query: &str) -> Option<MetricsHabitsPush> {
    let now = Utc.with_ymd_and_hms(2027, 1, 10, 0, 0, 0).unwrap();
    MetricsHabitsPush::read(event, "octo", &options(query), now)
}

fn commit(sha: &str, login: &str, parents: usize) -> Value {
    json!({"sha": sha, "author": {"login": login}, "parents": vec![json!({}); parents],
        "commit": {"author": {"name": "Someone", "email": "s@example.com"}}})
}

/// Two pushes on Friday the 8th, at 23:00 UTC, and one commit with three files.
fn data(query: &str) -> MetricsHabitsData {
    let options = options(query);
    let mut tally = MetricsHabitsTally::new("octo", &options);
    for _ in 0..2 {
        let event = push("octo/app", "Octo", true, "2027-01-08T23:10:00Z");
        tally.push(&read(&event, query).unwrap());
    }
    let first = commit("a1", "octo", 1);
    assert!(tally.wants(&first));
    tally.commit(&first);
    assert!(!tally.wants(&first), "a commit counts once");
    tally.files(&json!([
        {"filename": "src/a.rs", "patch": "@@ -1 +1 @@\n+fn a() {\n+    b();\n+}\n-\told"},
        {"filename": "data.json", "patch": "+{\n+  \"a\": 1\n+}"},
        {"filename": "Cargo.lock", "patch": "+\tname"},
    ]));
    tally.finish()
}

#[test]
fn reads_only_the_users_public_pushes() {
    let at = "2027-01-08T12:00:00Z";
    assert!(read(&push("octo/app", "octo", true, at), "").is_some());
    assert!(read(&push("octo/app", "ada", true, at), "").is_none());
    assert!(read(&push("octo/app", "octo", false, at), "").is_none());
    assert!(read(&push("octo/app", "octo", false, at), "visibility=all").is_some());
    assert!(read(&push("octo/app", "octo", true, at), "skipped=app").is_none());
    assert!(read(&push("octo/app", "octo", true, "2026-12-01T00:00:00Z"), "").is_none());
}

#[test]
fn leaves_out_merges_and_commits_of_others() {
    let options = options("");
    let tally = MetricsHabitsTally::new("octo", &options);
    assert!(!tally.wants(&commit("b", "octo", 2)));
    assert!(!tally.wants(&commit("c", "ada", 1)));
}

#[test]
fn works_out_the_facts() {
    let data = data("");
    assert_eq!((data.pushes, data.commits), (2, 1));
    assert_eq!(data.indent, Some("spaces"));
    assert_eq!((data.hour(), data.weekday()), (Some(23), Some("Friday")));
    // lock files are skipped, JSON is no language
    let languages: Vec<_> = data.languages.iter().map(|l| (l.name, l.share)).collect();
    assert_eq!(languages, [("Rust", 1.0)]);
}

#[test]
fn an_offset_moves_the_hour_and_the_day() {
    let data = data("utc_offset=2");
    assert_eq!((data.hour(), data.weekday()), (Some(1), Some("Saturday")));
}

#[test]
fn draws_facts_and_charts() {
    let draw =
        |query: &str| render_metrics_habits(&data(query), CardOptions::default(), &options(query));
    let svg = draw("");
    assert!(svg.contains("computed from last 1 commit)"));
    assert!(svg.contains("Mostly pushes code around 23:00"));
    assert!(!svg.contains("per hour of day"));
    let charts = draw("charts=true&facts=false");
    assert!(charts.contains("per hour of day") && charts.contains("Language activity"));
    assert!(!charts.contains("Mostly active"));
    assert!(charts.contains(">00</text>"));
    assert!(!draw("charts=true&trim=true").contains(">00</text>"));
    assert!(!draw("charts=true&languages_threshold=100%").contains(">Rust<"));
}

#[test]
fn refuses_wrong_options_and_is_ready() {
    for wrong in [
        "days=31",
        "from=0",
        "utc_offset=15",
        "languages_limit=9",
        "languages_threshold=x",
        "visibility=secret",
    ] {
        assert!(MetricsHabitsOptions::from_query(wrong).is_err(), "{wrong}");
    }
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "habits" && card.ready)
    );
}
