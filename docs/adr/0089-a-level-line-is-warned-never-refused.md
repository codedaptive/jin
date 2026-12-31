# 0089: A level line is warned, never refused

- **Date:** 2026-12-18
- **Decided by:** Bob, as house rule 3 ("only a failing test or a failing build may stop work"; the full text is
  `~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`). Jin's creator passed it on (#11184) with this
  item as a fast fix. Designer-Jin wrote the rules below from it.
- **Bob's words this applies:**
  - "Every refusal has a slower path. … No level line: run the file at every level and warn."
  - "Rules about form (level lines, comment rules) warn and count; they never refuse."

## What changed

- **Rule 3.5.** An undeclared test file runs at every level and is warned about, never refused.
  - In a zone, its tests are tests of that zone at the lowest level. They are also tests of the repository node at
    the lowest level above the zones.
  - In no zone, they are tests of the repository node at the lowest level above the zones.
  - A result of such a test covers what a result at each of those levels covers.
  - Each run that selects one names it once, with the line to add.
- **Rule 3.6.** A declared word not in `levels` is read as no declaration, so the file runs as rule 3.5 says. The
  warning names the word and the listed words.
- **Rule 3.7.** A new or changed declared file in which the runner lists no test is named with its causes and fixes,
  as before, but as a warning.
- **Rule 3.10.** A zone level on a file in no zone runs as an undeclared file in no zone does, and is warned about.
- **Rules 3.11, 4.6 and 9.26** follow these rules.
- **Rule 1.6** now allows running more where a rule names a slower path in place of a refusal.
- **Section 13.** Four refusal rows become feedback rows.
- **Rule 14.5** records what was removed.

## Why

- **A form rule never stops work.** A missing or wrong level line says nothing about whether the code works. Refusing
  for it stopped proofs, and landings with them. On the same day it held moot's staged landing (Orc-Jin #11063) and
  Jin's own procio zone, whose 15 test files were then declared by hand (creator #11028).
- **Every level, by the levels it already has.** A level covers every level before it. A test of the lowest level in
  its zone therefore runs in every zone-level proof. A test of the lowest level above the zones runs in every proof
  above them. Two places give "every level" without running a test once per level: a stored result that holds
  answers in both places (rule 5.4).
- **Why the repository node too, and not the lowest level alone.** An undeclared test may reach across zones. As a
  zone test only, it would sit behind its zone's receipt (rule 4.8). A change in another zone would then never make a
  proof above the zones run it again, and its old pass would stand for code it never ran on. As a test of the
  repository node it is picked there, as any test above the zones is.
- **The widest cover.** Jin does not know the test's level, so its result goes stale at the soonest point any level
  would make it stale. It can run more often, never less. A missing level line never counts as a pass.
- **A wrong word or a misplaced zone level is the same case.** It is a declaration Jin cannot use, so it takes the
  path of no declaration.
- **A declared file with no tests has nothing to run.** The slower path is the warning alone. The file's tests, if it
  has any, are already missing from every run, and the warning still says why.

## What it costs

- An undeclared test runs in zone proofs even when it is really a test across zones, and its result goes stale on
  changes in any zone it reaches.
- A level list with no level above the zones gives an undeclared file in no zone nowhere to run. It is named and left
  out, and the receipt is partial.
- Nothing forces a declaration any more. The warning and the count are the only push, as for a test written inside a
  product file (rule 3.8).
