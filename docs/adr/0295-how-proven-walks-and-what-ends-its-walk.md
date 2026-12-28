# 0295: How `proven` walks, and what ends its walk

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin for Coord-core (#40995, #41002). Bob was away and may overturn it.

## What changed

- **Rule 9.7** says `proven` walks the zones in the order `jin.toml` declares them and meets a root it cannot list
  when the walk reaches it. That node is named once, by its listing's line, with no holds or not-proven line for its
  roots. A fault that leaves the walk able to go on does not end it, so a later node that does not hold still exits
  1. A store it cannot read, or being told to stop, ends the walk, and a node it had not reached is not named.

## Why

Listing stops rank by when they were met, and `proven` meets one when its walk reaches the root. So the walk's order
decides which line ends the call, and it was unstated. A store `proven` cannot read was said to end it, yet nodes the
walk never reached were still named after it, which no moment allows. A fault met first made a later node that does
not hold go unnamed, though a node that does not hold is exit 1 and outranks a tool fault.

## What it costs

Core's `proven` stops naming unreached nodes after a store cut, and goes on walking after a fault that does not end
the walk. The walk order and the one-line naming of an unlistable node are built.
