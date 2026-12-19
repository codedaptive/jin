# 0141: `init` on a failed build is a stop

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12662 (decision acceptance-spec-conflicts item 1, from cli #12657). It
  takes Orc's pick.

## What changed

- **Rule 9.13** says that a root whose build fails is not an incomplete listing. It is a stop, as it is for every
  verb: `init` exits 1 with the build's errors and writes nothing.

## Why

- **13.1 has one rule for all verbs.** Only a failing test or a failing build stops work. A failing build says
  something about the code, which a tool fault (exit 4) by definition does not. 11.6 already makes a failed build a
  stop for `prove`, `proven` and `--plan`.
- **`listing-incomplete` is for a listing that is short for the tool's own reasons.** The cli acceptance rows read
  9.13 as covering failed builds too, and that reading is the conflict this ADR settles.
- **The slower path would have been wrong.** "The same command once the runner lists its tests whole" tells the user
  to wait for the tool. The real fix is in the code, and only exit 1 with the build's errors says so.

## What it costs

None.
