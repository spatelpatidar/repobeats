# Metrics contributors card

[← Back to README](../../../README.md) · [All docs](../../README.md)

`card: metrics_contributors` shows who authored the commits of a repository, or of
a range of it, a port of the contributors plugin of
[lowlighter/metrics](https://github.com/lowlighter/metrics).

<img alt="Contributors card with commit counts, default theme" src="../../assets/metrics-contributors-default.svg">

<img alt="Contributors card with categories, dracula theme" src="../../assets/metrics-contributors-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.GITHUB_TOKEN }}
    card: metrics_contributors
    metrics_contributors_options: base=v1.0.0&contributions=true
    filename: metrics_contributors.svg
    output_action: commit
```

Without `repo`, the card draws the repository the workflow runs in. On a server:
`/metrics/contributors?repo=owner/name`. Every option can be tried on the
`/metrics` page. More steps are in
[examples/metrics/contributors.yml](../../../examples/metrics/contributors.yml).

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `theme` | `light` | `light` is the look of the plugin, without background or border. Another [overview card theme](../../themes-and-colors.md) colors it. |
| `base` | first commit | Count only the commits after this commit, tag or branch. |
| `head` | default branch | Count the commits up to this commit, tag or branch. |
| `ignored` | | Comma separated logins or commit emails to leave out, such as `dependabot[bot]`. |
| `contributions` | `false` | Show the number of commits of each. |
| `limit` | `100` | Contributors shown, 1 to 100. The rest are counted as "and N more". |
| `sections` | `contributors` | `contributors`, `categories` or both, drawn in that order. |
| `categories` | see below | `Name:glob\|glob;Name:glob`, at most 8 names and 24 patterns. |
| `hide_border` | `false` | No border. |

## Categories

With `sections=categories` the card groups the contributors by the files they
changed. Each file counts for the first category with a matching pattern. `*` and
`?` stay inside one folder, `**` crosses folders, and letter case is ignored.

The default is `📚 Documentation:README.md|docs/**;💻 Code:source/**|src/**;#️⃣ Others:**`.

In a URL, write `+` as `%2B`, `&` as `%26` and `#` as `%23`.

## What is read

Commits are read 100 at a time, at most 1,000; a longer history says "latest" on
the card. Each picture is one more request to GitHub's image server. Categories
read the files of the newest 50 commits that are not merges, one request each, so
use a token for them. Commits whose email belongs to no GitHub account are not
counted.

On a server only public repositories are drawn. The Action and the CLI draw the
repository you name, private ones included.

## Differences from the plugin

The repository is not cloned, so categories look at the newest 50 commits instead
of the whole history. `head` is the default branch instead of `master`,
`categories` is a short text instead of JSON, `Others` matches files in every
folder, and `limit` is new.
