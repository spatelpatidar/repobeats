use repobeats::card::{
    CardOptions, GIST_THEMES, GistData, GistOptions, parse_gist_id, render_gist,
};
use serde_json::json;

/// What `GET /gists/{id}` returns, trimmed to what the card reads.
fn gist() -> serde_json::Value {
    json!({
        "id": "bbfce31e0217a3689c8d961a356cb10d",
        "public": true,
        "description": "Tiny helpers for my scripts :rocket:",
        "owner": {"login": "octocat"},
        "forks": [{}, {}, {}],
        "files": {
            "notes.md": {"filename": "notes.md", "language": "Markdown", "size": 120},
            "tool.ts": {"filename": "tool.ts", "language": "TypeScript", "size": 900}
        }
    })
}

fn card(query: &str) -> String {
    let data = GistData::from_json(&gist()).unwrap().with_counts(&json!({
        "user": {"gist": {"stargazerCount": 2400, "forks": {"totalCount": 1800}}}
    }));
    render_gist(
        &data,
        CardOptions::default(),
        &GistOptions::from_query(query).unwrap(),
    )
}

#[test]
fn the_card_shows_what_github_says() {
    let svg = card("show_owner=true");
    assert!(svg.contains("octocat/notes.md"), "{svg}");
    assert!(svg.contains("Tiny helpers for my scripts 🚀"));
    assert!(svg.contains("fill=\"#3178c6\"") && svg.contains(">TypeScript<"));
    assert!(svg.contains(">2.4k<") && svg.contains(">1.8k<"));
}

#[test]
fn every_theme_draws_a_card() {
    assert_eq!(GIST_THEMES.len(), 75);
    for theme in GIST_THEMES {
        let svg = card(&format!("theme={}", theme.id));
        assert!(svg.starts_with("<svg"), "{}", theme.id);
        assert!(svg.contains(&format!("theme: {} ", theme.id)));
        assert!(svg.ends_with("</svg>"));
    }
}

#[test]
fn light_is_the_default_card() {
    // the Action's default `theme` is `light`
    assert_eq!(card("theme=light"), card(""));
}

#[test]
fn a_secret_gist_has_no_card() {
    let mut secret = gist();
    secret["public"] = json!(false);
    assert!(GistData::from_json(&secret).is_none());
}

#[test]
fn without_a_token_the_card_has_no_star_count() {
    let data = GistData::from_json(&gist()).unwrap();
    let svg = render_gist(&data, CardOptions::default(), &GistOptions::default());
    assert!(!svg.contains("starsCount"));
    // the REST answer lists three forks
    assert!(svg.contains("data-testid=\"forksCount\" class=\"gray\">3<"));
}

#[test]
fn a_gist_with_nothing_still_gets_a_card() {
    let data = GistData::from_json(&json!({
        "public": true,
        "files": {"a": {"filename": "a", "language": null, "size": 0}}
    }))
    .unwrap();
    let svg = render_gist(&data, CardOptions::default(), &GistOptions::default());
    assert!(svg.contains("No description provided"));
    assert!(svg.contains(">Unspecified<") && svg.contains("fill=\"#858585\""));
}

#[test]
fn a_wrong_number_or_color_still_draws_the_card_like_the_original() {
    assert_eq!(card("title_color=red&border_radius=abc"), card(""));
}

#[test]
fn a_wrong_theme_or_locale_is_an_error() {
    assert!(GistOptions::from_query("theme=nope").is_err());
    assert!(GistOptions::from_query("locale=xx").is_err());
    assert!(GistOptions::from_query("locale=PT-BR").is_ok());
}

#[test]
fn only_letters_and_digits_make_an_id() {
    assert!(parse_gist_id("bbfce31e0217a3689c8d961a356cb10d").is_some());
    assert!(parse_gist_id("../../users/x").is_none());
    assert!(parse_gist_id("").is_none());
}
