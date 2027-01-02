use repobeats::card::{
    CardOptions, METRICS_CARDS, MetricsGistsData, MetricsGistsOptions, render_metrics_gists,
};
use serde_json::{Value, json};

fn gist(fork: bool, files: usize, stars: u64) -> Value {
    json!({"isFork": fork, "stargazerCount": stars, "forks": {"totalCount": 2},
        "comments": {"totalCount": 1}, "files": vec![json!({"name": "a"}); files]})
}

fn data() -> MetricsGistsData {
    let mut data = MetricsGistsData::new("octo");
    data.gists = 3;
    data.add(&[
        gist(false, 2, 5),
        gist(true, 9, 100),
        gist(false, 1, 0),
        Value::Null,
    ]);
    data
}

#[test]
fn forks_add_nothing() {
    let data = data();
    assert_eq!(
        (data.files, data.stargazers, data.forks, data.comments),
        (3, 5, 4, 2)
    );
}

#[test]
fn draws_like_the_plugin() {
    let draw = |query: &str| {
        let options = MetricsGistsOptions::from_query(query).unwrap();
        render_metrics_gists(&data(), CardOptions::default(), &options)
    };
    let svg = draw("");
    for text in [
        "3 Gists<",
        "3 Files<",
        "5 Stargazers<",
        "4 Forks<",
        "2 Comments<",
    ] {
        assert!(svg.contains(text), "{text}");
    }
    assert!(svg.contains("#0366d6"));
    assert!(!draw("theme=dracula").contains("#0366d6"));
}

#[test]
fn refuses_wrong_options_and_is_ready() {
    for wrong in ["theme=nope", "hide_border=maybe"] {
        assert!(MetricsGistsOptions::from_query(wrong).is_err(), "{wrong}");
    }
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "gists" && card.ready)
    );
}
