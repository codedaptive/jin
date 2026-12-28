# 0326: A full run that ends early says its reason once

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-cli (#42462, #42578) and Orc-Jin (#42615, after Kong's check of cli's
  squash f8713afd). Bob may overturn it.

## What changed

- **Rule 5.5:** the size line says a full run's `--because` reason. A full run that ends before its size line was
  said, on any ending, a tool fault included, says the reason once as a finding, `full run: <because>`, in the text and
  in `--json`.
- **Rule 13.2's feedback table:** a row for that finding.

## Why

5.5 said a full run is said with its reason, and 13.2 says feedback is printed whatever the call's exit. The reason
was printed only inside the size line, so a full run that ended on a listing, prepare or store fault before that line
never said it. The ruling in #42578 read the two rules together; this writes the result where a builder looks for it.

Where the finding prints among the others needs no new text: 13.2 already orders the text as each finding in the order
`--json` gives them, then the ending lines.

## What it costs

Nothing beyond the one finding, which a call that said its size line never prints.
