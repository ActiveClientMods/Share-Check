# Development

## What you need

- Windows 11 with the Microsoft C++ build tools
- [Bun](https://bun.sh) 1.5
- [Rust](https://rustup.rs). `rustup` installs the version in `rust-toolchain.toml` on the first build

`bun install` installs the tools and sets up the commit hooks.

## Project layout

```
src/                  the window, in Svelte. It only shows results
  main.ts             starts the interface
  App.svelte          the whole window
  components/         parts of the interface
  styles/             style sheets
src-tauri/            the app, in Rust
  capabilities/       what the window may use
  tauri.conf.json     the window, its security policy and the build
assets/icon.svg       the source of the app icon
tests/unit/           unit tests of the interface, in the same folders as the code they test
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
| `bun run test:rust` | Runs the Rust tests |

TypeScript stays on version 6 until `typescript-eslint` supports version 7.

## Comments

Every class, type, function, method and field has a comment that says what it does, also private ones. ESLint and Clippy check this.

## Commits and CI

A hook formats the staged files and stops the commit when types or lint rules fail. Another one rejects co-author lines.

`.github/workflows/ci.yml` runs all checks for every pull request and every push to `main`. The rules for `main` only allow changes through a pull request whose `ci` job passed. This also applies to admins.
