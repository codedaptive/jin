# 0334: A listing gives the moment it was met

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, on Orc-Jin's note (#42938, set prebuild-met-order-set). Bob may overturn it.

## What changed

- **Rule 15.11:** with a root's listing, listed or not, the runner gives the moment it was met: under Cargo, the end
  of the build the listing needs; otherwise the end of the listing. A runner that keeps no moment gives none, and the
  procedure ranks that stop by the moment it received the listing.

## Why

Rule 9.1 ranks the stops a call meets by the moment each was met (ADR 0293). Only the runner knows when its listing's
build or listing ended; the procedure learns of it later. Runners now give that moment through their interface, and
core reads it, which makes it a promise between two zones that belongs in section 15.

## What it costs

A runner that gives no moment has its listing stop ranked a little later than it was met.
