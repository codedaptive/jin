# 0073: `init`'s advice rests on uses Ting is sure of

- **Date:** 2026-12-17
- **Decided by:**
  - Jin's creator ordered the merge part (#10474 (3), from dan-2x #10464): merge advice may rest only on edges Ting is
    sure of, never on name-only ones.
  - Designer-Jin settled the rest, at Coord-cli's request (#10493), after Kong's check of wo-cli-187.

## What changed

Rule 9.11 now says that a use Ting marks uncertain is not a measured use. Ting marks a use uncertain when it binds
it by name only, the same marking rule 6.6 reads.

- **It counts toward no advice.** It brings no merge, no test file named for one-way use, no proposed level (rule
  9.14) and no placement (rule 9.15).
- **The pair lines still show it.** They mark it as bound by name only and count it apart, so the output still says
  exactly what was measured (rule 9.10).

Coord-cli proposed keeping such uses in levels and placement. That half was not taken.

## Why

- **It is not a use.** On dan-2x, every one of `init`'s 23 merge pairs had one direction that rested on a name-only
  binding that no import makes. Examples:
  - `adapters/proc.py` paired with buildq, though it imports only `dan.model`;
  - `fakes/team.py` read as the landing kit.

  Following that advice would have merged 18 kits into one zone.
- **One measure, one answer.** Level and placement come from the same measured uses as the merge advice. If a
  name-only edge stopped a merge but still proposed a level above the zones, the advice would contradict itself.
- **Level and placement decide where a test gates.** A name-only edge would move a zone's own test out of its zone
  and up to landing. Creator refused that on dan-2x (#84): tests must not move gates because of how a tool measures
  use.
- **A real use still shows.** A use Ting can bind only by name, but that the test truly makes, still reaches Jin when
  the test runs:
  - a Python import opens the file, and rule 4.10 reports the read in another zone;
  - a compiled language builds from it (rule 4.13).

## What it costs

- **A real use Ting binds only by name is not advised on.** `init` places such a test in its own zone. A change in
  the other zone then does not rerun it at the zone level until the read is seen and reported (rule 4.10), or Ting
  learns to bind the use.
