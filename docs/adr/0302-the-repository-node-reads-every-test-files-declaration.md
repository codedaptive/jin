# 0302: The repository node reads every test file's declaration

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#41317, from Kong on holder-root-admits and a lead on
  base-once-no-commit). Bob may overturn it.

## What changed

- **Rule 6.1:** with the repository node in scope, the declaration of every test file the runners list is inside the
  scope, in zones the change does not touch as well. This replaces ADR 0298's narrower rule, which read only the files
  holding a stored failure, error or dispute.
- **Rule 9.7:** the runs `proven` counts when told to stop are none because it starts no test. The git calls it makes
  to read the repository are no runs.

## Why

- **The declarations.** ADR 0298 bounded the read by the stored-failure pick alone. Ting's reach is also a pick
  for the repository node: a change can reach a test file in a quiet zone. Whether that file's tests are the
  repository node's (undeclared, or declared above the zones) or the quiet zone's own (declared at a zone level) is
  told only by its declaration. Refusing a zone-level file at the repository node needs that read as much as picking
  an undeclared one does. When the repository node is in scope, its tests may lie in any test file, so every listed
  test file's declaration is inside its scope. Nothing outside the repository node's scope is read: a first line per
  listed test file, and nothing else in a quiet zone.
- **Proven's count.** Rule 9.7 said "none, since it runs nothing". `proven` runs git to read `HEAD`, the zones and
  the receipts, so a reader took the count to include those calls. A run is a test process (rule 10.4).

## What it costs

None. Core already reads every listed test file's declaration when the repository node is in scope, and `proven`
already counts no runs on every path.
