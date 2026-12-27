# Development

## What you need

- Windows 11 with the Microsoft C++ build tools
- [Bun](https://bun.sh) 1.5
- [Node](https://nodejs.org) 26 for the end-to-end tests and for compiling the messages. WebdriverIO doesn't run on Bun, and the message compiler isn't reliable on it
- [Rust](https://rustup.rs). `rustup` installs the version in `rust-toolchain.toml` on the first build

`bun install` installs the tools and sets up the commit hooks.

## Project layout

```
src/                  the window, in Svelte. It only shows results
  main.ts             starts the interface
  App.svelte          the whole window
  backend/            the one layer that talks to Rust, with types generated from the Rust types
  components/         parts of the interface that know nothing about files
  features/           what the user sees and does, one folder each: start, files, findings, pages, drop, footer and log
  log/                sends what the window logs to the log file
  paraglide/          the compiled messages, made by `bun run i18n`
  state/              what the window knows, in classes with runes
  styles/             tokens.css with all colours, sizes and times, and base.css for plain elements
messages/             the texts of the window, one file per language
project.inlang/       names the languages
scripts/              compiles the messages, draws the logo, collects licences and prepares releases
crates/checks/        all checks, in Rust. It knows nothing about the window
  src/registry.rs     which checks run for which kind of file
  src/report/         what a check can find, and where
  src/embedded.rs     checks photos and files inside other files
  src/pdf/            the checks of PDF files, and pictures of their pages
  src/office/         what Word, Excel and PowerPoint files have in common
  src/word/, excel/, powerpoint/   the checks of these files
  src/photo/          the checks of photos
  src/secrets/        finds secrets in logs, other texts and recorded web requests
crates/worker/        reads each file in a process of its own, with limits
crates/test-files/    builds the files that the tests check
src-tauri/            the app, in Rust
  src/checking/       checks files in the background
  src/intake/         how files get into the app
  src/log/            writes the log file
  src/pages/          gets pictures of pages for the window
  src/window.rs       opens the window and keeps WebView2 as quiet as it can be
  capabilities/       what the window may use
  installer/          what the installer does besides copying the app, and its picture
  tauri.conf.json     the window, its security policy and the build
  tauri.e2e.conf.json what the build for the end-to-end tests may do besides
assets/logo.svg       the logo, made by `bun run icon`
tests/unit/           unit tests of the interface, in the same folders as the code they test
tests/e2e/            end-to-end tests of the real app
tests/installer/      the test of the finished installer
```

## Commands

| Command | What it does |
| --- | --- |
| `bun run dev` | Starts the app and reloads it after changes |
| `bun run build` | Builds the app into `target/release` and its installer into `target/release/bundle/nsis` |
| `bun run licenses` | Collects the licences of all libraries in the app in `target/licenses.txt`, for the installer |
| `bun run release 1.1.0` | Prepares a release, see [Releases](releases.md) |
| `bun run i18n` | Compiles `messages` into `src/paraglide`. The result is committed |
| `bun run icon` | Draws the logo and makes the app icon and the picture in the installer from it. All are committed |
| `bun run lint` | Checks types, ESLint rules and formatting |
| `bun run lint:rust` | Checks the formatting of Rust code and runs Clippy |
| `bun run format` | Formats all code and fixes what ESLint can |
| `bun run test:unit` | Runs the unit tests of the interface |
| `bun run test:rust` | Runs the Rust tests and writes the types in `src/backend/generated` |
| `bun run test:e2e` | Builds the app with the test driver inside and runs the end-to-end tests |

TypeScript stays on version 6 until `typescript-eslint` supports version 7.

## Comments

Every class, type, function, method and field has a comment that says what it does, also private ones. ESLint and Clippy check this.

## Texts and design

Every text of the window is in `messages/en.json` and `messages/de.json`, in the same order. Run `bun run i18n` after a change. The window has the language of Windows, or English when there is no translation. The user can choose another one, which `src/state/language.svelte.ts` keeps. The messages read the language each time they are shown, so nothing has to be loaded again.

A text must therefore not be kept in a constant. Keep the function instead, as `labels.ts` does.

[Using Share Check](usage.md) describes what the app does and has to match it. [Design](../DESIGN.md) describes how the window looks and why. Components only use the tokens in `src/styles/tokens.css`.

## Test files

`crates/test-files` builds them in code, so everyone can see what is in them. They only hold invented names, numbers and addresses. Never add a real document.

## How covered text is found

`crates/checks/src/pdf/covered_text` goes through the painting instructions of each page in their order. It keeps every letter with its place and tests six points of it.

- An opaque shape or image that is painted later covers the points inside it. A letter is covered when all six points are, so several shapes can cover it together.
- A letter in the colour of its background counts as covered too. This finds black text on a black marker.
- An image of almost the whole page is a scan. The invisible text of a scan comes from text recognition and is only reported under a bar.
- When it isn't known what is behind a letter, for example an image or a gradient, nothing is reported.

## How secrets are found and kept

`crates/checks/src/secrets` reads texts in blocks of 1 MB, so a log can be of any size. Blocks overlap, so no secret is cut in two. Recorded web requests (HAR) are read one request at a time.

Four searches run over each block. When two find the same place, the first one counts:

1. Private keys
2. The headers `Authorization`, `Cookie` and `Set-Cookie`
3. Tokens that can be told by how they look, see `FORMATS` in `formats.rs`
4. Values with a name in front of them, such as `password=`

False alarms are bugs. `value.rs` says what is no secret: placeholders, words in a sentence, and types and names in program code. Pages and programs in recorded web requests are only searched for private keys and known tokens. A new rule needs an example in `crates/checks/tests/secrets.rs`.

A report never holds a secret, only its masked text and its number. The worker sends the secrets beside the report, the app keeps them until the file is checked again or removed, and the window gets a single one through `reveal_secret` when the user asks for it.

Tokens in tests are put together while they run, see `token` in `crates/test-files/src/text.rs`. GitHub would take whole ones for real and refuse the push.

## Commits and CI

A hook formats the staged files and stops the commit when types or lint rules fail. Another one rejects co-author lines.

`.github/workflows/ci.yml` runs all checks for every pull request and every push to `main`. The rules for `main` only allow changes through a pull request whose `ci` job passed. This also applies to admins.

A push to `main` with a new version also publishes a release, see [Releases](releases.md).

## End-to-end tests

The tests start the real app. A small WebDriver server is built into it for this, behind the Cargo feature `e2e`. CI checks that the release build doesn't contain it.

All test files share one app, which starts once. The window is reloaded before each file, so it starts without files.

Dropping files and opening menus use the real mouse and keyboard, so the tests take them over for a moment. The WebDriver server only simulates both inside the page, which can't show what the browser around it does. Don't use them while the tests run. When a test fails, a screenshot and the logs are in `tests/out`. CI attaches them to the run.

## How files get into the app

Files are dropped on the window, chosen in the dialog of Windows, or named when the app starts. All ways end in `src-tauri/src/intake`. Files that come before the window can show them wait there.

`kept_files.rs` remembers where each file is until the user removes it. The window only knows its number and name, and asks with the number to check a file again. A new check stops the one that still runs, and so does removing the file.

The installer adds the entry "Check with Share Check" to the Explorer menu, in the language of the installer. `src-tauri/installer/hooks.nsh` lists the kinds of files that get it. Windows 11 only shows it under "Show more options", as the first level needs a signed app.

Explorer starts the app once for each selected file. Only one app stays open: every later start hands its file to the first one and ends. This was measured with 100 files, which all arrive within about 3 seconds.

## Why each file has its own process

Files come from strangers, and one of them may be made to crash the app. So the app starts itself again as a worker for each file, see `crates/worker`. A worker gets the path, checks the file, answers and ends.

| Limit | Value | What the user sees otherwise |
| --- | --- | --- |
| Size of the file | 500 MB | The file is too large |
| Memory of a worker | 1.5 GB | The check stopped before its end |
| Time for a file | 1 minute | The check took too long |
| Workers at once | 4 | Further files wait |
| Findings in a report | 1000 | The report says that there are more |

Windows sets the memory limit and ends the workers when the app ends, also after a crash. A file that unpacks to more than fits into memory only stops its own worker. `bomb.pdf` among the test files does that.

A worker reads nothing before its limits are set, and its error messages are thrown away, as they can quote the file.

## How pages are shown

The window shows a picture of the page and never opens the file itself, so nothing in a file can run there. A worker draws it with `hayro`, within the same limits as a check. The picture stays in memory and is thrown away when another page is shown.

The report says where a finding is and how large its page is, both in millimetres. The window puts the frame there. A test draws pages in every rotation and checks that the frame and the bar are in the same place.

Drawing doesn't wait for files that are still checked. A new page stops the one that is still drawn.

## Log

[Logging](logging.md) says where the log is, what may be in it and how to write to it.

## Installer test

```
cargo run -p test-files -- tests/out/files
tests/installer/check-installer.ps1 -Installer <setup.exe> -Folder tests/out/files -File covered-name.pdf -ExpectedText 'Erika Muster'
```

It installs the app for the current user, runs the menu entry, reads the window and uninstalls the app. It stops when Share Check is already installed. CI runs it on every change to the code. The installer only downloads something when WebView2 is missing, which is part of Windows 11.
