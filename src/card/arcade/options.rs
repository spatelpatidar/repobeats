//! The options of the arcade card, read from a query or `arcade_options`.
//!
//! | Name          | Meaning                                            | Default  |
//! |---------------|----------------------------------------------------|----------|
//! | `game`        | `crane`, `snake`, `bricks`, `pacman`, `tetris`, `race`, `fishing`, `forest`, `aquarium` or `city` | `crane` |
//! | `view`        | `flat` or `3d` (only the crane has `3d`)           | `flat`   |
//! | `theme`       | One of [`super::ARCADE_THEMES`]                    | `dark`   |
//! | `speed`       | 0.25 to 4; 0.5 is half speed                       | `1`      |
//! | `fill`        | Crane order: `layers`, `columns` or `weeks`        | `layers` |
//! | `pick`        | Crane load: `multiple` (a whole day) or `single`   | `multiple` |
//! | `seed`        | A whole number; changes the random order           | `7`      |
//! | `hide_border` | No border                                          | `false`  |

use super::theme::{ArcadeTheme, find_theme, theme_ids};
use crate::params::{ParamError, invalid, parse_bool};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArcadeGame {
    #[default]
    Crane,
    Snake,
    Bricks,
    Pacman,
    Tetris,
    Race,
    Fishing,
    Forest,
    Aquarium,
    City,
}

/// One game of the arcade card. [`ARCADE_GAMES`] is the only list of them: the
/// parser, its error text, the CLI help, `GET /arcade/games` and the page read it.
#[derive(Clone, Copy, Debug)]
pub struct ArcadeGameInfo {
    pub game: ArcadeGame,
    /// The value of `game=`.
    pub id: &'static str,
    /// Other spellings the parser accepts.
    pub aliases: &'static [&'static str],
    pub name: &'static str,
    pub description: &'static str,
    /// The options only some games have, from [`GAME_OPTIONS`].
    pub options: &'static [&'static str],
}

/// The options that a game has to list to get them.
pub const GAME_OPTIONS: [&str; 3] = ["view", "fill", "pick"];

const fn game(
    game: ArcadeGame,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> ArcadeGameInfo {
    ArcadeGameInfo {
        game,
        id,
        aliases: &[],
        name,
        description,
        options: &[],
    }
}

pub const ARCADE_GAMES: [ArcadeGameInfo; 10] = [
    ArcadeGameInfo {
        options: &GAME_OPTIONS,
        ..game(
            ArcadeGame::Crane,
            "crane",
            "Container crane",
            "A crane stacks one container per active day, bottom row first.",
        )
    },
    game(
        ArcadeGame::Snake,
        "snake",
        "Snake",
        "A snake eats the active days, then they grow back.",
    ),
    game(
        ArcadeGame::Bricks,
        "bricks",
        "Brick breaker",
        "A paddle and a ball break every active day like a brick.",
    ),
    ArcadeGameInfo {
        aliases: &["pac-man"],
        ..game(
            ArcadeGame::Pacman,
            "pacman",
            "Pac-Man",
            "Pac-Man eats the active days while four ghosts wander the board.",
        )
    },
    game(
        ArcadeGame::Tetris,
        "tetris",
        "Tetris",
        "Pieces fall and stack above the calendar: one per five active days, more where the weeks are busy.",
    ),
    game(
        ArcadeGame::Race,
        "race",
        "Car race",
        "Seven cars, one per weekday. Every day is a boost pad: the more contributions that day, the faster the car crosses it. The weekday with the most contributions wins.",
    ),
    game(
        ArcadeGame::Fishing,
        "fishing",
        "Fishing",
        "Every active day is a fish, as big and bright as its color. A ship catches them all.",
    ),
    game(
        ArcadeGame::Forest,
        "forest",
        "Code forest",
        "Every active day grows a plant. Your busier days grow taller trees with more fruit.",
    ),
    game(
        ArcadeGame::Aquarium,
        "aquarium",
        "Aquarium",
        "Active days are bubbles, water plants, coral and fish. The busier the day, the higher the fish swims.",
    ),
    game(
        ArcadeGame::City,
        "city",
        "Pixel city",
        "Every active day builds a tower, one floor per contribution, up to 40. The biggest of those days show their number on top.",
    ),
];

impl ArcadeGame {
    /// This game's row of [`ARCADE_GAMES`].
    pub fn info(self) -> &'static ArcadeGameInfo {
        ARCADE_GAMES
            .iter()
            .find(|info| info.game == self)
            .expect("every game is in ARCADE_GAMES")
    }
}

