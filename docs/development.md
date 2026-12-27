# Development

## What you need

- Windows 11 with the Microsoft C++ build tools
- [Bun](https://bun.sh) 1.5
- [Node](https://nodejs.org) 26 for the end-to-end tests, as WebdriverIO doesn't run on Bun
- [Rust](https://rustup.rs). `rustup` installs the version in `rust-toolchain.toml` on the first build

`bun install` installs the tools and sets up the commit hooks.

## Project layout

```
src/                  the window, in Svelte. It only shows results
  main.ts             starts the interface
  App.svelte          the whole window
  backend/            the one layer that talks to Rust, with types generated from the Rust types
  components/         parts of the interface
  state/              what the window knows, in classes with runes
  styles/             style sheets
src-tauri/            the app, in Rust
  src/intake/         how files get into the app
  capabilities/       what the window may use
  tauri.conf.json     the window, its security policy and the build
  tauri.e2e.conf.json what the build for the end-to-end tests may do besides
assets/icon.svg       the source of the app icon
tests/unit/           unit tests of the interface, in the same folders as the code they test
tests/e2e/            end-to-end tests of the real app
```

## Commands

| Command | What it does |
| --- | --- |
| `bun run dev` | Starts the app and reloads it after changes |
| `bun run build` | Builds the app into `target/release` |
| `bun run lint` | Checks types, ESLint rules and formatting |
| `bun run lint:rust` | Checks the formatting of Rust code and runs Clippy |
| `bun run format` | Formats all code and fixes what ESLint can |
| `bun run test:unit` | Runs the unit tests of the interface |
| `bun run test:rust` | Runs the Rust tests and writes the types in `src/backend/generated` |
| `bun run test:e2e` | Builds the app with the test driver inside and runs the end-to-end tests |

TypeScript stays on version 6 until `typescript-eslint` supports version 7.

## Comments

Every class, type, function, method and field has a comment that says what it does, also private ones. ESLint and Clippy check this.

## Commits and CI

A hook formats the staged files and stops the commit when types or lint rules fail. Another one rejects co-author lines.

`.github/workflows/ci.yml` runs all checks for every pull request and every push to `main`. The rules for `main` only allow changes through a pull request whose `ci` job passed. This also applies to admins.

## End-to-end tests

The tests start the real app. A small WebDriver server is built into it for this, behind the Cargo feature `e2e`. CI checks that the release build doesn't contain it.

Dropping files uses the real mouse, so the tests take it over for a moment. Don't move it while they run. When a test fails, a screenshot and the logs are in `tests/out`. CI attaches them to the run.
