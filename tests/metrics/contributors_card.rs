use repobeats::card::{
    CardOptions, METRICS_CARDS, MetricsContributorsData, MetricsContributorsOptions,
    MetricsContributorsTally, glob_match, render_metrics_contributors,
};
use serde_json::{Value, json};

fn options(query: &str) -> MetricsContributorsOptions {
    MetricsContributorsOptions::from_query(query).unwrap()
}

fn commit(sha: &str, login: &str, parents: usize) -> Value {
    json!({"sha": sha, "parents": vec![json!({}); parents],
        "author": {"login": login, "avatar_url": "https://example.com/a.png"},
        "commit": {"author": {"email": format!("{login}@example.com")}}})
}

fn page() -> Vec<Value> {
    vec![
        commit("s5", "ana", 2),
        commit("s4", "bob", 1),
        commit("s3", "ana", 1),
        json!({"sha": "nobody", "author": null, "commit": {}}),
        commit("s2", "dependabot[bot]", 1),
        commit("s1", "bob", 1),
        commit("s0", "cy", 1),
    ]
}

fn count(
    query: &str,
    base: Option<&str>,
) -> (MetricsContributorsData, Vec<(String, String)>, bool) {
    let options = options(query);
    let mut tally = MetricsContributorsTally::default();
    let done = tally.add(&page(), base, &options);
    let (data, authored) = tally.finish("octo/demo".into(), "main".into(), false, &options);
    (data, authored, done)
}

fn names(data: &MetricsContributorsData) -> Vec<(&str, u64)> {
    data.contributors
        .iter()
        .map(|c| (c.login.as_str(), c.contributions))
        .collect()
}

#[test]
fn counts_commits_most_first() {
    let (data, _, done) = count("", None);
    assert!(!done);
    assert_eq!(
        names(&data),
        [("ana", 2), ("bob", 2), ("cy", 1), ("dependabot[bot]", 1)]
    );
    assert_eq!((data.commits, data.total), (6, 4));
}

#[test]
fn stops_at_the_base_and_leaves_the_ignored_out() {
    let (data, _, done) = count("ignored=Dependabot[bot],bob@example.com", Some("s1"));
    assert!(done);
    assert_eq!(names(&data), [("ana", 2)]);
}

#[test]
fn keeps_to_the_limit_and_skips_merges_for_files() {
    let (data, authored, _) = count("limit=1", None);
    assert_eq!((data.total, data.contributors.len()), (4, 1));
    // s5 is a merge
    assert_eq!(authored, [("s3".to_owned(), "ana".to_owned())]);
}

#[test]
fn puts_each_file_in_the_first_category_that_matches() {
    let (mut data, _, _) = count("", None);
    let files = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect();
    data.categorize(
        &[
            ("bob".into(), files(&["src/a.rs", "Docs/guide.md"])),
            ("ana".into(), files(&["README.md", "Cargo.toml"])),
        ],
        &options(""),
    );
    let found: Vec<_> = data
        .categories
        .iter()
        .map(|c| (c.name.as_str(), c.logins.clone()))
        .collect();
    assert_eq!(
        found,
        [
            ("📚 Documentation", vec!["ana".to_owned(), "bob".to_owned()]),
            ("💻 Code", vec!["bob".to_owned()]),
            ("#️⃣ Others", vec!["ana".to_owned()]),
        ]
    );
}

#[test]
fn globs_match_like_the_plugin() {
    for (pattern, path, matches) in [
        ("README.md", "readme.md", true),
        ("README.md", "docs/README.md", false),
        ("docs/**", "docs/a/b.md", true),
        ("docs/**", "docs", false),
        ("**/*.rs", "lib.rs", true),
        ("**/*.rs", "src/card/a.rs", true),
        ("*.rs", "src/a.rs", false),
        ("src/?.rs", "src/a.rs", true),
        ("**", "a/b", true),
    ] {
        assert_eq!(glob_match(pattern, path), matches, "{pattern} {path}");
    }
    // many stars against a long name stay quick
    assert!(!glob_match(&"*a".repeat(50), &"a".repeat(49)));
}

#[test]
fn reads_and_refuses_options() {
    let read = options("base=v1.0.0&head=feat/x&categories=Docs:*.md|docs/**;Code:src/**");
    assert_eq!(read.base.as_deref(), Some("v1.0.0"));
    assert_eq!(read.categories.len(), 2);
    assert_eq!(read.categories[0].globs, ["*.md", "docs/**"]);
    for wrong in [
        "base=a..b",
        "head=a%3Fb",
        "limit=0",
        "limit=101",
        "sections=authors",
        "categories=nothing",
        "categories=A:",
        "theme=nope",
        "contributions=maybe",
    ] {
        assert!(
            MetricsContributorsOptions::from_query(wrong).is_err(),
            "{wrong}"
        );
    }
}

#[test]
fn draws_names_counts_and_escapes() {
    let (mut data, _, _) = count("limit=2", None);
    let query = "contributions=true&sections=contributors,categories&categories=A<B>:**";
    let options = options(query);
    data.categorize(&[("ana".into(), vec!["x".into()])], &options);
    let svg = render_metrics_contributors(&data, CardOptions::default(), &options);
    assert!(svg.contains(">Contributors of main</text>"));
    // the plugin's own colors, and no background
    assert!(svg.contains("#0366d6") && svg.contains(r#"fill="none" stroke="none""#));
    assert!(svg.contains("and 2 more"));
    assert!(svg.contains("A&lt;B&gt;") && !svg.contains("A<B>"));

    let empty = MetricsContributorsTally::default()
        .finish("octo/demo".into(), "main".into(), false, &options)
        .0;
    let svg = render_metrics_contributors(&empty, CardOptions::default(), &options);
    assert!(svg.contains("No contributors found"));
}

#[test]
fn is_listed_as_ready() {
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "contributors" && card.ready)
    );
}
