# Overview card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: overview` is a snapshot of a repository's vital signs.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/overview-nord.svg">
  <img alt="Overview card" src="../assets/overview-light.svg">
</picture>

## What it shows

Stars, forks, open issues, watchers, license, main language, last push, latest release and the repository description.

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0.3.0
  with:
    repo: owner/name
    card: overview
    theme: nord
    filename: overview.svg
```

## Notes

- Uses **2** API requests, so it works well without a token on a single public repository.
- `period` has no effect on this card.
- The SVG contains the repository description, license and latest release tag. If the repository is private and you commit the SVG to a public place, those details become public. See [Tokens and privacy](../tokens.md#what-ends-up-in-the-svg).
