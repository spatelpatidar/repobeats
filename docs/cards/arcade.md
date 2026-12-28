# Arcade card

[← Back to README](../../README.md) · [All docs](../README.md)

The contribution calendar of a GitHub profile, played as a game. The SVG animates without scripts, so it works in a README.

| Game | What happens |
| --- | --- |
| `crane` (default) | A crane places one container per active day in random order, bottom row first. |
| `snake` | A snake eats the active days, then they grow back. |
| `bricks` | A paddle and ball break every active day. |
| `pacman` | Pac-Man eats the active days, always heading for the nearest one, while four ghosts wander the board and keep out of his way. The dots come back for the next loop. |
| `tetris` | Pieces fall and stack above the calendar, one piece for every five active days. The busier a week, the more pieces land near it, so the skyline follows the year. The stack rests on a floor line, so the month names stay readable, and is cleared when the game is over. |
| `race` | Seven cars, one per weekday, race along the calendar. The seven rows are the lanes and every day is a boost pad: the more contributions that day, the faster the car crosses it. Speed follows the real contribution count (on a log scale against your busiest day), not the colour level, so 16 contributions are faster than 15. The weekday with the most contributions wins (`1st: Fri`). The race has no random part, so `seed` changes nothing. |
| `fishing` | Every active day is a fish. Each colour level is its own kind, from a small minnow to a big tuna, in the colors of the theme. A fisherman searches the water with binoculars, his ship sails to where the most and biggest fish are, drops anchor, catches a few with its line, then moves to the next best spot until all are caught. Days without contributions are plankton. When all fish are caught the sea fills up again. |
| `forest` | Every active day grows a plant: a sprout, bush, pine, fruit tree, big tree or giant. They are relative to your own year, so your busiest day is a giant whether it has 20 contributions or 200. A day never gets a plant bigger than its count. The legend shows your numbers. The sky is day or night by the theme; the plants keep their own colors. It is always drawn in 3D, so it takes no `view`. |
| `aquarium` | The year is the sand floor of a fish tank, from left to right. A day without contributions is empty sand; active days are, from the quietest to the busiest, bubbles, water plants, coral and fish. A fish swims above its day, the higher the more contributions it had. The four are relative to your own year, so your busiest day is a fish whether it has 20 contributions or 200. The legend shows your numbers. |
| `city` | Every week is a street and every day a lot on an isometric block. An active day builds a tower with one floor per contribution; a day without any stays an empty lot. A tower stops at 40 floors so it stays on the card, and the biggest of those days get their exact number written above them (at most 10, so the city stays visible). The colors are relative to your own year and the legend shows your numbers. |

<img alt="Crane, flat" src="../assets/arcade-crane.svg">
<img alt="Crane, 3D" src="../assets/arcade-crane-3d.svg">
<img alt="Snake" src="../assets/arcade-snake.svg">
<img alt="Brick breaker" src="../assets/arcade-bricks.svg">
<img alt="Pac-Man" src="../assets/arcade-pacman.svg">
<img alt="Tetris" src="../assets/arcade-tetris.svg">
<img alt="Car race" src="../assets/arcade-race.svg">
<img alt="Fishing" src="../assets/arcade-fishing.svg">
<img alt="Code forest" src="../assets/arcade-forest.svg">
<img alt="Aquarium" src="../assets/arcade-aquarium.svg">
<img alt="Pixel city" src="../assets/arcade-city.svg">

## Use it

A workflow with every option of this card, one step each, is in [examples/arcade.yml](../../examples/arcade.yml). Copy the steps you need.

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.GITHUB_TOKEN }}
    user: YOUR_NAME
    card: arcade
    arcade_options: game=crane&view=3d&theme=auto
    filename: arcade.svg
    output_action: commit
```

The `arcade` card is available from the first release that includes it.

Command line (from the source):

```bash
GITHUB_TOKEN=ghp_xxx cargo run --release --bin repobeats -- --card arcade --user YOUR_NAME \
  --arcade-options "game=snake&theme=ocean" --filename snake.svg
```

HTTP server: `GET /arcade?username=YOUR_NAME&game=crane&view=3d`. Open `/arcade` without a username for the page that builds the card URL. `GET /arcade/games` lists the games and `GET /options?card=arcade` the options, both as JSON. Add `format=json` to the card URL to get the calendar instead of the SVG.

## Options

| Name | Default | Notes |
| --- | --- | --- |
| `game` | `crane` | `crane`, `snake`, `bricks`, `pacman`, `tetris`, `race`, `fishing` or `forest`. |
| `view` | `flat` | `flat` or `3d`. Only the crane has `3d`, every other game is flat: a gantry rolls on rails, its trolley slides, the container is lowered. |
| `theme` | `dark` | `dark`, `light`, `auto` (follows the viewer's system), `halloween`, `ocean`, `neon`, `dracula`, `github`, `github-dark`, `github-halloween`, `github-halloween-dark`, `dracula-green`. `github` and `github-halloween` use GitHub's own calendar colors and follow the viewer's light or dark setting. |
| `speed` | `1` | 0.25 to 4. |
| `fill` | `layers` | Crane order. `layers` fills the bottom row first. `columns` picks random weeks and stacks each from the bottom. `weeks` places each container on a random day of a random week, without finishing a week or row first. |
| `pick` | `multiple` | What the crane carries (crane only, flat and `3d`). `multiple` carries a whole day as one container. `single` carries one block at a time, mixed in random order like containers loaded onto a ship, but only inside the row the crane is working on, so `fill=layers` still finishes the bottom row before the row above it (a day's blocks go on lowest first; with `fill=columns` each week is stacked from the bottom, one day at a time; with `fill=weeks` blocks are mixed across the whole year), at a calmer pace; the day gets one colour level darker with each block, like the profile calendar. A day never gets more blocks than contributions, and the last block lands on the real colour. |
| `seed` | `7` | Changes the random order, the ghosts' walk, the pieces and the fish. The `race` has none. |
| `hide_border` | `false` | |

`size` sets the width and `animate: false` draws the finished calendar. Viewers with reduced motion also get the finished calendar. `colors` is not read by this card.

## Loop length and file size

A loop depends on how many days are active. With about 200 active days at speed 1, the flat crane takes about 3 minutes and the 3D crane about 5.5. Pac-Man takes about a minute, fishing about two and a half minutes, Tetris and the race about 20 seconds. The 3D crane file is about 650 KB, the others 100 to 150 KB.

## API

Every address the server has for this card. Replace `http://localhost:5100` with the address of your server, see [Graph server](../graph-server.md).

| Address | Returns | Key |
| --- | --- | --- |
| `GET /arcade?username=NAME` | The card as SVG. | No |
| `GET /arcade?username=NAME&format=json` | The contributions the game is played on. | Yes |
| `GET /options?card=arcade` | Every option of the card. | Yes |
| `GET /options?card=arcade&option=OPTION` | One option, such as `theme` or `game`. | Yes |
| `GET /themes?card=arcade` | Every theme with its colors. | No |
| `GET /arcade/games` | Every game with its options and `icon` (an SVG data URI). | No |
| `GET /arcade/options` | Every option, for the dropdowns of the page. Game, view, fill and pick values have an `icon`. | No |
| `GET /arcade` | The page that builds the card URL. | No |

An address that needs a key takes `Authorization: Bearer YOUR_KEY` (or `X-API-Key: YOUR_KEY`), see [API keys](../api-keys.md).

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=arcade&option=theme"
```

An error is `{"error": "..."}`: `400` for a wrong value, `401` without a valid key, `429` when your rate limit funnel is full.
