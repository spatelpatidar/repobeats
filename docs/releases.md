# Releases

[← Back to README](../README.md) · [All docs](README.md)

Releases are automatic. The `version` in `Cargo.toml` decides what is released when a pull request is merged into `main`. There is one branch and no tags to make by hand.

| `version` in `Cargo.toml` | Release | Git tag | Docker image tags | GitHub Release |
| --- | --- | --- | --- | --- |
| `0.4.0-beta.1` | pre-release | `v0.4.0-beta.1` | `0.4.0-beta.1`, `v0.4.0-beta.1`, `beta` | marked **Pre-release** |
| `0.4.0` | stable | `v0.4.0` | `0.4.0`, `v0.4.0`, `v0`, `latest` | marked **Latest** |

A pre-release never moves `latest` or `v0`, so people on `@v0` only get stable releases. Other suffixes work too: `0.4.0-rc.1` is a pre-release with the image tag `rc`.

## Workflow

1. Work on a feature branch. When you want to publish a beta, change the version to `0.4.0-beta.1` in `Cargo.toml` and update the lock file with `cargo build`. Commit both files.
2. Merge the pull request. A pre-release and a `beta` image are published. Try it with `uses: <owner>/repobeats@v0.4.0-beta.1`.
3. For more betas, raise the number (`0.4.0-beta.2`) in the next pull request.
4. To ship, open a pull request that sets the version to `0.4.0` (and updates `Cargo.lock`). When it merges, the stable release and the `latest` image are published.

If a merged pull request does not change the version, the tag already exists and nothing is released. Documentation and showcase changes do not run the workflow at all. Add `[skip release]` to a commit message to skip it on a code change.

## What each run does

- Runs `cargo fmt --check`, `clippy` and `cargo test --locked`. A failure stops the release, and `--locked` also fails when `Cargo.lock` does not match the version.
- Builds and pushes the Docker image to `ghcr.io/<owner>/repobeats`.
- Creates the tag. The tagged commit carries an `action.yml` pinned to that image, and no extra commit lands on `main`.
- Creates the GitHub Release with generated notes.

The version must look like `0.4.0` or `0.4.0-beta.1`. `0.4.0.beta` is not valid in Cargo. If a run fails after the version check, fix the problem and use **Actions, Release, Run workflow** to retry the same version.

## One-time setup

- After the first release, open the package on GitHub (your profile, Packages, `repobeats`, Package settings) and set visibility to **Public**. Workflows can only pull the image anonymously if it is public.
- If your organization restricts workflow permissions, allow **Read and write permissions** under Settings, Actions, General.

## Which version to use in your workflow

| Reference | Follows |
| --- | --- |
| `@v0` | The newest stable `0.x` |
| `@v0.4.1` | Pins one stable release |
| `@v0.5.0-beta.1` | Tries a beta |

If you use another owner or name, change the `image:` line in `action.yml` and the `uses:` lines in the README and the examples. See [CONTRIBUTING.md](../CONTRIBUTING.md) for the pull request steps and [BUILD_AND_TEST.md](../BUILD_AND_TEST.md) if you are new to Rust.
