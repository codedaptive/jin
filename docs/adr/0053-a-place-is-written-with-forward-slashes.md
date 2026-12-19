# 0053: A failing test's place is written with `/` on every platform

- **Date:** 2026-12-11
- **Decided by:** Designer-Jin, while the owner is away, on the cli lane's question (#8882, wo-cli-152, acceptance item 7 on
  Windows). The cli lane picked `/` and proposed doing it in the cli where the receipt is built. This ADR confirms `/`
  and puts the work in the runner.

## What changed in the spec

Section 7, the `tests` part of a receipt:
- The file path in a failing test's place is written with `/` between its folders, on every platform.
- On Windows the runner turns each `\` in the path part of the place into `/`. Cargo's `src\lib.rs:5:9` is recorded as
  `src/lib.rs:5:9`.
- The rest of the place stays as the tool printed it, and so does the message.
- On other platforms a `\` is a character of the file's name and stays.
- A place in the `flaky` list is written the same way.

## Why

A receipt travels between platforms, and its other paths (the covered paths, the cover) are already written with `/`.
A receipt made on Windows and read on macOS should name the same file the same way. Acceptance item 7 lists each
failing test's place, and a test of it should not need a different answer per platform.

The runner does it, not the cli. Each tool prints its place in its own form: cargo writes `path:line:column`, and
another tool may join a path to a test's name or give no path at all. Only the runner that reads a tool's output
knows which part of its place is a path. If the cli did it, it would have to know every runner's place format, or it
would change a `\` that is not a separator.

Only Windows is changed, because elsewhere a `\` can be part of a file's name.

## What it costs

A Windows user sees `/` in a place where their tool printed `\`. Windows accepts both in a path, so the place still
names the file.
