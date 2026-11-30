# Languages card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: languages` shows the languages of one repository, or of all the repositories a user owns, by bytes of code.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/languages-dracula.svg">
  <img alt="Languages card" src="../assets/languages-light.svg">
</picture>

## Two modes

| Mode | Set | Draws |
|------|-----|-------|
| Repository | `repo: owner/name` | The languages of that repository. |
| Profile | `user: name`, no `repo` | The languages added up over every repository the user owns. Forks are left out. |

On the server: `/languages?repo=owner/name` or `/languages?user=name`. The page at `/languages` takes either a username or `owner/repository`, and also a GitHub URL.

## Layouts

`layout=bar` (default) is a stacked bar with a legend. `layout=list` draws a row with a bar per language. `layout=donut` is a ring chart with the legend beside it.

## Options

Given as `languages_options` in the action (a query string), `--languages-options` on the command line, or as URL parameters on the server.

| Option | Meaning | Default |
|--------|---------|---------|
| `theme` | A theme of this card (its own list, `LANGUAGE_THEMES`) | `light` |
| `layout` | `bar`, `list` or `donut` | `bar` |
| `langs_count` | Languages shown, 1 to 20. The rest is grouped as "Other". | 8 for `bar`, 6 for the others |
| `hide` | Languages to leave out, comma separated | none |
| `exclude_repo` | Repositories to skip, comma separated (profile only) | none |
| `size_weight`, `count_weight` | How languages are ranked (profile only): `bytes^size_weight * repos^count_weight`. `1` and `0` rank by code size, `0` and `1` by number of repositories. | `1`, `0` |
| `custom_title` | Replaces the title | none |

`size`, `animate` and `colors` work as on the other cards.

## Usage

```yaml
# One repository
- uses: spatelpatidar/repobeats@v0.4.6
  with:
    repo: owner/name
    card: languages
    theme: dracula
    filename: languages.svg

# All repositories of a user
- uses: spatelpatidar/repobeats@v0.4.6
  with:
    user: octocat
    card: languages
    languages_options: layout=donut&langs_count=8&exclude_repo=old-site
    filename: top-languages.svg
```

## Notes

- A repository uses **1** API request and works without a token on a public repository (anonymous requests are limited to 60 per hour per IP address, see [Tokens](../tokens.md)).
- A profile reads `languages` for all repositories with GraphQL, 100 repositories per request and up to 10 requests, so it **needs a token** (`REPOBEATS_TOKEN` or `GITHUB_TOKEN`). Only the 1,000 most recently pushed repositories are counted.
- The language colors are the GitHub language colors. They stay fixed and are not changed by `colors`.
- `period` has no effect on this card.
- The profile design is based on the top-languages card of [github-readme-stats](https://github.com/anuraghazra/github-readme-stats) (MIT).
