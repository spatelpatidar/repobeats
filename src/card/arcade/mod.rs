//! The arcade card: the contribution calendar of a user played as a game.
//! Everything it needs lives in this folder.
//!
//! Shared by every game:
//!
//! - `theme.rs`: the card's own themes ([`ARCADE_THEMES`])
//! - `options.rs`: the options read from a query ([`ArcadeOptions`])
//! - `scene.rs`: the grid, the two projections and the SVG page
//! - `rng.rs`: the seeded random numbers
//! - `rank.rs`: judges a day against the others (forest, aquarium, city)
//!
//! One folder per game, each with a `render` function:
//!
//! - `snake/`: the snake
//! - `bricks/`: the brick breaker
//! - `pacman/`: Pac-Man eats the active days while four ghosts wander
//! - `tetris/`: tetrominoes fall and stack on the calendar, one piece per five
//!   active days
//! - `race/`: seven cars, one per weekday lane; active days are boost pads
//! - `fishing/`: every active day is a fish and a boat catches them
//! - `forest/`: every active day grows a plant on an isometric field
//! - `aquarium/`: active days are bubbles, plants, coral and fish in a tank
//! - `city/`: every active day builds a tower, one floor per contribution
//! - `crane/`: the container crane. `crane/mod.rs` has what both views share,
//!   `crane/2d/` is the flat view and `crane/3d/` the isometric one
//! - `server.rs`: the routes, the card and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/arcade`
//!
//! To add a game: make a folder with a `mod.rs`, add a variant to [`ArcadeGame`]
//! and its row to [`ARCADE_GAMES`] in `options.rs`, and add one arm to the
//! `match` in [`render_arcade`]. `cargo test` then says which docs miss it.
//!
//! The data is fetched by `Collector::contributions` in `src/collector.rs`.
//! The animations are SMIL, so the card works in a README without scripts.

mod aquarium;
mod bricks;
mod city;
mod crane;
mod fishing;
mod forest;
mod icons;
mod options;
mod pacman;
mod race;
mod rank;
mod rng;
mod scene;
mod snake;
mod tetris;
mod theme;

pub use icons::arcade_icon;
pub use options::{
    ARCADE_FILLS, ARCADE_GAMES, ARCADE_PICKS, ARCADE_SPEED_MAX, ARCADE_SPEED_MIN, ARCADE_VIEWS,
    ArcadeFill, ArcadeGame, ArcadeGameInfo, ArcadeOptions, ArcadePick, ArcadeView, Choice,
    GAME_OPTIONS,
};
pub use theme::{ARCADE_THEMES, ArcadeTheme, find_theme as find_arcade_theme};

use crate::{card::CardOptions, model::ContributionCalendar};
use scene::Scene;

/// Draws the arcade card. With `animate` off it is the finished calendar.
pub fn render_arcade(
    calendar: &ContributionCalendar,
    card: CardOptions,
    options: &ArcadeOptions,
) -> String {
    let scene = Scene::new(calendar, card, options);
    // a still card is the plain calendar, except for the games with their own scenery
    let own_scenery = matches!(
        options.game,
        ArcadeGame::Forest | ArcadeGame::Aquarium | ArcadeGame::City
    );
    if !card.animate && !own_scenery {
        let grid = scene.grid(|_| String::new());
        return scene.page("the contribution calendar of the last year", &grid, "");
    }
    match options.game {
        ArcadeGame::Snake => snake::render(&scene, options),
        ArcadeGame::Bricks => bricks::render(&scene, options),
        ArcadeGame::Crane => crane::render(&scene, options),
        ArcadeGame::Pacman => pacman::render(&scene, options),
        ArcadeGame::Tetris => tetris::render(&scene, options),
        ArcadeGame::Race => race::render(&scene, options),
        ArcadeGame::Fishing => fishing::render(&scene, options),
        ArcadeGame::Forest => forest::render(&scene, options, &calendar.login, card.animate),
        ArcadeGame::Aquarium => aquarium::render(&scene, options, &calendar.login, card.animate),
        ArcadeGame::City => city::render(&scene, options, &calendar.login, card.animate),
    }
}
