# Logging

Share Check writes one log file on your computer. It is never sent anywhere. "Open log" in the window opens it.

The file is `%LOCALAPPDATA%\io.github.activeclientmods.sharecheck\logs\share-check.log`. When it reaches 1 MB, a new one starts. The four newest older files stay next to it, as `share-check.1.log` to `share-check.4.log`.

## What is in it

- When the app started, and its version
- How many files were added. Each file only has a number
- How the check of a file ended: its kind and how many findings, or why it failed
- Mistakes of the app, with the place in the code

## What is never in it

- Names and folders of files
- What is in a file, such as text, metadata and secrets

This is why some entries say little:

- Messages of libraries are left out, as they can quote a file. Only `share_check`, `worker` and `window` may write, see `WRITERS` in `src-tauri/src/log/mod.rs`.
- The message of an uncaught error is left out for the same reason. Its kind and its place in the code are kept.
- What a worker prints about a crash is thrown away.

An end-to-end test checks files and looks for their names and content in the log.

## How to write to it

In Rust, use the macros of `tracing`. In the window, use LogTape with a category that starts with `window`:

```ts
getLogger(["window", "files"]).info("Shows {count} files", { count });
```

Only levels from `info` on are written.

| Level | When |
| --- | --- |
| `info` | Something that usually happens |
| `warn` | A file could not be checked, or something is wrong but the app goes on |
| `error` | The app made a mistake |

An entry has the time in UTC, the level, the part of the app, a message and values:

```
2026-12-27T08:12:04.512038Z  INFO share_check::checking: Checked a file number=3 kind=Pdf findings=2
```
