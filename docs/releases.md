# Releases

GitHub builds and publishes each release from a tested commit of `main`. Nobody uploads files by hand.

## Make a release

1. On a branch from an up-to-date `main`, run `bun run release 1.1.0`. It sets the version in `Cargo.toml` and starts the notes in `docs/releases/1.1.0.md` with the pull requests since the last release.
2. Fill in the notes. CI fails while a `TODO` is left in them.
3. Open a pull request named "Release 1.1.0" and merge it.

The push to `main` runs all checks once more. The job `installer` builds the installer, installs it, checks files with it and uninstalls it. When all checks pass, the job `publish` takes this installer, checks its checksum, creates the proof of origin, and publishes the release with the installer, `SHA256SUMS` and the notes. A push with a version that has a tag already publishes nothing.

Versions follow [Semantic Versioning](https://semver.org). Those before 1.0.0 are marked as pre-releases.

## What protects a release

- Only the job `publish` may write to the repository. It runs no code of the project or its libraries.
- Releases are immutable. GitHub locks their files and tag, so a mistake needs a new version.
- A rule stops all `v*` tags from being moved or deleted.
- [Installing Share Check](install.md#check-the-download) explains how to check a download.

## When the job `publish` fails

Run the failed job again. It deletes the draft that it left. When the tests fail on `main`, nothing is published. Fix the problem in a new pull request, and the merge tries the same version again.
