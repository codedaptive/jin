# 0121: A listing depends on the folders under its root

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on core's gap (#12021, a Kong finding of severity 3), sent on by Orc-Jin (#12025).
  This states the rule rather than recording it as carried over, since the spec is what the lanes build from.

## What changed

Rule 11.6 gains a bullet. A kept listing depends on what the tool was seen to read and on the names in each folder
under its root, so a file or folder added anywhere under the root lists it afresh. The walk passes over four kinds of
folder:

- Jin's own state folder;
- an untracked path that rule 11.8 sets aside;
- Python's caches (`__pycache__` and `.pytest_cache`);
- a folder whose name starts with a dot and that holds no file git tracks, such as `.venv` or `.mypy_cache`.

A folder the tool itself read stays among its reads, whatever its name.

## Why

- **The walk was unstated.** The runners add it to every listing (`list_rows`, `cjin-evaluator/src/source.rs`),
  and it decides when a kept listing stops answering, so the spec must say what it covers.
- **The hidden-folder rule was older than the spec.** Earlier code passed over every folder whose name starts with a
  dot. Core's 2243ac40 narrowed that to folders that hold no file git tracks. A tracked fixture under a dot-folder is
  therefore walked, as rule 11.8 makes a tracked file an input wherever it sits.
- **What it passes over changes without changing what a tool collects.** Virtual environments, caches and editor
  folders change on every install or run. Pytest's default `norecursedirs` already passes over folders whose names
  start with a dot. Walking them would make kept listings stale for nothing.
- **Nothing the tool read is lost.** The walk only adds rows. A tool configured to collect from a dot-folder reads
  it, and that read keeps the listing honest.

## What it costs

A new untracked test file in an untracked dot-folder does not list its root afresh unless the tool itself read that
folder. That matters only for a tool that collects from dot-folders and was not seen doing so.
