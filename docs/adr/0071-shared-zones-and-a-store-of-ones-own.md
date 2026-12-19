# 0071: Shared zones, and a store of one's own

- **Date:** 2026-12-17
- **Decided by:** Jin's creator, in #10475, from Dan2x's question #10467. Designer-Jin wrote the text and settled the
  points the ruling left open, which are marked below. The owner may overturn any of it.

## What changed

- **A zone may be shared.** Rule 2.10 is new. In `jin.toml`, `shared = true` on a `[[zone]]` table declares a zone
  that holds what other zones are written against: data types, interfaces and stand-ins. An implementation is never
  put in a shared zone. Jin reads no source code, so it takes the declaration as written.
- **Using a shared zone keeps a test in its zone.** A test that uses a shared zone's code stays in its own zone at its
  own level, and never moves above the zones. `init` does not count such a use when it proposes a level or places a
  file (rules 9.14 and 9.15). It never advises a merge with a shared zone, and never names a test file for using one
  (rule 9.11). A read of a shared zone's file is never reported as a read of another zone (rule 4.10).
- **A change in a shared zone reaches its users' tests through Ting.** A zone holding a test that Ting reaches from a
  changed file of a shared zone is touched by the change (rule 6.2), and that test is selected as any test Ting
  reaches is (rule 6.4). Rules 5.2 and 5.3 name this as the one way a change in one zone reaches another zone's tests
  at a zone level.
- **Settled by the designer: the receipt and `--zone`.** The ruling did not say how a zone's receipt sees a shared
  change, or what `--zone` does on a shared zone:
  - Every zone's receipt stores and compares the hashes of the shared zones' files with its own (rules 4.8 and 6.3),
    and its tests' results cover the shared files they reach or read (rules 4.10 and 4.11). Otherwise step 1 of the
    procedure (rule 5.1) would trust the user zone's receipt, because its own code did not change, and the test Ting
    reached would never run.
  - `--zone` naming a shared zone also visits the zones its change touches. Otherwise a shared zone's lane would land
    a change without the tests it reaches, and they would run first in another zone's gate, against that zone's
    change.
- **The store's folder is documented.** Rule 12.1 now says what the program already does:
  - A repository is known by its first commit, so its clones, worktrees and request folders on one machine share one
    database.
  - The state folder is `ccjin` under `$XDG_STATE_HOME` (when absolute), else `~/.local/state/ccjin/`.
  - `CJIN_STATE_DIR` names another state folder.
  - A team, or a line of a repository whose branches have parted, may keep a store of its own this way, and two stores
    share nothing.
  - The variable is renamed with the command when `cjin` becomes `ccjin`.

## Why

- **Shared zones.** With one zone per kit, a kit's own tests import the model's data types and the fakes' stand-ins.
  Ting reports those imports as uses of other zones. `init` put such tests above the zones, which moved them from the
  request and zone gates to landing. On dan-2x that was 357 tests, about 4 in 10 of Dan's. Creator would not move where
  tests gate because of how a tool measures use (dan-2x creator #84). The house design rule gives the same answer: a
  unit test reaches the levels below through interfaces and stand-ins, and that is not a test across zones.
- **The users' tests still gate.** A test that stays in its zone must still see the shared code change under it, or
  it stops gating silently. That is the failure creator ruled out.
- **The store.** dan-1x, dan-2x and the live Dan checkout are clones of one repository, so they share one store. Each
  line's picks and failed listings reached the others (creator #10457). Creator told dan-2x to keep its own store for
  good, since the two lines have parted. The variable was in the binary and in no document.

## What it costs

- **A shared change makes every zone's receipt stale.** Every zone's receipt holds the shared zones' files. A zone
  the change does not touch is not visited, but `proven` reports it as not holding until it is next proved. That
  prove runs only the tests Ting reaches from the changed shared files, which may be none.
- **Jin trusts the declaration.** A zone declared shared that holds an implementation keeps tests of real code inside
  other zones. Jin cannot tell, because it reads no source.
- **Stores do not share results.** A line with its own store records its results again as its changes need them. A
  result recorded in one store never answers for the other.
