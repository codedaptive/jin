# 0215: A build that a signal Jin did not send killed has failed

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#23489), on Orc-Jin's #23485, whose pick (a) stands. That request replaced Orc's
  note #23470.

## What changed

- **Rule 11.6, a new item.** A build or listing ended by a signal Jin did not send counts as the build failing: a
  stop (exit 1), with `signal <name>` as the cause. A signal Jin sent ends it as the rule that sent it: the build
  limit (`build-timeout` or `listing-timeout`), the bound (work left), or a stop (counted among the runs Jin ended).
  Once Jin has been told to stop, anything that ends a build or listing counts as ended, including a signal Jin did
  not send.
- **Rule 10.4, wording.** A later launch of a file's tests (a test run alone, or a further round of the same file)
  that no longer fits the time left is passed over like any other launch, and other files go on. Only the bound
  having passed, a stop, or a store that cannot take a result ends every launch. This was ruled in #23403.
- **Rule 4.13, wording.** When the compiler's reads for a package are unknown, the listing of each folder under it
  stands in as well, because listing a folder is a read (rule 4.9). A file added or gone anywhere under the package
  folder picks the test, including at the package's own top folder. This was ruled in #23274, and core's
  `folder_reason_once.rs` tests it (core #23491, Orc #23492).

## Why

- **No rule said it.** Rule 4.24 gives a test result its `signal <name>` reason, and rule 5 judges a signal Jin did
  not send as the test run's own. For builds, the spec said nothing.
- **The same line for builds as for tests.** Jin knows which signals it sent itself. Each of those already has its
  own rule. Any other signal says the build did not finish for a reason outside Jin. Rule 11.6 already treats such a
  failure as the build failing, never as exit 5, because the same command can fail the same way.
- **Never a pass, never silent.** A killed build leaves its root's tests unproven. Saying so as a stop, with the
  signal named, gives the caller the cause.

## What it costs

Runners builds this at `build_prefix.rs:5`. The 10.4 line describes what runners joined in `00dbfd15`.
