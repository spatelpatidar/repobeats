use repobeats::card::{
    CardOptions, METRICS_CARDS, MetricsDiscussionsOptions, MetricsDiscussionsTally,
    render_metrics_discussions,
};
use serde_json::{Value, json};

fn discussion(category: &str, upvotes: u64, private: bool) -> Value {
    json!({"upvoteCount": upvotes, "repository": {"isPrivate": private},
        "category": {"emojiHTML": "<div><g-emoji alias=\"bulb\">💡</g-emoji></div>", "name": category}})
}

fn comment(upvotes: u64, answer: bool, private: bool) -> Value {
    json!({"upvoteCount": upvotes, "isAnswer": answer,
        "discussion": {"repository": {"isPrivate": private}}})
}

fn tally(public_only: bool) -> MetricsDiscussionsTally {
    let mut tally = MetricsDiscussionsTally::new("octo", public_only);
    tally.discussions(&[
        discussion("Ideas", 2, false),
        discussion("Q&A", 1, false),
        discussion("Q&A", 3, false),
        discussion("Secret", 50, true),
    ]);
    tally.comments(&[comment(1, true, false), comment(9, true, true)]);
    tally
}

#[test]
fn public_only_counts_nothing_private() {
    // GitHub's own totals include private repositories, so they are not used
    let data = tally(true).finish([4, 2, 2], false);
    assert_eq!((data.started, data.comments, data.answers), (3, 1, 1));
    assert_eq!((data.discussion_upvotes, data.comment_upvotes), (6, 1));
    let names: Vec<_> = data
        .categories
        .iter()
        .map(|c| (c.name.as_str(), c.discussions))
        .collect();
    assert_eq!(names, [("💡 Q&A", 2), ("💡 Ideas", 1)]);
}

#[test]
fn otherwise_githubs_totals_count() {
    let data = tally(false).finish([1200, 300, 7], true);
    assert_eq!((data.started, data.comments, data.answers), (1200, 300, 7));
    assert_eq!(data.categories.len(), 3);
    assert!(data.truncated);
}

#[test]
fn reads_and_refuses_options() {
    let read =
        MetricsDiscussionsOptions::from_query("categories=false&categories.limit=3").unwrap();
    assert!(!read.categories);
    assert_eq!(read.categories_limit, 3);
    for wrong in ["categories=maybe", "categories_limit=101", "theme=nope"] {
        assert!(
            MetricsDiscussionsOptions::from_query(wrong).is_err(),
            "{wrong}"
        );
    }
}

#[test]
fn draws_like_the_plugin_and_escapes() {
    let data = tally(true).finish([0, 0, 0], false);
    let draw = |query: &str| {
        let options = MetricsDiscussionsOptions::from_query(query).unwrap();
        render_metrics_discussions(&data, CardOptions::default(), &options)
    };
    let svg = draw("");
    assert!(svg.contains("3 Discussions started") && svg.contains("1 Comment<"));
    assert!(svg.contains("Q&amp;A") && !svg.contains("Q&A"));
    assert!(svg.contains("#0366d6"));
    assert!(!draw("categories_limit=1").contains("Ideas"));
    assert!(!draw("categories=false").contains("Ideas"));
    assert!(!draw("theme=dracula").contains("#0366d6"));
}

#[test]
fn is_listed_as_ready() {
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "discussions" && card.ready)
    );
}
