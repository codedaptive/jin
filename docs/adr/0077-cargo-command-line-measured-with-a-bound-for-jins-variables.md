# 0077: A Cargo command line is measured with an upper bound for the variables Jin adds

- **Date:** 2026-12-17
- **Decided by:** Designer-Jin, at Orc-Jin's request (#10578, decision needed jin cargo-env-bound). It follows Kong's
  review of runners req168 (sev 2, fix-forward).

## What changed

Rule 10.9 now says what "measured rather than counted" measures:

- the bytes of the command line, with the environment the run is given, against the limit the platform sets;
- the variables Jin adds at launch, which are not known before then, through an upper bound that is never below what
  Jin adds.

## Why

- **"Measured rather than counted" was written against counting names.** Swift gets lists of at most 100 names. A
  Cargo file run keeps every name in one process until the bytes reach the platform's limit, and on macOS and Linux
  that limit counts the environment too. A margin was never against the rule. Undercounting is.
- **The bound fails safe.** The failure rule 10.9 guards against is a command line the system refuses (ruling 86). A
  bound that never undercounts can only split a file one run early, near the limit, which the output reports. It
  never fails a run.
- **Exposing the child's prepared environment before launch costs more than it gains.** `cjin-tracer` prepares the
  environment after planning. Moving that step forward is an interface change across zones, and all it buys is a
  split that is exact to the byte instead of a little early.

## Who keeps the bound

This is structure, not behaviour, so it is in this record and not in the spec.

- **The tracer owns the bound.** The variables are added by the code that prepares the child's environment, so that
  code says how large they can be. It says so through its interface, and its contract suite proves the prepared
  environment never adds more (house rules 2, 4 and 6).
- **The runner must not keep its own number.** A number kept in the Cargo runner describes the tracer's internals from
  outside. It would go stale without anyone noticing the day the tracer adds a longer variable, and command lines
  would then fail at the edge.
- **Until then the runner's number stands.** req168 goes on with its fixed bound (10,750 bytes on macOS). Moving the
  bound to the tracer is a fix-forward in the tracer's zone.

## What it costs

- **A file can split one run early.** When its command line comes within the bound of the platform's limit, it splits
  though the real environment would have fitted.
