use chrono::{DateTime, NaiveDate, Utc};
use repobeats::card::{
    CardOptions, METRICS_CARDS, MetricsCodeData, MetricsCodeLineKind as LineKind,
    MetricsCodeOptions, MetricsCodePush, MetricsCodeSnippet, daily_seed, render_metrics_code,
};
use serde_json::{Value, json};

fn options(query: &str) -> MetricsCodeOptions {
    MetricsCodeOptions::from_query(query).unwrap()
}

fn push_event(public: bool) -> Value {
    json!({"type": "PushEvent", "public": public, "repo": {"name": "octo/demo"},
        "created_at": "2026-01-09T12:00:00Z",
        "payload": {"before": "aaa111", "head": "bbb222"}})
}

fn commit(files: Value) -> Value {
    json!({"sha": "1234567890ab", "parents": [{}], "author": {"login": "octo"},
        "commit": {"message": "add a thing\n\nbody",
            "author": {"name": "O", "email": "o@example.com", "date": "2026-01-09T12:00:00Z"}},
        "files": files})
}

fn file(name: &str, patch: &str) -> Value {
    json!({"filename": name, "patch": patch, "additions": 2, "deletions": 1})
}

fn pick(commit: &Value, query: &str) -> Option<MetricsCodeSnippet> {
    MetricsCodeSnippet::from_commit(commit, "octo/demo", "Octo", &options(query), 7)
}

#[test]
fn reads_pushes_and_leaves_private_ones_out() {
    let now: DateTime<Utc> = "2026-01-10T00:00:00Z".parse().unwrap();
    let push = MetricsCodePush::read(&push_event(true), &options(""), now).unwrap();
    assert_eq!(
        push.compare_route().as_deref(),
        Some("/repos/octo/demo/compare/aaa111...bbb222")
    );
    assert!(MetricsCodePush::read(&push_event(false), &options(""), now).is_none());
    assert!(MetricsCodePush::read(&push_event(false), &options("visibility=all"), now).is_some());
    assert!(MetricsCodePush::read(&push_event(true), &options("skipped=demo"), now).is_none());
}

#[test]
fn shows_only_own_commits_that_are_not_merges() {
    let files = json!([file("src/a.rs", "@@ -1 +1 @@ fn main() {\n-old\n+new")]);
    assert!(pick(&commit(files.clone()), "").is_some());
    let mut other = commit(files.clone());
    other["author"]["login"] = "someone".into();
    assert!(pick(&other, "").is_none());
    assert!(pick(&other, "authoring=O@example.com").is_some());
    let mut merge = commit(files);
    merge["parents"] = json!([{}, {}]);
    assert!(pick(&merge, "").is_none());
}

#[test]
fn never_shows_files_that_may_hold_secrets() {
    for (name, patch) in [
        (".env", "+A=1"),
        ("config/secrets.yml", "+a: 1"),
        ("Cargo.lock", "+a"),
        ("src/a.rs", "+let password = \"hunter2hunter2\";"),
        ("src/a.py", "+API_KEY: 'abcdef123456'"),
        ("src/a.js", "+const k = \"ghp_abcdefghijklmnop1234\";"),
        ("src/a.go", "+url := \"postgres://admin:s3cr3t@db/app\""),
        ("a.txt", "+-----BEGIN RSA PRIVATE KEY-----"),
    ] {
        assert!(
            pick(&commit(json!([file(name, patch)])), "").is_none(),
            "{name} {patch}"
        );
    }
    // talking about a token is not one
    let fine = "+let token = read_token()?;\n+// task-list of the password page";
    assert!(pick(&commit(json!([file("src/a.rs", fine)])), "").is_some());
}

#[test]
fn cuts_long_diffs_and_drops_the_shared_indent() {
    let patch = "@@ -1,3 +1,4 @@ impl A {\n     fn a() {\n+        b();\n     }\n+x\n+y";
    let code = pick(&commit(json!([file("src/a.rs", patch)])), "lines=4").unwrap();
    assert!(code.truncated);
    assert_eq!(code.lines.len(), 4);
    assert_eq!(code.lines[0].text, "@@ -1,3 +1,4 @@");
    assert_eq!(code.lines[1].text, "  fn a() {");
    assert_eq!(
        (code.lines[2].kind, code.lines[2].text.as_str()),
        (LineKind::Added, "+     b();")
    );
    assert_eq!(code.language, Some("Rust"));
    assert!(
        pick(
            &commit(json!([file("src/a.rs", patch)])),
            "languages=python"
        )
        .is_none()
    );
}

#[test]
fn draws_escaped_code_or_says_there_is_none() {
    let patch = "@@ -1 +1 @@\n+if a < b && c > d {}";
    let data = MetricsCodeData {
        login: "octo".into(),
        snippet: pick(&commit(json!([file("src/a.rs", patch)])), ""),
    };
    let svg = render_metrics_code(&data, CardOptions::default(), &options(""));
    assert!(svg.contains("a &lt; b &amp;&amp; c &gt; d"), "{svg}");
    let empty = MetricsCodeData {
        login: "octo".into(),
        snippet: None,
    };
    let svg = render_metrics_code(&empty, CardOptions::default(), &options(""));
    assert!(svg.contains("No recent code snippet found"));
}

#[test]
fn keeps_the_choice_for_a_day_and_is_listed() {
    let day = NaiveDate::from_ymd_opt(2026, 1, 9).unwrap();
    assert_eq!(daily_seed("Octo", day), daily_seed("octo", day));
    assert_ne!(
        daily_seed("octo", day),
        daily_seed("octo", day.succ_opt().unwrap())
    );
    for query in ["lines=0", "lines=61", "days=999", "visibility=x"] {
        assert!(MetricsCodeOptions::from_query(query).is_err(), "{query}");
    }
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "code" && card.ready)
    );
}
