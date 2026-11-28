# 0001: A flaky test is rerun once and recorded

- Date: 2026-11-28
- Decided by: Bob (#3277, #3278; CHARTER-jin.md "always true" 2), from the Gortex review
  (MISSIONS-from-gortex-2026-11-28.md, Jin item 1). Recorded by Designer-Jin.

## What changed in the spec
SPEC-tensile-2026-11-20.md section 11 gains the bullet "A flaky test is rerun once, and recorded": a test check's
failing tests are run once more, alone, in the same run; if all pass the check is proven and the receipt lists them
as flaky; otherwise the check fails. No second rerun, no request filed. Section 7 gains the `flaky` row of the
receipt and says flaky entries are scrubbed as failing tests are. `ccjin run`, `status`, `show` and `--json` list them.

## Why
Bob: "my rule about flakey test was to avoid lopping and deferrals." One rerun settles a flake at once and keeps
the evidence; a loop or a deferred request would hide it.
