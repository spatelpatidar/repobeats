# Pin card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: pin` shows **one repository**: its name, description, main language, stars and forks. The layout, options and the 75 themes follow the pin card (`/api/pin`) of [github-readme-stats](https://github.com/anuraghazra/github-readme-stats) (MIT, see [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)).

<img alt="Pin card" src="../assets/pin-radical.svg">

<sub>Illustrative sample drawn from made-up data, not a real repository.</sub>

| Part | Where it comes from |
| --- | --- |
| Title | The repository name, or `owner/name` with `show_owner`. Cut at 35 characters. |
| Description | The repository description, wrapped to up to 3 lines of 59 characters. `:rocket:` style shortcodes become emoji. "No description provided" when there is none. |
| Language | The main language GitHub detects, with its GitHub color. Left out when there is none. |
| Stars, forks | The counts, shortened as `1.2k`. A count of 0 is left out, as in github-readme-stats. |
| Badge | `Template` for a template repository, `Archived` for an archived one. |

Only a **public** repository gets a card. A private repository gives the same "not found" error as a missing one, so a card on a public page cannot give away a private repository.

## Usage

Set `repo` and put the options in `pin_options` as a query string. No token is needed for a public repository, but without one GitHub allows 60 requests an hour per IP address, see [Tokens](../tokens.md).

```yaml
- uses: spatelpatidar/repobeats@main
  with:
    card: pin
    repo: spatelpatidar/repobeats
    theme: radical
    pin_options: show_owner=true&description_lines_count=2
    token: ${{ secrets.GITHUB_TOKEN }}
    filename: pin.svg
```

On the command line: `repobeats --card pin --repo spatelpatidar/repobeats --theme radical --pin-options "show_owner=true"`.

On the server: `/pin?repo=spatelpatidar/repobeats&theme=radical`, or `/pin?username=spatelpatidar&repo=repobeats` as in github-readme-stats. The page at `/pin` builds the URL and has three deployment options for the result: **Markdown**, **HTML** and **GitHub Actions**. The last one gives a ready workflow for `.github/workflows/pin-card.yml` that draws `pin.svg` every day and commits it.

The server also accepts `disable_animations=true`, the name github-readme-stats uses, next to `animate=false`.

## Options

| Option | Meaning | Default |
| --- | --- | --- |
| `theme` | One of the 75 themes, such as `radical`, `tokyonight`, `dracula`. `_` and case are forgiven (`github_dark` is `github-dark`). | `default-repocard` |
| `show_owner` | Show `owner/name` as the title | `false` |
| `hide_border` | Leave the border out | `false` |
| `description_lines_count` | Lines of description, 1 to 3. The card is 10 pixels higher per line. | as many as the description needs, up to 3 |
| `border_radius` | Corner radius, 0 to 50 | 4.5 |
| `locale` | Only `en` | `en` |
| `title_color`, `icon_color`, `text_color`, `bg_color`, `border_color` | Colors as hex (3, 4, 6 or 8 digits). `bg_color` also takes a gradient `35,4158d0,c850c0,ffcc70`. | the theme |

A wrong value is an error with a message (`invalid theme value nope: use default, default-repocard, ...`), where github-readme-stats ignores it.

## Differences from github-readme-stats

- The data comes from one REST request (`GET /repos/{owner}/{repo}`), not GraphQL, so a public repository needs no token.
- English only. The 40 translations of the `Template` and `Archived` badges are not included.
- Emoji shortcodes: about 70 common names are known, not the 1,500 of `emoji-name-map`. A shortcode that is not known is removed, as there.
- The footer is spaced by the width of what is actually shown. github-readme-stats measures the items before it leaves out a star or fork count of 0, so its spacing can be off when one is missing.
- `cache_seconds` is not read. The server keeps one fetch per repository for `REPOBEATS_CACHE_SECONDS`, and draws every theme and option from it.
