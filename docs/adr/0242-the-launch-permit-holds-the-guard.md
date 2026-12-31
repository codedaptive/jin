# 0242: the launch permit holds the guard

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Orc #25741 (#25752) on a Kong sev 1 against the order first-launch-ask.

## What changed

- **Rule 15.3 promises a guarded permit.** The one launch permit is made with the guard of rule 7.8, which says
  whether the store and Ting checks have passed. Until they have, it answers no to every look and ask. No permit
  exists without the guard.
- **The permit lives with the runners.** Its guard is joined by cli. Every launcher holds this one permit.

## Why

- **A wrapper left an unguarded permit behind.** Core added the guard as a wrapper around the runners' permit. The
  runners still launched on the raw permit inside it, so a test could start before rule 7.8 allowed. That is Kong's
  sev 1.
- **One home, with no unguarded form.** With the guard part of the permit, there is nothing unguarded to hold. The
  first launch and the bound already live in that permit.
- **Through an interface (house rule 3).** The permit depends only on a small guard trait. The store and Ting checks
  stay in core and cli, and only the program joins them.

## What it costs

- **The core wrapper is removed,** and every place that makes a permit passes a guard.
- **Tests need a stand-in guard.** It passes the same contract tests as the real one.
