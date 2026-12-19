# 0100: Read every line of a Cargo test listing

- **Date:** 2026-12-18
- **Decided by:** the owner, from the nextest study he commissioned. Astra 6.3 designed it and Fable 5.2 reviewed it over
  three rounds, ending with no disagreement, checked at Jin 4dcb5b7a (creator #11556; moot e46baa13). Designer-Jin
  wrote it into the spec.

## What changed

New rule 11.11. Under Cargo, Jin reads both terse listings of a test binary, the ordinary one and the one with
`--ignored`, and accounts for every line:
- a `: test` line names a test, and a `: benchmark` line a benchmark, which Jin does not run;
- a test in the `--ignored` listing is ignored, counted once and placed as any other test;
- an empty name, a repeated name, a disagreement about a name's kind, or any other line makes that binary's listing
  unknown. The binary is named with the offending line, and rule 11.6 applies to it as to one file pytest cannot
  collect. The rest of the root runs.

Rustdoc's listing keeps its own format.

## Why

Dropping a line Jin does not know can make a test vanish from a proof without a word. At 4dcb5b7a
`cjin-runner-cargo/src/cargo_list.rs:9-16` drops unfamiliar lines and names listed only as ignored. Keeping the fault
to its binary lets the rest of the root go on.

## What it costs

Custom harnesses must list in libtest's terse form. A root can hold a failed binary listing beside listings that
worked.
