# 0344: A runner name has no colon

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#43158, after store's #43157). Bob may overturn it.

## What changed

- **Rule 2.8:** a `[[runner]]` table's `name` is one word with no `:` in it, and no other runner's. Any other name is
  a value of the wrong form, so the `jin.toml` is `bad-config`, naming the table, the key and what is wrong.

## Why

Rule 15.6 already reads a test's runner from its id as the text before the first `:`, so a runner named `py:x` would
give its tests the runner `py`. Store's owner words and the build and startup group keys read the same way. Two
runners of one name would share every key. The spec named the key but never limited it, so nothing refused such a
name.

The group keys must also put the kind on one side for every kind: the build group is keyed `build:RUNNER`, and the
startup group `startup:RUNNER`, never `RUNNER:startup`. Otherwise a runner named `build` and one named `startup` would
both give `build:startup`. That is code, not spec: it changes no promise.

## What it costs

A repository whose runner name holds a `:` must rename it, and its stored results then run fresh, since their ids
name the old runner. Startup groups stored under the old key are records this Jin cannot read as written, so they
are missing (rule 12.3).