/// A value of `view`, `fill` or `pick`, and its label on the page.
#[derive(Clone, Copy, Debug)]
pub struct Choice<T> {
    pub value: T,
    pub id: &'static str,
    pub label: &'static str,
    pub aliases: &'static [&'static str],
}

const fn choice<T>(value: T, id: &'static str, label: &'static str) -> Choice<T> {
    Choice {
        value,
        id,
        label,
        aliases: &[],
    }
}

pub const ARCADE_VIEWS: [Choice<ArcadeView>; 2] = [
    Choice {
        aliases: &["2d"],
        ..choice(ArcadeView::Flat, "flat", "Flat")
    },
    choice(ArcadeView::Iso, "3d", "3D"),
];

pub const ARCADE_FILLS: [Choice<ArcadeFill>; 3] = [
    choice(ArcadeFill::Layers, "layers", "Bottom row first"),
    choice(ArcadeFill::Columns, "columns", "Random weeks, bottom up"),
    choice(ArcadeFill::Weeks, "weeks", "Random weeks"),
];

pub const ARCADE_PICKS: [Choice<ArcadePick>; 2] = [
    choice(
        ArcadePick::Multiple,
        "multiple",
        "Multiple: a whole day at a time",
    ),
    choice(ArcadePick::Single, "single", "Single: one block at a time"),
];

pub const ARCADE_SPEED_MIN: f64 = 0.25;
pub const ARCADE_SPEED_MAX: f64 = 4.0;

/// `a, b or c`.
fn one_of(ids: &[&str]) -> String {
    match ids.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => ids.concat(),
    }
}

