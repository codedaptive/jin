# 0084: Ting never stops a proof

- **Date:** 2026-12-18
- **Decided by:** Bob, at 10:4x on 18 December, after Astra's and Fable's reviews (in
  `~/dev_docs/code-chi.ai/work/`: `REVIEW-jin-ting-astra-2026-12-18.md` and `REVIEW-jin-ting-fable-2026-12-18.md`, on
  the brief `BRIEF-jin-ting-dependency-2026-12-18.md`). Jin's creator passed the decision on (#11033): "Ting may make
  a run smaller but must never stop a proof." Designer-Jin wrote it into the spec and settled the points the decision
  left open, marked `answer` in the spec and listed below.
- **Replaces** the refusal and the exit 4 that rules 7.7 and 7.8 gave a proof for Ting's state (ADR 0078). `init`
  keeps them.

## What changed

- **A proof never waits on Ting, and is never refused for Ting's state (rule 7.7).** `prove`, with or without
  `--plan`, asks Ting once at the start whether its index of this folder is ready, and waits at most 10 seconds. It
  never asks Ting to catch up and never waits for a build. Ting is not ready when it is missing, too old, silent, or
  says its index is missing, incomplete, stale, still building or queued. It is also not ready when a later question
  fails, is cut short, comes back as plain text or takes more than 60 seconds. Ting's state never gives exit 3 or
  exit 4.
- **When Ting is not ready, the proof runs wide (rule 7.8).**
  - It visits each zone holding a changed file, and every zone when a shared zone holds one.
  - Each test's result is taken to cover its whole zone with the shared zones, and a test above the zones covers
    every zone. So every test at each level up to the one asked runs there, unless its stored result was recorded on
    the current content of all of that.
  - At a level above the zones, the repository's tests run the same way, and no zone's receipt answers for them
    (rule 7.3 with no answer).
  - Jin decides once per run, before any test launches. It never mixes Ting's picks with the wide set.
  - The report says `full set, Ting not used: <reason>`, before the run and in its last line. `--plan` does the same.
  - A wide run's exit code, receipts and report mean what a picked run's do. Bob: a full-set proof passes every gate
    at every level.
  - Jin stores each wide run with its reason, and `show` prints the count, by reason.
- **Declarations are read through the declaration library (rules 3.1, 7.1, 7.2, 7.5, 7.6).** This is a small library
  that Ting owns and Jin links. It reads a test file's `codechi:test` line and finds where a listed test is declared.
  Jin no longer asks Ting's index for either. A test the library cannot place is "a test Jin cannot place". The spec
  no longer says the cause is Ting's index, nor points `init --undeclared` at `ccting grep` (rule 9.21).
- **No graph or index inside Jin (rule 7.1).** Beyond the declaration line and the declared names, Jin parses no
  source, and it builds and keeps no graph or index of its own.
- **Rule 1.6 has no text of its own here** (amended 18 December, after house rule 3). The level-line fast fix (ADR
  0089) wrote 1.6 so that Jin takes any slower path a rule names in place of a refusal. Rule 7.8 names the wide run,
  and rule 14.1 points at both.

## Why

- **Ting's answer only makes a run smaller.** A proof over a wider set of tests is still a true proof on this code. So
  a missing answer from Ting is a reason to run more, never a reason to stop (Fable's review).
- **The stop was built in, not only a bug.** Every request folder is fresh, so even a correct Ting is "not ready" on
  first use. One installed Ting serves every team. Ting's own fix had to pass through Jin while Ting was broken. On 18
  December, 3.1 of 50 slot-hours went to waiting for Ting inside held slots, and team Ting had 0.1 hours of passing
  proofs (the brief).
- **The declaration line needs no index.** It is one comment line before the first line of code. One reader in one
  library, used by both tools, follows the house rule: the lowest library, reached through its interface, never
  duplicated.
- **A graph inside Jin was rejected.** It would need parsing and resolving across Ting's languages: a second index
  and a second builder, with the same fresh-folder problem, and two answers from one library (both reviews).

## What the designer settled

- **The bounds.** 10 seconds for the readiness call, and 60 seconds for each later question. A late answer makes the
  run wide, so the bounds cost time, never a wrong proof. Without a bound on later questions, a silent Ting would
  hold a proof with no `--within` forever, and end one under `--within` in exit 4 (rule 10.5).
- **All of Ting's questions come before the first launch.** That is what "decide once per run" needs, and the size
  line (rule 9.3) already needs the whole selection before the run.
- **A wide run keeps rules 5.4 and 4.18.** It never reruns a result that holds on its wider cover. It is not a full
  run (rule 5.5): it stays inside the zones the change touches, and a person still asks for a full run with
  `--full --because`. Astra's review asked for both.
- **The library always, not only when Ting is down.** Two readers of one line could give two answers. One path also
  means Ting's state never changes a test's level.
- **Other verbs.** `proven`, `tests-for`, `new-test`, `forget` and `show` ask Ting nothing. `init` is not a proof: it
  drafts from Ting's measures and has nothing wider to fall back on. So it keeps the catch-up, the 30 seconds, exit 4
  and the refusal it had.
- **Undeclared test files in a wide run** (rule 3.5; amended 18 December, after house rule 3). Under ADR 0089 an
  undeclared test file runs at every level and is never refused. So in a wide run it runs as any test of its zone and
  of the repository node does, and nothing is refused or left out for want of Ting. An earlier text here had new or
  edited ones refuse and the rest left out; house rule 3 replaced that.
- **Files no runner covers** (rule 11.9). In a wide run, what a wide result covers stands for Ting's reach. Otherwise
  a file only Ting's reach shows covered would be refused because Ting was down.

## What it costs

- **Wide runs take longer, and hold slots longer.** The flow review found a proof is mostly a cold compile, which
  selection does not save. Until builds share a cache, a wide run on a large zone holds its slot longer.
- **A broken Ting stops no one, so it can go unnoticed.** The count that `show` prints, by reason, is how team Ting
  hears of it. Passing the count to Ting's team is the orchestrator's job (rule 1.4: Jin names no owner).
- **A change to a shared zone, with Ting down, runs every zone's tests.** Narrowing that to the zones the build
  manifest says depend on it was left for later, if this proves slow (Fable's decision 2b).

## How to tell it works

Before rollout (Bob): switch Ting off, then show that an edit to a shared zone still catches a failing test in a zone
that uses it.
