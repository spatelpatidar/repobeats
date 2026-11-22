# Tokens and privacy

[← Back to README](../README.md) · [All docs](README.md)

## Which token do I need?

| Case | Token |
| --- | --- |
| Public repository | None needed, but anonymous requests are limited to 60 per hour per IP address. Pass `secrets.GITHUB_TOKEN` to avoid that. |
| The repository running the workflow, public or private | `${{ secrets.GITHUB_TOKEN }}` is enough. |
| Profile graph (`card: graph`) | Always required, GitHub's GraphQL API refuses anonymous requests. `${{ secrets.GITHUB_TOKEN }}` or a personal access token with no extra permissions reads public contributions. |
| A different private repository | A personal access token stored as a repository secret. Fine-grained: read-only access to **Contents**, **Issues**, **Pull requests** and **Metadata** on that one repository. Classic: `repo` scope. |

The token is passed to the Action through an environment variable and only used for `GET` requests.

## What ends up in the SVG

Counts, the GitHub login (or commit author name) of the top contributors, and for `overview` the repository description, license and latest release tag.

If the repository is private and you commit the SVG to a public repository, those details become public. Commit it to a private repository, or keep it as a workflow artifact, if that matters.
