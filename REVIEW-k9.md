# k9 review — reject

Reviewed `7b84ff8e..4dee8ada` on `k1`. Two commits, clean worktree. Source inspection only. Nothing changed, built, tested or started.

**Both runners can still certify incomplete work.**

## Part A

| Item | Verdict |
|---|---|
| 1 | Partial. Undeclared files still depend on Ting guessing their names. |
| 2 | Partial. Exact repository-level pytest collection works. Failure queries remain global. Placement refusals still escape scope. |
| 3 | Partial. Checks every runner, but accepts any current source within each runner. Planning has the same weakness. |
| 4 | Partial. The reported 45-second pytest regression is fixed. Cargo can discard a genuine failure. |
| 5 | Broken. The deadline grants extra time and cannot reliably stop descendants. |
| 6 | Partial. See Swift below. |
| 7 | Partial. Individual measurements and existing-zone preservation work. Failed inventories revert to guesses. |
| 8 | Drain implemented. The regression injects a startup failure, leaving actual save failure untested. |
| 9 | Partial. Grouped compilation inputs are suppressed in reporting, but other compilation inputs remain indistinguishable from reads. |

Nested namespaces and timestamp ties are fixed for the demonstrated cases. Swift placement recognizes custom folders but ignores exclusions.

The builder supplied the requested k8 timing evidence. Stored-failure scoping lacks the required failing regression.

## Swift and rulings

**Swift does not yet meet the contract.** The fixture and shared mixed-verdict check now cover extensions, parameterised failures, diagnostics and Linux identities. The builder reports Shop recompilation and two bundle relinks, with CoreTests untouched.

SwiftPM target names need not equal compiled module names. Its compilation inputs also extend beyond tracked files. Both assumptions can produce false passes.

**57–58 partial. 59 holds for sandboxing and disclosure. 60 holds for prove.**  
**43, 45, 47, 50–51 and 53 hold on ordinary shared paths. 44, 46, 48–49, 52 and 54–56 remain incomplete.**

**Second repository — Python no. Swift no.** List one alone disqualifies both, even with fresh scratch state.

## List one — ordinary use

Paths relative to `crates/`, production files under `src/`.

- **Must fix** `cjin-procedure/{scope,cases}.rs` — judge changed/reached runner-listed files independently of `guessed`; restrict placement refusals to requested levels and zones.
- **Must fix** `cjin-store-db/observations.rs`, `cjin-procedure/failing.rs` — constrain the database query itself by scope.
- **Must fix** `cjin-procedure/{spare,size}.rs` — require every applicable collection source current; report incomplete counts as unknown.
- **Must fix** `cjin-runner-cargo/file.rs:48` — preserve explicit grouped failures when retrying slow groups.
- **Must fix** `cjin/prove/prove.rs`, `cjin-runner/{limits,bounded}.rs`, `cjin-ting-cli/run.rs` — remove deadline extensions, bound stdin and terminate entire process trees.
- **Must fix** `cjin-runner-swift/lib.rs:204` — resolve actual module names and refuse unexplained listing IDs.
- **Must fix** `cjin-runner-swift/{lib,package}.rs` — cover visible new sources, resolved local products and declared outside inputs. Exclude unrelated files.
- **Must fix** `cjin-rows/settled.rs` — settle `Package.resolved` unless explicitly declared outside.
- **Must fix** `cjin-procedure/spare.rs`, `cjin-store-db/paths.rs` — separate compilation coverage from observed reads throughout selection and sparing.
- **Must fix** `cjin/verbs/init.rs` — refuse incomplete inventories instead of guessing filenames, including under `--undeclared`.
- **Should fix** `cjin-runner-swift/lib.rs:129` — set jobs before discovery builds and caches the package.
- **Should fix** `cjin/verbs/remaining.rs` — check target membership including exclusions and explicit sources.

## List two — rare conditions

- **Must fix** `cjin-runner-swift/{lib,run}.rs` — isolate concurrent builds through execution; shared scratch permits another invocation to replace binaries.
- **Should fix** `cjin-launch/tests/launch.rs` — inject permanent database publication failure and verify draining and launch cessation.

