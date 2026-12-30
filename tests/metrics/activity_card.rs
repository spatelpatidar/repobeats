use chrono::{DateTime, Utc};
use repobeats::card::{
    CardKind, CardOptions, METRICS_CARDS, MetricsActivityCandidate as Candidate,
    MetricsActivityData, MetricsActivityEvent, MetricsActivityOptions, render_metrics_activity,
};
use serde_json::{Value, json};

fn now() -> DateTime<Utc> {
    "2026-01-10T00:00:00Z".parse().unwrap()
}

fn event(kind: &str, payload: Value) -> Value {
    json!({
        "type": kind,
        "public": true,
        "repo": {"name": "octo/demo"},
        "created_at": "2026-01-09T12:00:00Z",
        "payload": payload,
    })
}

fn push() -> Value {
    event(
        "PushEvent",
        json!({"ref": "refs/heads/main", "before": "aaa111", "head": "bbb222"}),
    )
}

fn options(query: &str) -> MetricsActivityOptions {
    MetricsActivityOptions::from_query(query).unwrap()
}

fn build(raw: &Value, extra: Option<&Value>, query: &str) -> Option<MetricsActivityEvent> {
    let options = options(query);
    Candidate::read(raw, &options, now())?.build(extra, &options)
}

fn words(event: &MetricsActivityEvent) -> String {
    event
        .headline
        .iter()
        .map(|span| span.text.as_str())
        .collect()
}

fn commit(sha: &str, message: &str, login: &str) -> Value {
    json!({"sha": sha, "commit": {"message": message}, "author": {"login": login}})
}

#[test]
fn asks_for_what_a_push_no_longer_says() {
    let options = options("");
    let raw = push();
    let candidate = Candidate::read(&raw, &options, now()).unwrap();
    assert_eq!(
        candidate.request().as_deref(),
        Some("/repos/octo/demo/compare/aaa111...bbb222")
    );
    let new_branch = event("PushEvent", json!({"before": "0000000", "head": "bbb222"}));
    let candidate = Candidate::read(&new_branch, &options, now()).unwrap();
    assert_eq!(
        candidate.request().as_deref(),
        Some("/repos/octo/demo/commits/bbb222")
    );

    let extra = json!({"total_commits": 2, "commits": [
        commit("1111111aaa", "first\n\nbody", "octo"),
        commit("2222222bbb", "second", "octo"),
    ]});
    let entry = build(&raw, Some(&extra), "").unwrap();
    assert_eq!(words(&entry), "Pushed 2 commits in octo/demo");
    assert_eq!(entry.details.len(), 3);
    assert_eq!(
        words(&build(&raw, None, "").unwrap()),
        "Pushed in octo/demo"
    );
}

#[test]
fn leaves_out_ignored_users() {
    let extra = json!({"total_commits": 1, "commits": [commit("1", "bump", "bot")]});
    assert!(build(&push(), Some(&extra), "ignored=BOT").is_none());

    let raw = event(
        "IssuesEvent",
        json!({"action": "opened", "issue": {
        "number": 4, "title": "Broken", "user": {"login": "bot"}}}),
    );
    assert!(build(&raw, None, "ignored=bot").is_none());
    assert_eq!(words(&build(&raw, None, "").unwrap()), "Opened #4 Broken");
}

#[test]
fn names_a_merged_pull_request() {
    let raw = event(
        "PullRequestEvent",
        json!({"action": "closed", "number": 7, "pull_request": {"number": 7}}),
    );
    let extra = json!({"title": "Add card", "merged": true, "user": {"login": "octo"},
        "changed_files": 1, "additions": 5, "deletions": 2});
    assert_eq!(
        words(&build(&raw, Some(&extra), "").unwrap()),
        "Merged #7 Add card"
    );
    assert_eq!(
        words(&build(&raw, None, "").unwrap()),
        "Closed pull request #7"
    );
}

#[test]
fn filters_by_type_age_repository_and_visibility() {
    let raw = push();
    for query in ["filter=issue,pr", "skipped=demo", "skipped=OCTO/Demo"] {
        assert!(build(&raw, None, query).is_none(), "{query}");
    }
    assert!(build(&raw, None, "filter=all").is_some());

    let mut private = push();
    private["public"] = false.into();
    assert!(build(&private, None, "").is_none());
    assert!(build(&private, None, "visibility=all").is_some());

    let mut old = push();
    old["created_at"] = "2025-11-01T00:00:00Z".into();
    assert!(build(&old, None, "").is_none());
    assert!(build(&old, None, "days=0").is_some());
}

#[test]
fn refuses_wrong_options() {
    for query in [
        "limit=0",
        "limit=21",
        "days=999",
        "filter=pushes",
        "visibility=x",
    ] {
        assert!(
            MetricsActivityOptions::from_query(query).is_err(),
            "{query}"
        );
    }
}

#[test]
fn draws_escaped_text_and_says_when_there_is_nothing() {
    let raw = event(
        "IssueCommentEvent",
        json!({"action": "created",
        "issue": {"number": 2, "title": "a <b> & c", "user": {"login": "x"}},
        "comment": {"body": "<!-- hidden -->Looks **good** & <p>done</p>"}}),
    );
    let data = MetricsActivityData {
        login: "octo".into(),
        events: vec![build(&raw, None, "").unwrap()],
    };
    let svg = render_metrics_activity(&data, CardOptions::default(), &options("timestamps=true"));
    assert!(svg.contains("Looks good &amp;"), "{svg}");
    assert!(!svg.contains("hidden"));
    assert!(svg.contains("9 Jan 2026, 12:00 UTC"));

    let empty = MetricsActivityData {
        login: "octo".into(),
        events: Vec::new(),
    };
    let svg = render_metrics_activity(&empty, CardOptions::default(), &options(""));
    assert!(svg.contains("No recent activity"));
}

#[test]
fn is_listed_as_ready() {
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "activity" && card.ready)
    );
    assert_eq!(
        serde_json::from_value::<CardKind>(json!("metrics_activity")).unwrap(),
        CardKind::MetricsActivity
    );
}
