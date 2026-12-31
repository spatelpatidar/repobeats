# Metrics code card

[← Back to README](../../../README.md) · [All docs](../../README.md)

`card: metrics_code` shows a snippet from a recent commit of a GitHub user, a port
of the code plugin of [lowlighter/metrics](https://github.com/lowlighter/metrics).

<img alt="Code snippet card, default theme" src="../../assets/metrics-code-default.svg">

<img alt="Code snippet card, dracula theme" src="../../assets/metrics-code-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: octocat
    card: metrics_code
    metrics_code_options: lines=20&languages=rust
    filename: metrics_code.svg
    output_action: commit
```

On a server: `/metrics/code?username=octocat`. Every option can be tried on the
`/metrics` page. More steps are in [examples/metrics/code.yml](../../../examples/metrics/code.yml).

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `theme` | `light` | An [overview card theme](../../themes-and-colors.md). |
| `lines` | `12` | Lines of the diff shown, 1 to 60. |
| `days` | `14` | Oldest push in days, 0 for any age. |
| `languages` | | Comma separated, such as `rust,python,typescript`. |
| `skipped` | | Repositories to leave out, `name` or `owner/name`. |
| `authoring` | | Commit names or emails, besides your login, that are you. |
| `hide_border` | `false` | No border. |
| `visibility` | `public` | Action and CLI only. `all` also uses private repositories. |

## What is never shown

This card puts source code on display. By default it asks GitHub whether the
repository is public before reading a commit. It leaves out `.env`, key, lock,
minified and vendored files, and any file whose diff or commit message looks like
it holds a token or password. That check is a best effort, not a secret scanner:
do not rely on it, and do not use `visibility=all` with code others may not see.

## Which snippet

Only your own commits are used, not merges. The choice changes once a day, as long
as your pushes do not change. A file whose diff fits in `lines` is preferred,
otherwise the start of a longer one is shown. When nothing can be shown, the card
says so.

## Differences from the plugin

GitHub events no longer list commits, so they are asked for, for up to 8 pushes.
`load` is not needed, `days` starts at 14 instead of 3, `lines` stops at 60, the
pick is daily instead of random, and organizations and repository mode are not
supported.
