# 0254: A fresh schema sets aside every older store, in a line

- **Date:** 2026-12-25
- **Decided by:** creator (#33367): Bob wants no backward compatibility, a fresh schema with unique keys from the
  first write for disposable stores, and no deletion of live data. Designer-Jin wrote the spec text and decided the
  line of stores (#33607, and #33651 for its gaps and empty files), after Coord-store asked in #33571 and #33650.
  Bob was away and may overturn the line.
  It extends ADR 0247.

## What changed

- **Rule 12.3: schema 21 starts fresh.** No step leads into it, so every store of a schema an earlier Jin wrote is
  set aside, including the stores of schema 11 to 20. Before this, a store was set aside only when the steps to this
  Jin's schema rewrote or deleted records.
- **Rule 12.3: a line of stores.** A new store's file takes `.2` before the extension, then `.3`, and so on. When a
  new store is itself one to set aside, it is set aside in turn. The line is the numbered files that are there, read
  in number order, whatever numbers are missing. Jin uses the first store at its own schema. Where none is at it, a
  writing open sets aside the highest-numbered store, makes the new store with the next number, and names only the
  store it set aside. A call that writes nothing reads the store at this Jin's schema if the line has one, and
  otherwise reads empty. An empty file is no database, so a new store may be made over it. A schema number Jin does
  not know, schema 0 in a file that is not empty included, is treated as a newer schema. When the highest-numbered
  store is at such a schema, nothing is written.
- **Rule 12.3: the 8.6 write reads only a store that can hold a value.** That is a store of schema 1 to 10, or one of
  11 or later that records an unfinished step into schema 11. Every other store set aside stays byte for byte.

## Why

- **A fixed path for the new store fails the second time.** A store of schema 1 to 10 was set aside earlier to the
  path `.2`, and the store made there is at schema 11 to 20. Once those schemas are set aside too, the new store
  would go to the same path as the store being set aside, so the repository's store could never be opened again.
- **Walking the line, not taking the first free number.** Suppose `.3` is already at schema 21 behind two stores set
  aside. Taking the first free number would make `.4` and leave `.3` unread, which loses its results.
- **Missing numbers are skipped, not the end of the line.** The set-aside line names a store by its path, so a person
  may remove it. If the line ended at the first missing number, removing `<name>.db` would make a fresh one and leave
  the live `<name>.2.db` unread, with its disputes, failures, errors and `forget` reasons. A later set-aside would
  then bury it.
- **An empty file is no database.** That is already true of an empty file at the rule 12.1 path, and a creation cut
  short is then made again. A file at schema 0 that is not empty is not one Jin made, so it is a schema Jin does not
  know.
- **One name per open.** Each store in the line was named by the open that set it aside. So `set_aside` stays one
  pair of old and new paths, and a later open names nothing, as before.
- **Only a store that can hold a value is read for the 8.6 write.** From schema 11 on, Jin writes only digests,
  except while a step into schema 11 is unfinished, and the store records that state. Scanning every store would
  read stores that hold no value. Leaving them alone keeps them byte for byte, as a set-aside store must stay.

## What it costs

- **Store:** the open reads the numbered files that are there, in place of the one fixed path, and the 11-to-20
  set-aside rows are added. The creating open writes the tables and the schema number in one transaction, so it never
  leaves a file at schema 0. Nothing in a set-aside store is deleted.
