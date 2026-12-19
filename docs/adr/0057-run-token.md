# 0057: Every run carries a token a test can check

- **Date:** 2026-12-11
- **Decided by:** the owner, through creator #9250 ("never run a test that is not run via jin"; the variable name
  `CCJIN_RUN_TOKEN=<path>`, a token file made for the run and deleted after). The details below are Designer-Jin's,
  while the owner is away.

## What changed in the spec

- Section 11: before a check's command starts, Jin makes `.jin/tmp/<ccjin pid>-run-token-<32 hex>`, holding
  `ccjin run token 1`, sets `CCJIN_RUN_TOKEN` to its path over the caller's and the check's values, and removes it when
  the run ends. One token per check's run per call, shared by its rerun of failing tests and a learning run's second
  run. A token that cannot be made makes the run `broken`. A token left by a ccjin that was killed goes at the next
  opening of the store. The Python `conftest.py` check, off unless `CODETEAM_SESSION` is set or the repository sets
  `CCJIN_REQUIRED = True`.
- Section 4: `CCJIN_RUN_TOKEN` is refused in `env` and `caller_env`.
- Sections 8 and 14: learning runs and reproduce carry a token too.
- Section 18: a row. Section 20: acceptance item 40.

## Why

A variable alone can be exported from any shell. A file that exists only while Jin's run does cannot be named by a
value typed by hand or copied from an earlier run's environment, since that file is gone. The fixed first line stops a
variable that happens to name some other file. The store's temporary folder is Jin's own, already outside every key,
and the learning run's report already leaves `.jin/` out, so reading the token is never reported as a read the cover
misses. Reproduce has no store in its scratch checkout, so its token lives in the scratch folder and goes with it.

The name starts with ccjin's process id because opening the store empties `.jin/tmp/` of every entry whose name does
not start with a live process's id (receipts `open_store.rs`, `empty_tmp`). A name without it would be removed by any
other call that opened the store during the run. With it, a live run's token stays and a killed ccjin's token goes at
the next opening, so `ccjin clean` needs no rule for it (cli #9261, through Orc-Jin #9262, amending the first text the
same day).

The token is not in the key or the receipt: it differs on every run, so keying on it would mean no receipt ever
answers. A run whose token could not be made is `broken`, not run without it, because a suite that checks for it would
then fail and read as `failed`.

The check is in the test, not in Jin, because only the test knows it is a test. It is off unless the repository or a
codeteam session turns it on, so a public contributor who runs `pytest` by hand is never stopped.

## What it costs

A person who writes the token file on purpose passes the check. The guard is against habit and copied values, as the
signature is (section 7). A ccjin that is killed leaves a token until the store is next opened, or longer where
its process id is taken by another live process first; while it is there, a value naming it passes. A tool that clears the environment between Jin and the tests (tox by default) must pass the variable on.
