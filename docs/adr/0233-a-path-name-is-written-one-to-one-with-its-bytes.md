# 0233: a path's name is written one to one with its bytes

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #25391 (#25394), where the spec named no form.

## What changed

- **Rule 8.4.** Jin writes every path's name in one form that is one to one with its bytes:
  - each byte that is not part of a valid UTF-8 sequence as `\x` and two lowercase hex digits (`\xff`);
  - each backslash in the name as two backslashes;
  - everything else as it is.
- **One form.** The output shows that form, and a result carries it. Before, the output escaped the name for the
  reader only, and what a result carried came from a lossy form.
- **The reason in 8.4 is reworded.** A path whose name is not valid UTF-8 stays unreadable (ADR 0225). The rule no
  longer says that Jin cannot record such a name exactly, since now it can.

## Why

- **Two look-alike names shared one row.** Declared entries were already kept apart by their exact bytes. But a row's
  name was a string filled from the lossy form, so two folders that differ only in their invalid bytes showed alike in
  a receipt.
- **The doubled backslash is what makes the form one to one.** Without it, a valid name holding the text `\xff` would
  be written the same as a name holding the byte 0xff.
- **The form decodes back to the exact bytes.** So a name can stay a string in the store and still be told apart by
  its bytes.

## What it costs

- **Changed row names.** A name holding a literal backslash gets a new row name, and so does a name that is not valid
  UTF-8. Each reads as changed once, so its tests run again: the change fails closed. Rows use forward slashes, so
  such names are rare.
- **One order of its own,** across core and the receipt readers.
- **Not decided here.** Whether a path that is not valid UTF-8 should stop being unreadable, now that its name can be
  kept exactly, is left for Bob's review.
