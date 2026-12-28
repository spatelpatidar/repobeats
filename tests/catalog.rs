//! `ARCADE_GAMES` and `CARDS` are the lists the code reads. The docs, `action.yml`
//! and the page's description are written by hand, so they are checked here.

use repobeats::card::{
    ARCADE_FILLS, ARCADE_GAMES, ARCADE_PICKS, ARCADE_THEMES, ARCADE_VIEWS, CARDS, CardKind,
    arcade_icon,
};
use std::{fs, path::Path};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The line of `action.yml` that describes `arcade_options`.
fn arcade_input() -> String {
    let action = read("action.yml");
    let rest = action.split("\n  arcade_options:").nth(1).unwrap();
    rest.lines().nth(1).unwrap().to_owned()
}

#[test]
fn the_docs_and_action_name_every_game() {
    let docs = read("docs/cards/arcade.md");
    let action = arcade_input();
    for game in ARCADE_GAMES {
        let id = format!("`{}`", game.id);
        assert!(docs.contains(&id), "docs/cards/arcade.md misses {id}");
        assert!(action.contains(game.id), "action.yml misses {}", game.id);
    }
}

#[test]
fn the_docs_and_action_name_every_option_value() {
    let docs = read("docs/cards/arcade.md");
    let action = arcade_input();
    let ids = ARCADE_VIEWS
        .iter()
        .map(|c| c.id)
        .chain(ARCADE_FILLS.iter().map(|c| c.id))
        .chain(ARCADE_PICKS.iter().map(|c| c.id))
        .chain(ARCADE_THEMES.iter().map(|t| t.id));
    for id in ids {
        assert!(docs.contains(id), "docs/cards/arcade.md misses {id}");
        assert!(action.contains(id), "action.yml misses {id}");
    }
}

#[test]
fn the_page_description_names_every_game() {
    let page = read("src/card/arcade/page.html").to_lowercase();
    let meta = page.split("name=\"description\"").nth(1).unwrap();
    let meta = meta.split("/>").next().unwrap();
    for game in ARCADE_GAMES {
        // "Container crane" and "Car race" are written shorter there.
        let word = game.name.rsplit(' ').next().unwrap().to_lowercase();
        let word = if game.id == "bricks" {
            "brick".into()
        } else {
            word
        };
        assert!(meta.contains(&word), "the description misses {}", game.id);
    }
}

#[test]
fn every_card_id_is_the_one_the_options_read() {
    for card in CARDS {
        let kind: CardKind = serde_json::from_value(card.id.into()).unwrap();
        assert_eq!(kind, card.kind, "{}", card.id);
    }
}

#[test]
fn every_game_and_crane_choice_has_an_icon() {
    let games = ARCADE_GAMES.iter().map(|g| g.id.to_owned());
    let views = ARCADE_VIEWS.iter().map(|c| format!("view-{}", c.id));
    let fills = ARCADE_FILLS.iter().map(|c| format!("fill-{}", c.id));
    let picks = ARCADE_PICKS.iter().map(|c| format!("pick-{}", c.id));
    for key in games.chain(views).chain(fills).chain(picks) {
        let icon = arcade_icon(&key).unwrap_or_else(|| panic!("no icon for {key}"));
        assert!(icon.starts_with("data:image/svg+xml,%3Csvg"), "{key}");
        // it goes into CSS `url("...")`
        assert!(!icon.contains(['"', '#', '<']), "{key}");
    }
}
