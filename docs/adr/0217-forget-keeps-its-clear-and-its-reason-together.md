# 0217: forget keeps its clear and its reason together

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#23669), on Orc-Jin's #23666 (fact 6ef14c2b). This overrules Orc's pick (a).

## What changed

- **Rule 9.27.** New paragraph. `forget` clears and stores its `--because` reason (the finding `show` prints, rule
  9.28) in one write to the store, so both are kept or neither is. When that write fails, nothing is forgotten. The
  call ends as the tool fault `store-not-ready` (exit 4) with `store not ready, nothing forgotten: <reason>`, and the
  slower path is the same command once the store is ready (rule 7.8).
- **Rule 9.7, wording (#23659).** `proven` also ends as `store-not-ready` (exit 4) when it cannot read the store
  (rules 7.8 and 12.3). If it has already found a node that does not hold, it still exits 1 and names the fault before
  its last line (rule 9.1). Rules 12.3 and 9.1 already said this; 9.7 named only exits 0 and 1.

## Why

- **A tool fault should mean nothing changed.** Under (a), `forget` would exit 4 after the clear was already kept.
  Repeating the command would then say there is nothing to forget and exit 0, and the reason would never be stored.
  `show` would never say why the result was cleared. With one write, the exit-4 call has changed nothing, so the same
  command really is the way on, as rule 7.8 says, and `forget` stays safe to repeat.
- **The store already gives one write.** Each database write runs its block as one transaction. `forget` made two
  writes only because the clear and the note were separate store calls.

## What it costs

The store takes the reason with the clear, on both stores, and `forget` makes one write instead of two
(`crates/cjin/src/verbs/forget.rs:86-87`). Cli had started on (a) and builds (b) instead.
