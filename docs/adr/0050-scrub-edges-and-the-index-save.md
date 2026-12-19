# 0050: The scrub's edges, and when the index is saved

- **Date:** 2026-12-10
- **Decided by:** Designer-Jin, while the owner is away. The points came from the cli lane's runs on a Windows machine (Coord-cli #8771,
  answered #8772) and from the receipts lane while it built ADR 0048 (receipts #8785, with a FIX-FORWARD line on
  `secret_spans.rs:26-27`).

## What changed in the spec

- **Section 7, "A shared receipt is scrubbed."**
  - A JWT loses all three of its parts, however short each one is, and its dots stay. The old text, "judged part by
    part", let a short header or signature survive when read on its own; the code already took all three.
  - Where a run is a name, an `=` and a key (`FOO=` and 40 hex digits), the name and the first `=` stay and the key
    goes, as they already stay in front of a known token (`FOO=sk-...`). Where what follows the first `=` is not a key
    on its own, or the name is one, the whole run is judged.
  - `/` stays one of the characters a key is written with. So a path's folders go with a run in it that looks like a
    key. This was already true; the spec now says so.
- **Section 7, "The store."** The index is saved only when one of its entries changes, never for its build time
  alone. An index that cannot be saved is left as it was, and the call's answer, exit code and receipts are unchanged.
- **Section 20, item 2.** The "store" that a cached answer writes nothing into includes the store's index.

## Why

- **The index.** Section 7 lists the index as part of the store, and item 2 says a cached answer writes nothing
  into the store. On Windows a file has no stamp, so the index was rewritten on every load with only its build time
  changed. Section 7 also says "Delete the store and no answer changes", so a lost index costs only its rebuild. An
  index save that fails, as a rename does on Windows while another process holds the file open, therefore cannot be
  allowed to fail the call.
  - **The cost.** On unix, files whose stamps are racy stay racy until a real change saves the index, and they are
    hashed again on each load in the meantime. That is time, never a different answer.
- **The name in front of a key.** A known token after `FOO=` already kept `FOO=`. A long key after it did not, so two
  secrets in the same position were treated differently. The cut is placed only after the first `=`. Base64 keys end
  in `=` padding, and generated keys may hold `_`, so a cut after a later `=` or `_` could leave part of a key behind.
- **`/`.** Standard base64 uses `/`, and an AWS secret key holds it too. If runs were split at `/`, such a key would
  become pieces too short to look like keys, and they would survive. The bias stays toward masking: a shared receipt
  may lose a path from a failing test's message, never part of a key.
