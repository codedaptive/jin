# Proposed changes for draft 25

For the creator to apply to `SPEC-jin-2.0-prove-only-what-changed.md`. Keep the test ID, registration, observation, result ID, dispute, forget and proof contracts per case.

## Sections 2, 3 and 7 — replace the one-process rule and the run column

A unit of proof remains one test case. A unit of recording is a test file by default. Jin supplies all selected node IDs of a Python file to one traced pytest invocation. For Rust it supplies the full names in one file to their test binary as exact filters, using one test thread. The pytest run column becomes `pytest -p no:cacheprovider <node ids…>`. The libtest column becomes `<binary> <full names…> --exact --test-threads=1`. Never combine runners or binaries. Rustdoc examples keep their separate selectors.

Each requested case must have one unambiguous result. Record its outcome, diagnostic and duration separately. Assign every case the complete union of inputs from that invocation, including children, finder probes, directory listings and build evidence. An unselected case receives no new result. Only a complete trace can supply proof.

Retry inconclusive file launches individually, including crashes, timeouts, missing or duplicate results, and local trace refusals. Never infer an outcome for a case a failed process did not reach. Global tracer failures and changed trees still stop the plan. An isolated attempt obeys the existing refusal, error and retry rules.

## Sections 5, 6, 8 and 14 — registration and upgrades

Record one Python environment declaration per named runner. Its value fingerprints the configured interpreter and executable, version, ordered search path, standard library and installed packages, including distribution RECORD files and the targets of linked package files. Discovery and every case refer to this value. Recompute it for proof and check it again before success. A changed value reopens every case using that environment under the usual tool-change rules. If the interpreter cannot be inspected, do not certify it.

Only external interpreter-owned reads and import searches covered by this fingerprint may be folded away. Keep repository content, path existence and type probes, missing shadow candidates and directory membership on the case, including through shared input sets. Continue tracing dynamic imports, reads as data, subprocesses and entry scripts.

Keep schema 2. Read prior records and expose their history. Relist and reopen version-only Python evidence once, with the count and reason in the upgrade notice. Keep matching Cargo evidence under its existing build-evidence rules. Changing a file's isolation policy reopens registrations made under the other policy.

## Sections 9 and 14 — batches

Keep the ordinary proof limit of 60 cases per invocation. Apply the following exception to rule 7 for initial and resumed recordings. Stop a recording batch at a file boundary. A file larger than the recording budget can occupy a batch by itself. Keep the 30-second launch deadline and check the remaining wall time before each retry. Leave unattempted cases pending. Divide shared launch time among the cases for estimates, using measured pytest phase durations where available.

## Sections 11 and 13 — configuration and findings

```toml
[feedback]
per_case = ["tests/test_layers.py", "crates/app/tests/entry.rs"]
```

Use exact repository-relative paths. Files listed here run one case per trace. After a grouped run, compare attributable repository accesses for the cases against their union. Propose the file in `show --findings` when the largest gap exceeds zero paths. This conservative threshold is a proposed default. Keep the full traced union for that first recording even when a case cannot be credited with a particular read. Remember the candidate on the local registration. When its cases next require a run, record them separately. Do not edit configuration. Explicit configuration applies across machines and before the first trace.

## Section 15 — acceptance checks

Prove mixed verdicts and distinct diagnostics, exact name coverage, isolation after incomplete runs, file union selection, explicit per-case selection, candidate findings, repository shadowing, changes to package records and search order, unaffected runners, and migration of 2.0.x observations. Compare both stores on the same 200 historical changes and require no missing case IDs on any commit.
