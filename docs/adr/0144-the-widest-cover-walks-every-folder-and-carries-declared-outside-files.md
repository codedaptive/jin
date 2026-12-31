# 0144: The widest cover walks every folder and carries declared outside files

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12698 (decision widest-cover-new-folder-and-cargo-ignored, item 1) and
  Coord-runners' trace-fault-r findings (`cjin-execution/src/widest_cover.rs:5`, two at severity 2).

## What changed

- **Rule 11.5's bullet on a program whose inputs nothing tells** gains two lines about the result it keeps.
  - The result carries every declared `outside` file, as an untraced run does (8.5).
  - The result keeps the names in every folder of the repository, from the same walk a listing keeps under its root
    (11.6), with the same folders passed over. So a file added anywhere makes it stale, even in a folder that holds no
    file git tracks.

## Why

- **11.5 already promised this.** It said that "any change to the repository makes it stale". Two cases broke that
  promise:
  - a new file in a folder that holds no tracked file;
  - an edit to a declared outside file.

  Either can change what an unseen program does.
- **Both rules already exist, so the code needs no new ones.**
  - 8.5 says a run whose reads Jin cannot see carries every declared outside file. A program with unknown inputs is
    that case.
  - 11.6's folder walk, with its pass-over list, already keeps a listing honest against added files. Reuse it, never
    copy it (house design rule 1).
- **The pass-over list keeps the cost down.** It skips build output, Jin's state folder, Python caches and dot folders
  that hold no tracked file. Without it, every build would make the result stale.

## What it costs

- One walk of the repository's folders each time such a result is checked. These results are rare and short-lived:
  the next build Jin sees gives the program its usual cover.
