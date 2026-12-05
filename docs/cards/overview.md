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

## Advanced colors

`style_options` (a query string, or URL parameters on the server) sets the background and the color of single parts: `bg_color` (hex, `transparent` or a gradient such as `35,4158d0,c850c0`), `border_color`, `panel_color`, `title_color`, `text_color`, `muted_color`, `primary_color`, `secondary_color` and `tertiary_color`. See [Advanced colors](../themes-and-colors.md#advanced-colors). The web page has the same options in its Advanced section.

```yaml
    style_options: bg_color=35,4158d0,c850c0&title_color=ffffff
```

## Notes

- Uses **2** API requests, so it works well without a token on a single public repository.
- `period` has no effect on this card.
- The SVG contains the repository description, license and latest release tag. If the repository is private and you commit the SVG to a public place, those details become public. See [Tokens and privacy](../tokens.md#what-ends-up-in-the-svg).
