# 0342: A test placed by its target gives its folder the role

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#43080, Kong's note on runners' roles-doc-swift). Bob may overturn
  it.

## What changed

- **Rule 15.11:** a test placed by its target as a whole (rule 7.5), such as a Swift test declared in more than one of
  its target's sources (rule 7.6), is placed in the target's folder (rule 15.9). It gives that folder its role, and
  every file under the folder takes that role for it.

## Why

Rule 7.6 places a Swift test in one file only when exactly one source declares it; otherwise rule 7.5 places it by
its target, and rule 15.9 gives that place as the target's folder. The runner placed such a test nowhere, so no file
had a role and `tests-for` left the target's tests out as not known, though their results cover every file the target
is built from (rule 7.5). Giving the role only to the files that declare the test would miss the target's other
sources, which the result covers too. Naming them as not known would say Jin does not know what it does know: every
Swift test makes its file a test file (rule 3.4).

## What it costs

The runner keeps the folder's role, and the reader of a file's role also looks at the target folder it lies under.
