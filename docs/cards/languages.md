# Languages card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: languages` shows the language breakdown of a repository by bytes of code.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/languages-dracula.svg">
  <img alt="Languages card" src="../assets/languages-light.svg">
</picture>

## What it shows

A stacked bar and a legend of the 8 largest languages. Everything else is grouped as "Other".

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0.3.0
  with:
    repo: owner/name
    card: languages
    theme: light
    filename: languages.svg
```

## Notes

- Uses **1** API request, so it works well without a token on a single public repository (anonymous requests are limited to 60 per hour per IP address, see [Tokens](../tokens.md)).
- The language colors are the GitHub language colors. They stay fixed and are not changed by `colors`.
- `period` has no effect on this card.
