# 0285: Watching for changes, and the Ting wait's parts

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin (#38619, #38633, #38643, #38660, #38677). Bob was away and may overturn it.

## What changed

- **Rule 7.7** gives the parts of the Ting wait's bound line by dotted path, one for each pending count above zero, a
  part with no field Jin judges by named whole, in the order the Not yet bullet names them, and never a part Jin does
  not judge readiness by.
- **Rule 11.6** says a dot file is never passed over, a name is a dot folder by the latest kind Jin saw for it in
  the call, a report with no kind changes nothing, and a name made and gone before Jin saw its kind is no dot folder;
  the other names it passes over go by name or path.
- **Rule 12.2** says Jin learns of changes during a run from the system's reports for the top folder, each declared
  `outside` folder and each folder a followed link leads to, and a call that cannot get them ends as `cannot-watch`.
- **Rule 13.1** adds the tool fault `cannot-watch`.
- **Rule 15.2** promises that reports name each path as its row does, made by the one function that writes the rows,
  with the kind when the system gave one.

## Why

ADR 0284 made a name that comes and goes during a run a change, which only a report can show, so where reports come
from, how they name a path and what a folder Jin cannot watch does had to be said. A failed watch of the top folder
already ended at exit 4 with no reason or slower path. ADR 0283's "the order this rule judges them" was read as no
order at all.

## What it costs

Core keys reports under each declared folder in the `outside` row form and keeps the latest kind seen; cli watches
each declared folder and followed link target and gives `cannot-watch` for the top folder as well; runners count an
`outside` row changed on a report at or under its name; edges orders the Ting wait's parts by the Not yet bullet.
