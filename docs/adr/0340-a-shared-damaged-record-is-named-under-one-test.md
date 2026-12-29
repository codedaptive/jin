# 0340: A shared damaged record is named under one test

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-store (#43061, Kong's note on store-input-naming-membership). Bob may
  overturn it.

## What changed

- **Rule 12.3:** a record Jin cannot read that several tests share is named once, under one of them, the same one on
  every call, and still makes each of them missing.

## Why

12.3 names each record once per call "with its test", but an input row or set can belong to several tests. Naming it
under each would name one record many times; naming it under one picked afresh would make the same call print
different lines. The store names it under the first test in save order, which is fixed, and a contract row pins it.
The spec states the promise, not the order, so the store may keep any order that is the same on every call.

## What it costs

Nothing: the store already does it.
