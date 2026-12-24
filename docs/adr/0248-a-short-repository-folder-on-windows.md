# 0248: a short repository folder on Windows

- **Date:** 2026-12-24
- **Decided by:** Designer-Jin, answering Orc-Jin (#27892, my #27903). Corrected the same day after Coord-store's
  preflight (#27925, my #27928). The evidence came from runners (#27890) and from cli's triage of the Windows
  acceptance run (#27853).

## What changed

- **Rule 12.1 now spells the repository's names in the state folder.** The database is a file in the state folder,
  beside the repository's folder that holds its test builds. That is where the store already keeps it
  (`cjin-store-db` `store_path.rs:3-4`); the earlier text that put it inside a folder was wrong.
  - The file and the folder are both named by the first commit's full id.
  - **On Windows** both are named by the first 12 hex digits of that id.
- **The recorded id.**
  - The database records the full id.
  - A database that records none is adopted: the first call that writes to it records the id, and a call that only
    reads it checks nothing.
- **The check.** Only a short name is checked. When the database under it records another first commit, Jin uses the
  full-id names for both the file and the folder. Two repositories therefore never share a store.

## Why

- **The Windows linker failed for lack of room.** In the Windows acceptance run, `link.exe` failed with LNK1104 on
  output paths of about 270 characters, over the 260 that Windows allows by default.
- **Most of that path is Jin's own.** The 40-hex repository id is 41 characters of it, and the cargo work folder name
  was about 30.
  - Runners' short work-folder name saves 19 characters, which leaves about 251: little margin.
  - The short repository id saves 29 more, which leaves about 222.
- **Long-path handling is not the route.** It needs a machine setting (`LongPathsEnabled`) and every tool in the
  build to opt in. Jin must work alone on a plain machine (`product.md`: useful alone).
- **The name changes on Windows only.** macOS and Linux have no such limit to buy back. Renaming there would leave
  every existing store on disk unread and never removed: no Jin verb removes another folder, and ADR 0244 allows no
  migration or fallback for an earlier Jin. Windows has no team store today, only throwaway fixtures.
- **12 hex digits is 48 bits.** Two repositories on one machine almost never share it. The check against the recorded
  full id makes a clash safe when it does happen.
- **Why a full-id name is not checked.** A full id cannot belong to two repositories, so there is nothing to check.
  Checking it would also turn every existing store, none of which records an id, into another repository's store.
- **Why a store with no id is adopted.** Recording the id adds a record and changes none, so it is an ordinary write
  (rule 12.3). It also covers a call that crashed between creating the store and recording the id.
- **Why the file and the folder share one form.** The folder holds the test build caches (rule 11.10). The id recorded
  in the database guards both only when the two are named alike.

## What it costs

- **Cli:** the folder name, at `crates/cjin/src/context/mod.rs:82`.
- **Store:** the file name (`store_path.rs:3-4`), recording the full id on the first writing open, and the check for
  a short name.
- **Proof:** the Windows rows run on gammaAI (global rule 18).
