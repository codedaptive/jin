# 0224: every run launches the tests of the change first

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #24678 (#24686), where the spec was silent.

## What changed

- **Rule 10.4** gains the launch order for every run, picked or wide: first the zones that hold a changed file
  (every zone when a shared zone holds one), in `jin.toml` order, and within each zone the tests whose own file is new
  or changed; then the zones visited for other reasons; then the tests above the zones. A file run with tests of both
  groups goes wholly into the first. With no changed file, nothing goes first. Under `--within`, each file run is
  checked for fit the same way in every group.
- **Rule 7.8,** the wide run with no Ting installed, keeps only a pointer to rule 10.4. Before, it was the one place
  that gave an order.

## Why

- **The spec gave an order only for the wide run,** and the runners built that order for every launch. The picked run
  had none written down, so two readings were open.
- **The caller is waiting on its own change.** Under `--within` the order decides what a bounded call reaches before
  its bound, and the tests of the change in hand are the ones the caller needs first.
- **It proves nothing different.** The order changes no verdict, result, receipt or exit code. It only decides which
  work a bounded call leaves for the next one.

## What it costs

Nothing new: the runners already order every launch this way.
