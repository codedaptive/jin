# 0166: Declared environment variables count

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12947 (decision env-fault-rerun, creator #12946, Tao G7 blocked). It
  takes option (a) with the declared list only.

## What changed

- **Rule 2.8 has a new optional key, `env`.** It names the environment variables whose values count.
- **New rule 8.6.** Every result and receipt carries the value of each named variable at the start of its run. A
  result whose variables differ from the call's does not hold.
  - An unset variable is compared as unset, and being set is a change.
  - A result recorded before a name was declared carries no value for it, so it does not hold.
  - Jin keeps a digest of each value, never the value, and never prints one.
  - Undeclared variables never count.

## Why

- **The variable is a real input, and Jin had no way to see it.** Tao's test failed because `TAO_TEST_ADVISORY_DB`
  was unset. Setting it changed nothing Jin compares, so the stored plain failure held for good. Under rule 5.4 that
  is correct, and there was no way out.
- **This is the `outside` rule again.** Rule 8.1 makes a file outside the repository count only when it is declared.
  A variable is the same kind of input: outside the code, and invisible unless the repository names it. The declared
  form also covers a value that changes, not only one that gets set.
- **Why every test carries every declared variable:** Jin cannot see a variable being read. `getenv` is no system
  call the tracer sees, so this is 8.5's untraced case: when Jin cannot see which inputs a run used, it carries all
  the declared ones. A short list keeps the cost small.
- **Why a digest:** variables hold tokens and paths. The store and the output must never hold a secret.
- **Why not (b), letting `forget` clear a plain failure:** rule 5.4 says Jin has no option that forces a rerun of a
  result that holds, and 9.27 refuses a plain failure for that reason. A forgotten failure would also come back the
  same way the next time the environment drifted. A declaration fixes the cause once.
- **Why not (c), an error judged by the failure's text:** Jin never judges by text, and the text says nothing when a
  value changes but stays set.
- **Tao now:** declare `TAO_TEST_ADVISORY_DB` under `env`. Every stored result then lacks its value, so each test
  runs once at its next selection, and from then on a change to the variable reruns them. A missing toolchain is
  already an error (tool not found), which `forget` clears (9.27).

## What it costs

- A change to one declared variable reruns every test in the repository, not only the tests that read it. The list
  is meant to stay short. If that cost bites, a later rule can scope a variable to a zone.
