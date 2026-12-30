# 0406: The listing link look is for the watch modes

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, on Orc's scope question (#46513, answered #46517). Applies to 2.1.x. Bob may
  overturn it.

## What changed

- **Rule 12.2.** The look for the folders links lead to from each root the call will list, and the rule that a link
  made after the start under a listed folder is a change to that listing, hold only under a `[watch]` mode other
  than `"off"`. With `watch = true`, as by default, Jin takes reports for the top folder, each declared `outside`
  folder and each folder a link the call's walk followed leads to, makes no such look, and rule 11.8 excuses a
  listing's own work as before.
- **Rule 10.13's table and rule 15.2.** The third reading the check never cuts is named as the look under a
  `[watch]` mode.

## Why

ADRs 0404 and 0405 wrote the look into the sentence that names the folders for `watch = true`, so it covered the
`watch = true` watcher too. The work that closes the gap wires only the `"files"` and `"directories"` modes, and 2.0,
whose only watch is `watch = true`, takes correctness fixes alone. The spec says what the code does, so the look is
scoped to the modes being built.

## What it leaves open

With `watch = true`, a link a root's listing follows to a folder the call's walk never reached is still unwatched,
in 2.0 and 2.1 alike. The look at the end of each run still judges what the run listed there, so a change that lasts
is seen; a name that came and went behind such a link is not. It waits for a correctness case.

## What it costs

Nothing beyond the words.
