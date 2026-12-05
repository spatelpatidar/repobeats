# Languages card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: languages` shows the languages of one repository, or of all the repositories a user owns, by bytes of code. Its look, layouts, options and themes follow the top-languages card of [github-readme-stats](https://github.com/anuraghazra/github-readme-stats) (MIT).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/languages-dracula.svg">
  <img alt="Languages card" src="../assets/languages-light.svg">
</picture>

The images above are samples.

## Two modes

| Mode | Set | Draws |
|------|-----|-------|
| Repository | `repo: owner/name` | The languages of that repository. |
| Profile | `user: name`, no `repo` | The languages added up over every repository the user owns. Forks are left out. |

On the server: `/languages?repo=owner/name` or `/languages?user=name`. The page at `/languages` takes either a username or `owner/repository`, and also a GitHub URL.

## Layouts

| `layout` | Looks like | Default languages |
|----------|------------|-------------------|
| `normal` (default, also `list`) | A bar and a percentage for each language | 5 |
| `compact` (also `bar`) | One stacked bar, the languages in two columns under it | 6 |
| `donut` | A ring on the right, the languages on the left | 5 |
| `donut-vertical` | A ring on top, the languages under it | 6 |
| `pie` | A pie on top, the languages under it | 6 |

Percentages are shares of the languages shown, so they add up to 100%. There is no "Other" group.

## Options

Given as `languages_options` in the action (a query string), `--languages-options` on the command line, or as URL parameters on the server. Names match github-readme-stats.

| Option | Meaning | Default |
|--------|---------|---------|
| `theme` | A theme of this card, see [Themes](#themes) | `default` |
| `layout` | See the table above | `normal` |
| `langs_count` | Languages shown, 1 to 20 | by layout |
| `hide` | Languages to leave out, comma separated | none |
| `hide_progress` | Compact layout without the bar and without percentages | `false` |
| `stats_format` | `percentages` or `bytes` | `percentages` |
| `card_width` | Width in pixels, 280 to 1000 | 300 |
| `hide_title`, `hide_border` | Leave the title or the border out | `false` |
| `border_radius` | Corner radius, 0 to 50 | 4.5 |
| `title_color`, `text_color`, `border_color` | Hex colors that replace the theme's | theme |
| `bg_color` | A hex color, `transparent`, or a gradient `angle,hex,hex[,hex[,hex]]` | theme |
| `custom_title` | Replaces the title | none |
| `exclude_repo` | Repositories to skip, comma separated (profile only) | none |
| `size_weight`, `count_weight` | How languages are ranked (profile only): `bytes^size_weight * repos^count_weight`. `1` and `0` rank by code size, `0` and `1` by number of repositories. | `1`, `0` |

`animate` and `colors` work as on the other cards. `size` has no effect here: use `card_width`.

## Themes

The card has its own theme list, `LANGUAGE_THEMES` in `src/card/languages/theme.rs`. It is the theme list of github-readme-stats (about 70 themes), so `radical`, `tokyonight`, `dracula`, `gruvbox`, `shadow-red` and the rest work. Ids are lowercase with `-` where github-readme-stats has `_`, and `_` is accepted. The themes with a gradient background are left out. The old names `light`, `github-dimmed` and `tokyo-night` still work. `/themes?card=languages` lists them all, and a theme added to `LANGUAGE_THEMES` shows up on the page with no other change.

## Usage

```yaml
# One repository
- uses: spatelpatidar/repobeats@v0.4.6
  with:
    repo: owner/name
    card: languages
    theme: radical
    filename: languages.svg

# All repositories of a user
- uses: spatelpatidar/repobeats@v0.4.6
  with:
    user: octocat
    card: languages
    languages_options: layout=compact&langs_count=8&exclude_repo=old-site
    filename: top-languages.svg
```

## Notes

- A repository uses **1** API request and works without a token on a public repository (anonymous requests are limited to 60 per hour per IP address, see [Tokens](../tokens.md)).
- A profile reads `languages` for all repositories with GraphQL, 100 repositories per request and up to 10 requests, so it **needs a token** (`REPOBEATS_TOKEN` or `GITHUB_TOKEN`). Only the 1,000 most recently pushed repositories are counted.
- The language colors are the GitHub language colors. They stay fixed and are not changed by `colors`.
- `period` has no effect on this card.
- The card is drawn in the fonts `Segoe UI`, `Ubuntu` and `Sans-Serif`, whichever the viewer has, like github-readme-stats.
