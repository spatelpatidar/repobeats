use repobeats::card::{CardOptions, PIN_THEMES, PinData, PinOptions, language_color, render_pin};
use serde_json::json;

/// What `GET /repos/{owner}/{repo}` returns, trimmed to what the card reads.
fn repo() -> serde_json::Value {
    json!({
        "name": "hello-world",
        "full_name": "octocat/hello-world",
        "private": false,
        "description": "My first repository on GitHub :rocket:",
        "language": "TypeScript",
        "archived": false,
        "is_template": false,
        "stargazers_count": 2400,
        "forks_count": 1800,
        "open_issues_count": 3
    })
}

fn card(query: &str) -> String {
    let data = PinData::from_json(&repo()).unwrap();
    render_pin(
        &data,
        CardOptions::default(),
        &PinOptions::from_query(query).unwrap(),
    )
}

#[test]
fn the_card_shows_what_github_says() {
    let svg = card("show_owner=true");
    assert!(svg.contains("octocat/hello-world"), "{svg}");
    assert!(svg.contains("My first repository on GitHub 🚀"));
    assert!(svg.contains("fill=\"#3178c6\"") && svg.contains(">TypeScript<"));
    assert!(svg.contains(">2.4k<") && svg.contains(">1.8k<"));
}

#[test]
fn every_theme_draws_a_card() {
    assert_eq!(PIN_THEMES.len(), 75);
    for theme in PIN_THEMES {
        let svg = card(&format!("theme={}", theme.id));
        assert!(svg.starts_with("<svg"), "{}", theme.id);
        assert!(svg.contains(&format!("theme: {}", theme.id)));
        assert!(svg.ends_with("</svg>"));
    }
}

#[test]
fn a_private_repository_has_no_card() {
    let mut private = repo();
    private["private"] = json!(true);
    assert!(PinData::from_json(&private).is_none());
}

#[test]
fn a_repository_with_nothing_still_gets_a_card() {
    let data = PinData::from_json(&json!({
        "name": "empty", "full_name": "octocat/empty", "description": null, "language": null
    }))
    .unwrap();
    let svg = render_pin(&data, CardOptions::default(), &PinOptions::default());
    assert!(svg.contains("No description provided") && svg.contains(">empty<"));
    assert!(!svg.contains("stargazers") && !svg.contains("primary-lang"));
}

#[test]
fn language_colors_are_those_of_github() {
    assert_eq!(language_color("Python"), "#3572A5");
    assert_eq!(language_color("Nope"), "#333");
}

#[test]
fn a_wrong_theme_or_locale_is_an_error() {
    assert!(PinOptions::from_query("theme=nope").is_err());
    assert!(PinOptions::from_query("locale=xx").is_err());
}

#[test]
fn a_wrong_number_or_color_still_draws_the_card_like_the_original() {
    let wrong = card("description_lines_count=9&title_color=red&border_radius=abc");
    let plain = card("description_lines_count=3");
    assert_eq!(wrong, plain);
}

#[test]
fn light_is_the_default_card() {
    // the Action's default `theme` is `light`
    assert_eq!(card("theme=light"), card(""));
}

#[test]
fn every_shortcode_of_the_original_becomes_an_emoji() {
    let data = PinData::from_json(&json!({
        "name": "r", "full_name": "o/r",
        "description": "Nice :coffee: and :cat: and :bar_chart: and :nope:"
    }))
    .unwrap();
    let svg = render_pin(&data, CardOptions::default(), &PinOptions::default());
    assert!(svg.contains("Nice ☕ and 🐱 and 📊 and"), "{svg}");
}

#[test]
fn the_badge_is_in_the_language_asked_for() {
    let data = PinData::from_json(&json!({
        "name": "r", "full_name": "o/r", "archived": true
    }))
    .unwrap();
    let draw = |query: &str| {
        render_pin(
            &data,
            CardOptions::default(),
            &PinOptions::from_query(query).unwrap(),
        )
    };
    assert!(draw("").contains(">Archived<"));
    assert!(draw("locale=de").contains(">Archiviert<"));
    assert!(
        draw("locale=PT-BR").contains(">Arquivado<") || draw("locale=pt-br").contains("Arquiv")
    );
}
