//! The languages card, drawn like the top-languages card of
//! github-readme-stats: sizes, layouts, themes and options.

use repobeats::{
    card::{CardOptions, LANGUAGE_THEMES, LanguagesOptions, LanguagesSubject, render_languages},
    domain::RepositoryName,
};

fn repository() -> RepositoryName {
    "acme/widgets".parse().unwrap()
}

fn langs() -> Vec<(String, u64)> {
    vec![
        ("Rust".into(), 6_000),
        ("A&B<x>".into(), 3_000),
        ("Go".into(), 900),
        ("Shell".into(), 90),
        ("Nix".into(), 10),
    ]
}

fn draw(query: &str) -> String {
    draw_with(&langs(), query)
}

fn draw_with(languages: &[(String, u64)], query: &str) -> String {
    render_languages(
        &repository(),
        languages,
        CardOptions::default(),
        &LanguagesOptions::from_query(query).unwrap(),
    )
}

fn attr(svg: &str, name: &str) -> f64 {
    let key = format!("{name}=\"");
    let start = svg.find(&key).unwrap() + key.len();
    svg[start..start + svg[start..].find('"').unwrap()]
        .parse()
        .unwrap()
}

#[test]
fn the_default_card_is_the_normal_layout_with_five_languages() {
    let svg = draw("");
    assert!(svg.starts_with("<svg "));
    assert_eq!(attr(&svg, "width"), 300.0);
    // 45 + (5 + 1) * 40, as in github-readme-stats
    assert_eq!(attr(&svg, "height"), 285.0);
    assert_eq!(svg.matches("data-testid=\"lang-progress\"").count(), 5);
    assert!(svg.contains(">Most Used Languages<"));
    // Percentages are shares of the languages shown (10,000 bytes here).
    for share in [">60.00%<", ">30.00%<", ">9.00%<", ">0.90%<", ">0.10%<"] {
        assert!(svg.contains(share), "missing {share}");
    }
}

#[test]
fn names_are_escaped_and_the_subject_is_described() {
    let svg = draw("");
    assert!(svg.contains("A&amp;B&lt;x&gt;"));
    assert!(!svg.contains("A&B<x>"));
    assert!(svg.contains("Languages used in acme/widgets"));
    let user = render_languages(
        LanguagesSubject::User {
            login: "octocat",
            repositories: 3,
        },
        &langs(),
        CardOptions::default(),
        &LanguagesOptions::default(),
    );
    assert!(user.contains("Languages used by octocat across 3 repositories"));
}

#[test]
fn each_layout_has_its_own_height_and_shapes() {
    let compact = draw("layout=compact");
    // 90 + round(5 / 2) * 25, six at most so all five show
    assert_eq!(attr(&compact, "height"), 165.0);
    assert!(compact.contains("rect-mask") && compact.contains("cx=\"5\" cy=\"6\" r=\"5\""));

    let donut = draw("layout=donut");
    assert_eq!(attr(&donut, "width"), 350.0);
    assert_eq!(attr(&donut, "height"), 215.0);
    assert_eq!(donut.matches("data-testid=\"lang-donut\"").count(), 5);

    let vertical = draw("layout=donut-vertical");
    assert_eq!(attr(&vertical, "height"), 375.0);
    assert_eq!(vertical.matches("data-testid=\"lang-donut\"").count(), 5);

    let pie = draw("layout=pie");
    assert_eq!(attr(&pie, "height"), 375.0);
    assert_eq!(pie.matches("data-testid=\"lang-pie\"").count(), 5);
}

#[test]
fn the_old_layout_names_still_work() {
    assert_eq!(draw("layout=bar"), draw("layout=compact"));
    assert_eq!(draw("layout=list"), draw("layout=normal"));
}

#[test]
fn count_hide_and_hide_progress() {
    let two = draw("langs_count=2&layout=compact");
    assert!(two.contains(">Rust ") && !two.contains(">Go "));
    // Hidden languages leave the totals.
    let hidden = draw("hide=rust&langs_count=2&layout=compact");
    assert!(!hidden.contains(">Rust ") && hidden.contains(">Go "));
    let plain = draw("hide_progress=true");
    assert!(!plain.contains("rect-mask"));
    // 90 + round(5 / 2) * 25 - 25
    assert_eq!(attr(&plain, "height"), 140.0);
    assert!(
        !plain.contains("%</text>"),
        "no percentages without the bar"
    );
}

