# Gist card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: gist` shows **one gist**: the name of its first file, its description, main language, stars and forks. The layout, options and the 75 themes follow the gist card (`/api/gist`) of [github-readme-stats](https://github.com/anuraghazra/github-readme-stats) (MIT, see [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)).

<img alt="Gist card" src="../assets/gist-radical.svg">

<sub>Illustrative sample drawn from made-up data, not a real gist.</sub>

| Part | Where it comes from |
| --- | --- |
| Title | The name of the first file, or `owner/file` with `show_owner`. Cut at 35 characters. |
| Description | The gist description, wrapped to up to 10 lines of 59 characters. `:rocket:` style shortcodes become emoji. "No description provided" when there is none. |
| Language | The language with the most bytes over all the files, with its GitHub color. `Unspecified` (grey) when no file has a language. |
| Stars, forks | The counts, shortened as `1.2k`. A count of 0 is left out, as in github-readme-stats. |

Only a **public** gist gets a card. A secret gist gives the same "not found" error as a missing one, so a card on a public page cannot give away a secret gist.

## Usage

Set `gist_id` (the hex string at the end of the gist URL, `gist.github.com/octocat/`**`bbfce31e0217a3689c8d961a356cb10d`**) and put the options in `gist_options` as a query string.

```yaml
- uses: spatelpatidar/repobeats@main
  with:
    card: gist
    gist_id: bbfce31e0217a3689c8d961a356cb10d
    theme: radical
    gist_options: show_owner=true
    token: ${{ secrets.GITHUB_TOKEN }}
    filename: gist.svg
```

On the command line: `repobeats --card gist --gist-id bbfce31e0217a3689c8d961a356cb10d --theme radical --gist-options "show_owner=true"`.

On the server: `/gist?id=bbfce31e0217a3689c8d961a356cb10d&theme=radical`. The page at `/gist` builds the URL and has three deployment options for the result: **Markdown**, **HTML** and **GitHub Actions**. The last one gives a ready workflow for `.github/workflows/gist-card.yml` that draws `gist.svg` every day and commits it.

The server also accepts `disable_animations=true`, the name github-readme-stats uses, next to `animate=false`.

## Token and the star count

GitHub's REST API does not give the number of stars of a gist, only GraphQL does. So:

- **With a token** (`token:` in the Action, `REPOBEATS_TOKEN` or `GITHUB_TOKEN` on the server) the card has the stars and the exact number of forks. Two requests are made: one REST request for the files and description, one GraphQL request for the counts.
- **Without a token** the card is still drawn, from the one REST request, but it has **no star count**, and the fork count is the number of forks the REST answer lists. Without a token GitHub also allows only 60 requests an hour per IP address, see [Tokens](../tokens.md).

If the GraphQL request fails, the card is drawn without the counts rather than failing.

## Options

| Option | Meaning | Default |
| --- | --- | --- |
| `theme` | One of the 75 themes, such as `radical`, `tokyonight`, `dracula`. `_` and case are forgiven (`github_dark` is `github-dark`). `light`, the default `theme` of the Action, is read as `default`. | `default` |
| `show_owner` | Show `owner/file` as the title | `false` |
| `hide_border` | Leave the border out | `false` |
| `card_height` | Card height in pixels, 100 to 1000. The card is as tall as its text needs when left out. It can be made up to 10 pixels lower than that, and no lower, so the footer never runs into the description. The footer stays at the bottom edge, so extra height opens up between the description and the footer. A value that is not a number is ignored. | as tall as the text needs |
| `border_radius` | Corner radius. Anything that is not a number of 0 or more is ignored. | 4.5 |
| `locale` | Checked against the 46 languages of github-readme-stats (`en`, `de`, `pt-br`, ...). The gist card has no translated text, so it changes nothing there either. | `en` |
| `title_color`, `icon_color`, `text_color`, `bg_color`, `border_color` | Colors as hex (3, 4, 6 or 8 digits). `bg_color` also takes a gradient `35,4158d0,c850c0,ffcc70`. A value that is not a color is ignored. | the theme |

As in github-readme-stats, a wrong number or color does not stop the card: it is drawn with the default, so an image in a README does not break over a typo. A wrong `theme` or `locale` is an error with a message.

## Differences from github-readme-stats

- The original asks GraphQL for `viewer.gist`, so it can only draw gists of the **token's own account**. Here the gist is read by id from the REST API, so any public gist works, and the owner is shown from that answer.
- A secret (unlisted) gist is refused. The original draws the viewer's own secret gists.
- Without a token the card has no star count (see above). The original always needs a token.
- The default theme is `default`, as in the original. The pin card uses `default-repocard`.
- `cache_seconds` is not read. The server keeps one fetch per gist for `REPOBEATS_CACHE_SECONDS`, and draws every theme and option from it.
