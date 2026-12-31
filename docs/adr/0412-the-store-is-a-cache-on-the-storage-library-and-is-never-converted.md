# 0412: The store is a cache on the storage library and is never converted

- **Date:** 2026-12-30
- **Decided by:** Bob, through creator: no migrator without his explicit permission, and none exists for Jin (#47270).
  Jin's results are a disposable cache, installed or not (#47294, `creator/database-policy-20261230.md`). Creator chose
  ccsrvlib, its storage kit and the name `ccjin` (#46954, #46961). Designer-Jin chose the wording, the refusal text and
  its slower path. Applies to 2.0.x.

## What changed

- **Rule 12.1.** Jin keeps its database through ccsrvlib, which knows it as `ccjin`, the state folder's name. The
  store is a cache of runs: a store this Jin cannot use as it writes it is rebuilt by running tests, never converted.
- **Rule 12.3.** Nothing converts a store. No step leads from one schema to another, and neither Jin nor its installer
  changes the storage library's layout of a store.
- **Rule 12.3, a store from before the storage library.** A store an earlier Jin wrote before it used the storage
  library has no mark of the library's layout. It is a database Jin cannot open, wherever it is in the line, and is left byte for byte: it is
  never set aside and takes no 8.6 write. Every call that opens the store ends as `store-not-ready` (exit 4), writes
  nothing, and gives a reason naming the store and saying to move it aside.
- **Rule 12.3, schema number.** This Jin's schema is 22, the number the code writes. The text still said 21.
- **Rule 13.1, `store-not-ready`.** The table lists the store from before the storage library among the stores Jin
  cannot use. For that store the slower path is to move it aside, then run the same command.

## Why

The move to ccsrvlib's storage kit made every store an earlier Jin wrote unopenable. The kit opens a store only after
changing its layout. An upgrade helper was designed and then withdrawn before it shipped: Bob allows no migrator
without his permission, and a cache has nothing worth converting. Refusing such a store leaves it unchanged, and moving
it aside costs one command and a fresh run of its tests.

The refusal goes no further than the rules this section already has: a database Jin cannot open is left as it is, and
a store that cannot be used ends the call as `store-not-ready`. Jin does not set such a store aside itself, because it
cannot open the store to make the 8.6 write that protects secrets, and a set-aside store must take that write.

The shared slower path, "the same command once the store is ready", is wrong for this store: it never becomes ready,
and `cjin prune` meets the same refusal. So this store gets its own slower path.

## What it costs

- The 2.0 delivery already gives the refusal and its reason.
- The slower path for this store is new. Until a cli order gives it, the last line names the shared slower path, and
  only the reason names the step.