#[test]
fn title_border_width_and_colors_are_options() {
    let svg =
        draw("hide_title=true&hide_border=true&card_width=400&border_radius=0&custom_title=X");
    assert!(!svg.contains("class=\"header\""));
    assert!(svg.contains("stroke-opacity=\"0\""));
    assert_eq!(attr(&svg, "width"), 400.0);
    assert!(svg.contains("rx=\"0\""));
    // 285 - 30 for the missing title
    assert_eq!(attr(&svg, "height"), 255.0);

    let titled = draw("custom_title=My%20%3Cstack%3E");
    assert!(titled.contains("My &lt;stack&gt;"));

    let colored = draw("title_color=ff0000&text_color=00ff00&bg_color=0000ff&border_color=ffffff");
    assert!(colored.contains("fill: #ff0000") && colored.contains("fill: #00ff00"));
    assert!(colored.contains("fill=\"#0000ff\"") && colored.contains("stroke=\"#ffffff\""));
}

#[test]
fn bytes_can_replace_percentages() {
    let svg = draw_with(&[("Rust".into(), 2_048)], "stats_format=bytes");
    assert!(svg.contains(">2.0 KB<"));
}

#[test]
fn one_language_fills_the_ring_and_the_pie() {
    let one = [("Rust".to_owned(), 5)];
    assert!(draw_with(&one, "layout=donut").contains("data-testid=\"lang-donut\" size=\"100\""));
    assert!(draw_with(&one, "layout=pie").contains("data-testid=\"lang-pie\" size=\"100\""));
}

#[test]
fn no_languages_is_a_short_card_with_a_message() {
    let svg = draw_with(&[], "");
    assert!(svg.contains("No languages data."));
    assert_eq!(attr(&svg, "height"), 90.0);
    let hidden = draw_with(&[("Rust".into(), 5)], "hide=rust");
    assert!(hidden.contains("No languages data."));
}

#[test]
fn every_theme_draws_its_own_colors() {
    for theme in LANGUAGE_THEMES {
        let svg = draw(&format!("theme={}", theme.id));
        assert!(
            svg.contains(&format!("fill: {};", theme.title)),
            "{} title",
            theme.id
        );
        assert!(
            svg.contains(&format!("fill=\"{}\"", theme.background)),
            "{} background",
            theme.id
        );
        assert!(svg.contains(&format!("stroke=\"{}\"", theme.border)));
        assert!(
            svg.contains(&format!("repobeats languages theme: {}", theme.id)),
            "{}",
            theme.id
        );
    }
}

#[test]
fn a_colors_list_replaces_the_theme() {
    let scheme = "#101820,#ff3366,#33ccff,#f2f2f2".parse().unwrap();
    let svg = render_languages(
        &repository(),
        &langs(),
        CardOptions {
            colors: Some(scheme),
            ..CardOptions::default()
        },
        &LanguagesOptions::from_query("theme=dracula").unwrap(),
    );
    assert!(svg.contains("fill: #ff3366") && svg.contains("fill: #f2f2f2"));
    assert!(svg.contains("fill=\"#101820\""));
    assert!(!svg.contains("#282a36"), "dracula background leaked");
}

#[test]
fn animation_can_be_turned_off_and_respects_reduced_motion() {
    let on = draw("");
    assert!(on.contains("prefers-reduced-motion"));
    assert!(!on.contains(
        "* { animation-duration: 0s !important; animation-delay: 0s !important; }</style>"
    ));
    let off = render_languages(
        &repository(),
        &langs(),
        CardOptions {
            animate: false,
            ..CardOptions::default()
        },
        &LanguagesOptions::default(),
    );
    assert!(off.contains(
        "* { animation-duration: 0s !important; animation-delay: 0s !important; }</style>"
    ));
}

#[test]
fn the_markup_is_balanced_for_every_layout() {
    for layout in ["normal", "compact", "donut", "donut-vertical", "pie"] {
        let svg = draw(&format!("layout={layout}"));
        assert_eq!(
            svg.matches("<g ").count() + svg.matches("<g>").count(),
            svg.matches("</g>").count(),
            "{layout}: unbalanced groups"
        );
        assert_eq!(
            svg.matches("<svg ").count(),
            svg.matches("</svg>").count(),
            "{layout}: unbalanced svg"
        );
        assert!(svg.ends_with("</svg>"));
    }
}

#[test]
fn bg_color_can_be_transparent_or_a_gradient() {
    let transparent = draw("bg_color=transparent");
    assert!(transparent.contains("fill=\"transparent\""));
    let gradient = draw("bg_color=35,4158d0,c850c0");
    assert!(gradient.contains("<linearGradient id=\"gradient\" gradientTransform=\"rotate(35)\""));
    assert!(gradient.contains("fill=\"url(#gradient)\""));
    assert!(!draw("").contains("<linearGradient"));
}
