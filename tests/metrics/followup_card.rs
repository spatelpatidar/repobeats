use repobeats::card::{
    CardOptions, METRICS_CARDS, MetricsFollowupData, MetricsFollowupOptions,
    MetricsFollowupSection, MetricsFollowupStatus, MetricsIssueCounts, MetricsPullCounts,
    render_metrics_followup,
};

fn status(open: u64, closed: u64) -> MetricsFollowupStatus {
    MetricsFollowupStatus {
        issues: MetricsIssueCounts {
            open,
            closed,
            drafts: 1,
            skipped: 0,
        },
        pulls: MetricsPullCounts::default(),
    }
}

fn data() -> MetricsFollowupData {
    MetricsFollowupData {
        login: "octo".into(),
        name: "Octo <Cat>".into(),
        repositories: Some(status(10, 30)),
        user: Some(status(2, 3)),
        ..Default::default()
    }
}

fn draw(data: &MetricsFollowupData, query: &str) -> String {
    let options = MetricsFollowupOptions::from_query(query).unwrap();
    render_metrics_followup(data, CardOptions::default(), &options)
}

#[test]
fn reads_and_refuses_options() {
    let read = MetricsFollowupOptions::from_query(
        "sections=user,repositories&indepth=true&archived=false",
    )
    .unwrap();
    assert_eq!(
        read.sections,
        [
            MetricsFollowupSection::User,
            MetricsFollowupSection::Repositories
        ]
    );
    assert!(read.indepth && !read.archived);
    for wrong in ["sections=all", "indepth=maybe", "theme=nope"] {
        assert!(
            MetricsFollowupOptions::from_query(wrong).is_err(),
            "{wrong}"
        );
    }
}

#[test]
fn draws_the_sections_asked_for() {
    let svg = draw(&data(), "");
    assert!(svg.contains("On Octo &lt;Cat&gt;'s repositories"));
    assert!(!svg.contains("Created by") && !svg.contains("From communities"));
    assert!(svg.contains(r#">10 <tspan font-size="10">open<"#));
    assert!(svg.contains(r#">1 <tspan font-size="10">draft<"#));
    // no pull requests: an empty bar, not a division by zero
    assert!(svg.contains("#d1d5da") && !svg.contains("NaN"));
    let svg = draw(&data(), "sections=user");
    assert!(svg.contains("Created by") && !svg.contains("'s repositories"));
}

#[test]
fn splits_the_community_from_the_collaborators() {
    let mut data = data();
    data.community = Some(status(4, 5));
    let svg = draw(&data, "indepth=true");
    assert!(svg.contains("From communities") && svg.contains("From self and collaborators"));
    // 10 open: 4 from outside, 6 from inside
    for count in [4, 6] {
        assert!(svg.contains(&format!(r#">{count} <tspan font-size="10">open<"#)));
    }
}

#[test]
fn is_listed_as_ready() {
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "followup" && card.ready)
    );
}
