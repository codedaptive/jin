# 0059: `caller_env` refuses the names reproduce sets for its scratch home

- **Date:** 2026-12-11
- **Decided by:** Designer-Jin, while the owner is away, on runners' question #9378. It fills a gap in the owner's `caller_env`
  decision (2026-12-10, through creator #8690, ADR 0056).

## What changed in the spec

- Section 4, the `caller_env` row: `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME`, `XDG_STATE_HOME`,
  `TMPDIR`, `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `TEMP`, `TMP`, `HOMEDRIVE` and `HOMEPATH` are refused, on every
  platform and without regard to ASCII case, with a fix that says to name the variable holding the folder the tests
  read.
- Section 20, acceptance item 39: `ccjin checks` refuses `HOME`, `TMPDIR` and `USERPROFILE` in any case.

## Why

Reproduce runs the check under a scratch home (section 14), and procio sets these variables to places under it after
the variables the run keeps from the caller (procio `scratch_env.rs`, `run_clean.rs`). A check that named one of them
in `caller_env` would get a reproduced receipt holding the hash of the caller's value while the run saw the scratch
value, so the receipt would claim a value the run never had. Letting the caller's value through instead would point
the run back at the user's own home, which the scratch home exists to hide. The variable that matters to a test is
the one naming its folder (a model's own, or a tool's home such as `HF_HOME`), and that one passes through.

The list is the same on every platform because the check file is shared across machines: a check that passes on
macOS must not be refused on Windows. These are the names procio sets on each platform today, the Windows profile
names included.

## What it costs

A check cannot key its receipt on the caller's home folder itself, even under `ccjin run`, where the home is passed
through. One that needs that names the folder it reads in its own variable.
