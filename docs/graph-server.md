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
| `GET /themes?card=graph` | JSON with the themes of one card (`graph`, `languages`, `streak`, `stats`, `pin`, `gist`, `trophy`, `overview`, `activity` or `contributors`; `graph` when `card` is left out), used by that card's page. The graph lists `GRAPH_THEMES`. The languages card lists `LANGUAGE_THEMES`, the streak card `STREAK_THEMES` (167), the stats card `STATS_THEMES` (75) the pin card `PIN_THEMES` (75) and the gist card `GIST_THEMES` (75). The activity, contributors and overview cards list their own themes only. |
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
