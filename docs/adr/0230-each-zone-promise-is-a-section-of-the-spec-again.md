# 0230: each zone's promises are a section of the spec again, starting with the procedure's

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #25032. This is the fix-forward for finding
  mulsrymlntynpluqurpwtntnptyzmyyz#1: a public procedure shape changed with no written promise. It records decision
  #23340 (b). Where promises live is Bob's rule, through creator #9696 (ADR 0064).

## What changed

- **New section 15, "What each zone promises the others".**
  - ADR 0064 put each zone's promises in the spec. The specification rebuilt on 2026-12-15 dropped that section, so
    it comes back at the end of the spec, where no section number that other documents cite moves.
  - Names and signatures stay Ting's to show from the code (ADR 0064).
- **Rule 15.1, the procedure's promise to the program.**
  - A proof hands back what the call did together with how it ended, on every ending, an error included: the tests
    it launched and stopped and the faults it met, summed over every attempt the proof made inside the call.
  - The program decides the bound line, work left and no progress from what the call did, never from how it ended
    alone.
- **Wording, no behaviour change.**
  - Rule 7.7: an unreadable part of a split leaves the answer not whole. For a question that picks tests it makes Ting
    not ready. For a placement question, each name it may hold is cut short and unplaced (#25029).
  - Rules 7.7 and 8.4: a name that is not valid UTF-8 is shown with its invalid bytes escaped, so two such names are
    never shown alike. What a result carries, and what tells two paths apart, use the bytes (#24991, #25029).

## Why

- **The program builds on this guarantee and nothing wrote it down.** In #23340 (b) the procedure began handing back
  what the call did on every ending. Before that, an attempt that ended on an error lost its counts, so a call that had
  launched tests could read as no progress (rule 10.5). The cli zone relies on the counts arriving with the error.
  ADR 0064 makes the spec the one place that says so.
- **The wording settles two questions the lanes asked** (#24988, #25023): what an unreadable part of a split means,
  and how a name that is not valid UTF-8 is shown.

## What it costs

Nothing in what Jin does. A zone that changes what it hands to the zone above changes rule 15 in the same change.
