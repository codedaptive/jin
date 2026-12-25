# 0250: A fault met after the bound does not outrank exit 5

- **Date:** 2026-12-25
- **Decided by:** Designer-Jin. Coord-runners asked (#31554) and the answer is #31557. It follows the 9.1 ruling
  (#31012, landed for Coord-cli #31309 in ae128eb5), which came after ADR 0140. Bob was away and may overturn it.

## What changed

- **Rule 10.3, closing sentence.** A tool fault the bound did not cause outranks exit 5 only when Jin meets it
  strictly before the bound passed. A fault met at that moment or later is named and logged (13.5), and the call
  still exits 5. This replaces ADR 0140's "whether it came before the bound passed or after". 9.1 has said the same
  since ae128eb5. This brings 10.3 into line with it.
- **Rule 10.3, same sentence.** It now says a listing or build that Jin first sees end after the bound is none of
  these. It is the bound's, nothing is taken from its exit, and so it names no fault. This is as cbb8df33 already
  ruled.
- **Rule 11.6, signal bullet.** A build or listing that Jin first sees end after the bound passed is the bound's and
  counts as work left (10.3), whatever ended it. That includes a signal Jin did not send. This is the same line 11.6
  already draws for anything that ends a build after a stop (10.10).

## Why

- **The spec said two things.** 9.1 ranked a fault only by whether it came strictly before the work stopped. 10.3
  still carried 0140's sentence saying "before or after". Coord-runners' reviewer and Kong each read a different
  rule. The later ruling governs (the spec's preamble), and two later 10.3 rulings already rely on 9.1's ranking:
  cbb8df33 for late-seen builds and ec0bcea2 for late Ting and git failures.
- **0140's worry is still met.** 0140 feared exit 5 would send the caller round the same command for ever. It does
  not. The repeat meets the same fault before its own bound, where the fault outranks exit 5 and the call exits 4 with
  its slower path. That costs one extra call, and only when a fault came after the work had already stopped.
- **The rule is the same for the signal and for the bound.** After either one, Jin is ending work, not doing it. A
  fault it meets then is part of the ending, so it is named and logged but does not outrank. 9.1 already said this
  for the signal before #31012.
- **A late-seen build exit is no answer.** Jin learns of an exit only when it looks. A build or listing whose end Jin
  first sees after the bound is work the bound left (10.3). Classifying its exit would turn the moment Jin happened
  to look into a verdict.

## What it costs

- **Code:** runners drops the classification it makes before cutting (`rebuild.rs`) and the output tail it prints
  when it cuts a build. A build or listing that Jin first sees end after the bound is cut. Lead work goes through
  Coord-runners (FF mltwrksy#2).
- **Callers:** a fault met only after the bound shows up as exit 4 one call later, not as this call's exit.