fn pick_choice<T: Copy>(
    name: &'static str,
    value: &str,
    choices: &[Choice<T>],
) -> Result<T, ParamError> {
    let lower = value.to_ascii_lowercase();
    choices
        .iter()
        .find(|c| c.id == lower || c.aliases.contains(&lower.as_str()))
        .map(|c| c.value)
        .ok_or_else(|| {
            let ids: Vec<_> = choices.iter().map(|c| c.id).collect();
            invalid(name, value, &format!("use {}", one_of(&ids)))
        })
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArcadeView {
    #[default]
    Flat,
    Iso,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArcadeFill {
    /// The whole bottom row first, then upward.
    #[default]
    Layers,
    /// Random weeks, each stacked from the bottom.
    Columns,
    /// Any day of any week, in random order. No week or row is finished first.
    Weeks,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArcadePick {
    /// One container per day: the crane carries the whole stacked day at once.
    #[default]
    Multiple,
    /// One block at a time: a day is built from single blocks stacked one by one,
    /// and its colour gets darker with each block, like the profile calendar.
    Single,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcadeOptions {
    pub game: ArcadeGame,
    pub view: ArcadeView,
    pub theme: &'static ArcadeTheme,
    pub speed: f64,
    pub fill: ArcadeFill,
    pub pick: ArcadePick,
    pub seed: u64,
    pub hide_border: bool,
}

impl Default for ArcadeOptions {
    fn default() -> Self {
        Self {
            game: ArcadeGame::default(),
            view: ArcadeView::default(),
            theme: ArcadeTheme::default_theme(),
            speed: 1.0,
            fill: ArcadeFill::default(),
            pick: ArcadePick::default(),
            seed: 7,
            hide_border: false,
        }
    }
}

impl ArcadeOptions {
    /// Reads a URL query such as `game=crane&view=3d`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        let pairs: Vec<_> = form_urlencoded::parse(query.as_bytes()).collect();
        Self::from_pairs(pairs.iter().map(|(k, v)| (k.as_ref(), v.as_ref())))
    }

    /// Names match in any case; unknown names and empty values are ignored and
    /// the last value wins.
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, ParamError> {
        let mut options = Self::default();
        for (name, value) in pairs {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            let lower = value.to_ascii_lowercase();
            match name.to_ascii_lowercase().as_str() {
                "game" => {
                    options.game = ARCADE_GAMES
                        .iter()
                        .find(|g| g.id == lower || g.aliases.contains(&lower.as_str()))
                        .map(|g| g.game)
                        .ok_or_else(|| {
                            let ids: Vec<_> = ARCADE_GAMES.iter().map(|g| g.id).collect();
                            invalid("game", value, &format!("use {}", one_of(&ids)))
                        })?;
                }
                "view" => options.view = pick_choice("view", value, &ARCADE_VIEWS)?,
                "theme" => {
                    options.theme = find_theme(value)
                        .ok_or_else(|| invalid("theme", value, &format!("use {}", theme_ids())))?;
                }
                "speed" => {
                    options.speed = lower
                        .parse::<f64>()
                        .ok()
                        .filter(|speed| (ARCADE_SPEED_MIN..=ARCADE_SPEED_MAX).contains(speed))
                        .ok_or_else(|| invalid("speed", value, "use a number from 0.25 to 4"))?;
                }
                "fill" => options.fill = pick_choice("fill", value, &ARCADE_FILLS)?,
                "pick" => options.pick = pick_choice("pick", value, &ARCADE_PICKS)?,
                "seed" => {
                    options.seed = lower
                        .parse()
                        .map_err(|_| invalid("seed", value, "use a whole number"))?;
                }
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        if options.view == ArcadeView::Iso && !options.game.info().options.contains(&"view") {
            return Err(ParamError::Conflict(
                "`view=3d` is only for `game=crane`; every other game is 2D",
            ));
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_need_no_query() {
        assert_eq!(
            ArcadeOptions::from_query("").unwrap(),
            ArcadeOptions::default()
        );
    }

    #[test]
    fn every_game_is_read_by_name() {
        for (name, game) in [
            ("crane", ArcadeGame::Crane),
            ("snake", ArcadeGame::Snake),
            ("bricks", ArcadeGame::Bricks),
            ("pacman", ArcadeGame::Pacman),
            ("Pac-Man", ArcadeGame::Pacman),
            ("tetris", ArcadeGame::Tetris),
            ("race", ArcadeGame::Race),
            ("FISHING", ArcadeGame::Fishing),
            ("forest", ArcadeGame::Forest),
            ("aquarium", ArcadeGame::Aquarium),
            ("city", ArcadeGame::City),
        ] {
            let options = ArcadeOptions::from_query(&format!("game={name}")).unwrap();
            assert_eq!(options.game, game, "{name}");
        }
    }

    #[test]
    fn a_wrong_value_says_what_to_use() {
        for (query, word) in [
            ("game=pong", "bricks"),
            ("view=4d", "flat"),
            ("theme=nope", "halloween"),
            ("speed=0", "0.25"),
            ("speed=NaN", "0.25"),
            ("fill=rows", "columns"),
            ("pick=two", "single"),
            ("seed=-1", "whole"),
            ("game=snake&view=3d", "crane"),
            ("game=tetris&view=3d", "crane"),
            ("game=fishing&view=3d", "crane"),
        ] {
            let error = ArcadeOptions::from_query(query).unwrap_err().to_string();
            assert!(error.contains(word), "{query}: {error}");
        }
    }
}
