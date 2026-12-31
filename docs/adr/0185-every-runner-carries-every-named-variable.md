# 0185: Every runner carries every named variable

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13316 (pytest, 57152e89). It takes runners' option (a), and removes
  the pytest sentence from rule 8.6.

## What changed

- **Rule 8.6, "What a result carries."** Every runner carries every variable named under `caller_env`. The sentence
  that let a runner carry only the names it saw a test look up, naming pytest, is gone.

## Why

- **The narrowing is only sound if Jin changes the test's environment.** pytest's runner (`environment.py`
  `observe_session`) removes the named session variables from the environment and puts each one back only when
  Python asks for it by name. Otherwise a child process, or C code calling `getenv`, would read a variable unseen, and
  a change to it would never make the result stale. Keeping it out of their reach means a program the test starts
  sees a different environment from the caller's. The test can then pass under Jin and fail outside it, or the other
  way round. Rule 8.6 says the test runs with the caller's values.
- **The result could never hold.** The looked-up names were stored as read rows. The store compares `caller_env`
  through its own rows only, so the store never matched those results and they ran again on every call.
- **One rule.** Cargo and Swift already carry every name. The repository chose each name, and rule 8.6 says every
  listed name counts.

## What it costs

A listed name that changes with each login, such as a session socket, makes every result carrying it stale when it
changes, under pytest as under Cargo. A repository that does not want that does not list the name.
