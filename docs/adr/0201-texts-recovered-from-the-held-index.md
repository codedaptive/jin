# 0201: Spec texts recovered from the held index

- **Date:** 2026-12-21
- **Decided by:** Designer-Jin, from rulings to the lanes between 2026-12-17 and 2026-12-21. The ruling numbers are
  given with each item below. Bob approved landing the held set on 2026-12-21 (creator #19893).

## What changed

- **Rule 5.10:**
  - A run whose lines cannot be told apart from a helper's gives no clear result (#19573).
  - Under Cargo's harness, a test failed only on exit 101 with a summary that says so (#19651, #19653). A
    `harness = false` target is listed terse and judged as the harness is (#19735).
  - A pytest pass stands only when the process exit agrees (#16547).
  - A failure reported clearly before a limit stop is kept (#19737, #19741).
- **Rules 9.6 and 4.24:**
  - The row fields `why` (always present) and `reason` (#16560).
  - `why` holds short prose, at most 10 reasons, then `and <n> more` (#16649, #16971).
  - A test left alone is not counted as answered (#16486).
  - The text form of a ran line (#16560).
- **Rule 9.3:** the default-base sentence sits on its own line, as quoted, with no full stop (#16801).
- **Rule 9.4:** `--plan` exits 4 where `prove` would stop for Ting or the store, following ADR 0195.
- **Rule 3.12:** removing the declaration line is a change at each level the file newly belongs to (#16200). A kept
  placement answers when only the declaration line is stale (#15781).
- **Rule 7.1:** Ting ships no declaration library yet, so Jin's own one reader reads the line (#15962).
- **Rule 7.6:** a listing answers only as rule 11.6 lets it (#16535).
- **Rule 7.8:** the order of the wide run with no Ting installed (#15957, #16004, #16010, #16024).
- **Rule 10.7:** `--jobs` never sets how a build compiles (#16851).
- **Rule 4.8:** a receipt that rests on a result no longer stored does not answer (#16350).
- **Rule 4.9:** a Cargo workspace with a member manifest left out is left out (#16910).
- **Rule 9.13:**
  - `listing-incomplete` is given only when nothing more specific was met (#16264).
  - A sparse `init` names the roots and manifests it cannot see, and exits 0 (#16901, #16949).
- **Rule 9.26:** whether a test is in product code is read per file (#16610).
- **Rule 9.27:** a record `forget` cannot read is named once and left (#16664).
- **Rule 12.3:** when the store cannot say what a record holds, the record is missing and is never passed over
  (#16504, #16526, #16569, #16657).
- **Rule 11.6:**
  - The gone-file look names every recorded reader, at its newest code (#16793).
  - A failed Cargo build is kept in `prove` and in listing only (#16463).
- **Rule 11.7 and 13.1:** `--locked` applies where `Cargo.lock` is tracked, and the new tool fault `lock-stale` covers
  a lock Cargo would have to change (#15881, #15889, #16178).

## Not landed here, and why

- **Held with the ten joins Bob has not released.** These texts were written into those joins, or rest on them:
  - the 11.10 layout, cache provenance and kept binary (spec-working-folder-bound);
  - `show <id> --json` and the `skip_id` row field (spec-show-result-id);
  - the doc-test binaries (spec-doc-test-build);
  - the 11.5 tracer texts (spec-nested-trace): arguments-only programs, the run root and exec, the programs a run
    built, an unseen run, learned programs, the untraced line, "no tool link" in 9.5 and 9.8, and the owner build of
    a program a test starts;
  - a test whose file no stored run names (spec-unplaced-test-level).
- **Held for Bob, since no text was ever drafted:**
  - **The full run replaces earlier results** (#15528, #16037, #16100, #16359). Writing it means deciding how it meets
    5.4 ("never reruns a test whose stored result holds") and 5.7 ("trusts only a complete receipt").
  - **The `tests-for` reasons for files and tests not known** (#15474, #15980, #16368, #16412). 9.26 has no base
    text for these reasons, and their first reason word was `store-unusable`.
  - **A repository with no tracked `Cargo.lock`** waits on J-NO-CARGO-LOCK.
- **Already landed, or replaced by ADRs 0195 to 0200:**
  - the read budget and slow store;
  - retention by five codes and the skip retention slots;
  - `store-unusable`;
  - the Swift build in the checkout;
  - the settings digest;
  - the 10.6 bound qualifier;
  - left-out targets and their folders;
  - a partial receipt's measure;
  - output cutting;
  - a wide restart (there is no restart now).
- **Interface lines, not spec:** typed outcomes, the damaged outcome, the needs-features map, the store-error split,
  and the build-cache paths of the time.

## Why

The index was rebuilt from a lost task list. Landing a line that rests on a join Bob has not released would put spec
text ahead of the text it depends on. Writing a rule nobody drafted would be a new decision, which is Bob's to make.
Everything else lands, so the spec matches what the lanes were told and have built.
