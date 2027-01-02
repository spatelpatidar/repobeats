# Graph server

[← Back to README](../README.md) · [All docs](README.md)

A small HTTP server returns the [contribution graph](cards/graph.md) for a URL, and serves a page that builds the URL for you. It is optional and not part of the Action image.

```bash
REPOBEATS_TOKEN=ghp_xxx cargo run --release --features server --bin repobeats-server
# open http://localhost:5100
curl 'http://localhost:5100/graph?username=spatelpatidar&days=31&area=true&theme=dark'
```

Then embed it:

```md
![Contribution graph](https://your-host/graph?username=spatelpatidar&days=31&area=true)
```

## Routes

| Route | Returns |
| --- | --- |
| `GET /` | The graph page: a form for every parameter, a live preview, and Markdown/HTML/URL to copy. |
| `GET /activity`, `GET /contributors` | With `repo=owner/name`, the card as SVG (`period` 7 to 365, `theme`, `size`, `animate` and the [advanced colors](themes-and-colors.md#advanced-colors)). Without `repo`, the page that builds the card. `/activity.html` and `/contributors.html` redirect. |
| `GET /overview`, `GET /languages` | With `repo=owner/name`, the repository card as SVG. `/languages` also takes `user=name` alone for the languages of all that user's repositories (a token is needed). Without either, the page that builds the card. There is no `.html` in these addresses; the old `/overview.html`, `/languages.html` and `/index.html` redirect. A page opens with a repository filled in at `/overview?open=owner/name`. |
| `GET /graph` | The SVG. Needs `username` (`user` also works), plus any [graph parameters](cards/graph.md#parameters), `theme`, `size` and `animate`. |
| `GET /logo.svg` | The logo. |
| `GET /streak` | With `username=name` (or `user=name`), the streak card as SVG (needs a token; options in [Streak card](cards/streak.md)). Without it, the page that builds the card. `/streak.html` redirects. |
| `GET /stats` | With `username=name` (or `user=name`), the stats card as SVG (needs a token; options in [Stats card](cards/stats.md)). Without it, the page that builds the card. `/stats.html` redirects. |
| `GET /pin` | With `repo=owner/name` (or `username=owner&repo=name`), the pin card as SVG (works without a token for a public repository; options in [Pin card](cards/pin.md)). Without it, the page that builds the card. `/pin.html` redirects. |
| `GET /gist` | With `id=GIST_ID`, the gist card as SVG (works without a token for a public gist, but the star count needs one; options in [Gist card](cards/gist.md)). Without it, the page that builds the card. `/gist.html` redirects. |
| `GET /trophy` | With `username=name` (or `user=name`), the trophy card as SVG (needs a token; options in [Trophy card](cards/trophy.md)). Without it, the page that builds the card. `/trophy.html` redirects. |
| `GET /metrics` | The page that builds the metrics cards. |
| `GET /metrics/achievements` | With `username=name` (or `user=name`), the achievements card as SVG (needs a token; options in [Achievements card](cards/metrics/achievements.md)). Without it, the `/metrics` page. |
| `GET /metrics/activity` | With `username=name` (or `user=name`), the recent activity card as SVG, public events only (options in [Metrics activity card](cards/metrics/activity.md)). Without it, the `/metrics` page. |
| `GET /metrics/calendar` | With `username=name` (or `user=name`), the contribution calendar as SVG (needs a token; options in [Metrics calendar card](cards/metrics/calendar.md)). Without it, the `/metrics` page. |
| `GET /metrics/code` | With `username=name` (or `user=name`), a code snippet as SVG, public repositories only (options in [Metrics code card](cards/metrics/code.md)). Without it, the `/metrics` page. |
| `GET /metrics/contributors` | With `repo=owner/name`, the contributors of a public repository as SVG (options in [Metrics contributors card](cards/metrics/contributors.md)). Without it, the `/metrics` page. |
| `GET /metrics/discussions` | With `username`, the discussion numbers of a user as SVG (options in [Metrics discussions card](cards/metrics/discussions.md)). Without it, the `/metrics` page. |
| `GET /metrics/followup` | With `username`, the state of issues and pull requests as SVG (options in [Metrics follow-up card](cards/metrics/followup.md)). Without it, the `/metrics` page. |
| `GET /metrics/gists` | With `username`, the gist numbers of a user as SVG (options in [Metrics gists card](cards/metrics/gists.md)). Without it, the `/metrics` page. |
| `GET /metrics/habits` | With `username`, the coding habits of a user as SVG (options in [Metrics coding habits card](cards/metrics/habits.md)). Without it, the `/metrics` page. |
| `GET /metrics/cards` | JSON with every metrics card and the options of those that are built. No API key needed. |
| `GET /themes?card=graph` | JSON with the themes of one card (`graph`, `languages`, `streak`, `stats`, `pin`, `gist`, `trophy`, `overview`, `activity`, `contributors`, `metrics_achievements`, `metrics_activity`, `metrics_calendar`, `metrics_code`, `metrics_contributors`, `metrics_discussions`, `metrics_followup`, `metrics_gists` or `metrics_habits`; `graph` when `card` is left out), used by that card's page. The graph lists `GRAPH_THEMES`. The languages card lists `LANGUAGE_THEMES`, the streak card `STREAK_THEMES` (167), the stats card `STATS_THEMES` (75) the pin card `PIN_THEMES` (75) and the gist card `GIST_THEMES` (75). The activity, contributors and overview cards list their own themes only. |
| `GET /healthz` | `ok`. |

## Errors

Errors are also SVG cards, with a status code:

| Status | Meaning |
| --- | --- |
| `400` | Bad parameter |
| `404` | Unknown user |
| `429` | GitHub rate limit |
| `503` | No token set on the server |
| `502` | Other GitHub failures |

## Caching

Successful responses are cached for 30 minutes (`Cache-Control: public, max-age=1800`). One GitHub request fetches a whole year for a user, so every `days` or `from`/`to` choice for that user is answered from the same cached data.

## Settings

All settings are environment variables:

| Variable | Default | Notes |
| --- | --- | --- |
| `PORT` | `5100` | |
| `REPOBEATS_TOKEN` or `GITHUB_TOKEN` | | Required. |
| `GITHUB_API_URL` | | For GitHub Enterprise Server. |
| `REPOBEATS_CACHE_SECONDS` | `1800` | |
| `GITHUB_TOKEN1`, `GITHUB_TOKEN2` | | Optional spare tokens for the trophy card. |

GitHub's GraphQL API refuses anonymous requests, so the server needs a token. A token with no extra permissions reads public profiles.

> The server will draw the public contributions of any username that visitors enter, using your token's rate limit (5,000 points an hour).

A `Dockerfile.server` is included.

## JSON endpoints

| Address | Returns |
| --- | --- |
| `GET /cards` | Every card: `id`, `name`, `route`. Needs a key. |
| `GET /themes?card=NAME` | The themes of a card. |
| `GET /locales?card=NAME` | The translated languages of a card. |
| `GET /arcade/games` | The arcade games: `id`, `name`, `description`, `options`. |
| `GET /arcade/options` | The options of the arcade card, for its page. |
| `GET /options?card=NAME` | `{"card", "options"}`: every option of the card with `name`, `type`, `default`, and `values` or `min`/`max`. `invalid` and `out_of_range` say what a wrong value does. Needs a key. |
| `GET /options?card=NAME&option=OPTION` | One option: `{"card", "option", "type", "default", ...}`. `option=theme` lists every theme with its colors, `option=locale` every language. Needs a key. |
| `GET /api/calendar?user=NAME` | The contributions of the last year: `user`, `name`, `from`, `to`, `total`, `days`. Needs a key. |

Add `format=json` to any card address, such as `/stats?username=NAME&format=json`, to get the data the card is drawn from. An error is then `{"error": "..."}` with the same status code. The data can hold more than the card shows, for example every contributor of a repository.

## API access

`/options`, `/cards`, `/api/calendar` and `format=json` need the key of a user on the allow list. The card images, the pages and the lists the pages read (`/themes`, `/locales`, `/arcade/games`, `/arcade/options`) stay open.

| Setting | Default | |
| --- | --- | --- |
| `REPOBEATS_API_KEYS` | | The allow list: `name:key,name:key`. Empty closes the API. |
| `REPOBEATS_API_KEY_MIN` | `24` | The fewest characters a key may have. |
| `REPOBEATS_API_RATE_LIMIT` | `60` | How fast calls come out of a user's funnel, per minute. |
| `REPOBEATS_API_QUEUE` | `20` | How many calls of a user the funnel holds. |

Make a key with `openssl rand -hex 24`, or in PowerShell `$b = [byte[]]::new(24); [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b); -join ($b | % { $_.ToString('x2') })`. Start with your own entry; to let someone else in, add `,theirname:theirkey` and restart. To remove them, delete the entry and restart.

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=graph&option=theme"
```

Adding users, making keys in different languages and calling from Postman are explained in [API keys](api-keys.md).

The header `X-API-Key: YOUR_KEY` works too. A call without a valid key gets `401`.

The rate limit works like a funnel, one for each user. Calls that arrive together are not refused: they wait inside and are answered one after another, one every `60 / REPOBEATS_API_RATE_LIMIT` seconds. When the funnel is full, the next call gets `429` with `Retry-After`. `x-ratelimit-remaining` is the room left. Keys and funnels are held by one server process.
