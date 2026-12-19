# 0184: Tool versions belong to the root, and every build asks first

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13309 (runner-tool-versions, 1c5e84df). It amends ADRs 0152 and
  0154. Items 2 to 5 take runners' picks. Item 1 does not.

## What changed

Rule 12.5's tool-version bullets:

- **Per root.** The versions belong to each root, not to the runner. That covers asking, saving, and which results
  version retention removes. A call removes older-version results only for a root whose versions it learned in full,
  and only that root's results. A root the call did not build counts against nothing.
- **Every build asks first.** Cargo and Swift ask before any build of a root, in any call, `init`'s build and a
  listing's build included. A call that builds nothing for a root asks nothing for it.
- **Saving** stays limited to a call that saves a result.
- **One `rustc -vV` per root per call** gives both the versions and the host platform.
- **pytest's versions** come from what Jin records inside the run, not from the header.

## Why

- **Item 1: init asks too.** ADR 0154 made the version question the check that the tool is there, so that a missing
  toolchain is `tool-failed` and never a failed build, which would be a false stop (house rule 3). `init` treats a
  failed build as a stop (ADR 0141), so leaving `init` out brings back the exact false stop 0154 removed. "Only in a
  call that saves" (ADR 0152) was about keeping calls that build nothing free of new processes. A call that builds
  is not such a call, and one question beside a build costs nothing that matters. The two rules were about different
  things: asking guards the build, and saving feeds retention.
- **Item 2: a listing's build asks.** The same reasoning. A listing that answers from the store builds nothing and
  asks nothing.
- **Item 3: per root.** Roots can pin different toolchains. Versions held per runner would make a root pinned to an
  older toolchain look "older" every time another root ran, and retention would remove its results for a version
  that never changed for it. That is the partial-versions mistake ADR 0152 guarded against, one level up.
- **Item 4: one question.** The host platform asked from Jin's own folder can name a different toolchain than the
  root's, and dropping its failure hides the same missing tool the version question reports.
- **Item 5: the run's own record.** The spec named pytest's header for its cost (none). A quiet run prints no
  header. The record Jin writes from inside the run costs nothing either, and it reads the interpreter that actually
  ran.

## What it costs

One version question per root per call that builds that root.
