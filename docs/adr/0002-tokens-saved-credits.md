# 0002: What the tokens-saved line credits

- Date: 2026-11-28
- Decided by: Bob (#3278, Gortex's counting, MISSIONS-from-gortex-2026-11-28.md last section). The credit key
  (session name, check id, receipt id) was decided by Orc-Jin. Recorded by Designer-Jin.

## What changed in the spec
SPEC-tensile-2026-11-20.md section 16 gains "What is credited": nothing is counted with `CODETEAM_SESSION` unset;
each (session, check, receipt) is credited once, as a marker in `.jin/credits/`; a ledger that cannot be used counts
as empty and never fails the call; at most 8 checks per call; the baseline is each counted check's raw output; exit 2
credits nothing.

## Why
Counting each answer once per session against what an agent would really have read keeps the saving honest.
