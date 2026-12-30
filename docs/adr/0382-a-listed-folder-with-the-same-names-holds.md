# 0382: A listed folder whose names still give the digest holds

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#45640, Orc #45636). It is a 2.0 correctness fix: the rule in ADR
  0381 broke 14 runner contract rows. Bob may overturn it.

## What changed

- **Rule 12.2, a folder the run listed.** When the folder's names as now listed give the stored digest, the folder
  has not changed. Its change time and the run's evidence do not matter then.
- **When the names differ,** the folder has changed unless the run made or removed a name there and the start
  names, with those names left out, give the digest.
- **An untraced run** keeps every listed folder whose names are the same. Only a folder whose names differ leaves
  it not kept.
- **Rule 15.2.** The end look bullet says the same.

## Why

ADR 0381 described the compare as built on core 34f60b1f. There, the own-names condition came first: a folder that
moved needed the run's own names before any digest was compared. A folder made by a fixture just before the
listing has a change time just after the start and no names of the run's own. Its names still give the digest, but
it was judged changed. That broke 14 runner contract rows (cjin-runner-contract 129/14 at f21b6f2e). In real use, any
folder touched near a run's start would stop the run.

The listing is what the run read. When the names now are the names in the digest, what the run read still holds. A
change time can show only that something moved, never what. The one case equal names miss is a name another process
added and removed during the run. ADRs 0369, 0379 and 0381 already accept that case with the watch off, and with
`watch = true` its report still counts. On develop, the listed-folder check compared names only, so this restores
that for the equal case and keeps the evidence for the case where the names differ.

## What it costs

Nothing beyond the blind spot those ADRs already accept.
