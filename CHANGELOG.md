# Changelog

## Jin 2.0.18 candidate

- Jin uses ccsrv-db 1.2.0 with the public ccstorlib build of PersistenceKit for the local test cache.
- Jin checks Swift listings again after a failure. A failed Swift listing cannot establish that a test result still holds.

## Jin 2.0.17

Finishes 2.0.16: a node whose test root failed to list is never reported as holding. If you used Jin 2.0.16, expect
these differences:

- A node that overlaps a root whose listing failed is no longer reported as holding from an earlier receipt, even when
  the failure surfaced after the node was decided. It stays blocked and the run exits 1.
- A failed listing of a swift root is now remembered with its reason, as the other runners' failed listings are.

## Jin 2.0.16

Two fixes for proofs that could not know a root's tests. If you used Jin 2.0.15, expect these differences:

- A node whose test root could not be listed no longer gets a receipt and is no longer answered as holding from an
  earlier one. The run names it (`its tests cannot be known: the last listing of <source> failed ...`) and exits 1.
  Fix what stopped the listing, then prove again.
- Tests at other roots of the same repository still run beside the unlistable one.
- A tracer listing failure ends in exit 1, where 2.0.15 ended in exit 5; it is still not a tool fault.
- A pytest listing that fails now names its exit code and the last line it printed.

## Jin 2.0.15

Only a failing test or a failing build stops work now; everything else Jin cannot go around is a tool fault that
names its reason and a slower path. If you used Jin 2.0.11, do these things differently:

- Read exit 1 as the only stop: a test failed, ended in error or is disputed, a build failed, or `proven` found a
  node that does not hold. Exit 3 is gone. Exit 4 is a tool fault, and its last line is
  `tool fault: <reason>; slower path: <what to do instead>`. Exit 5 also covers a stop signal and a file that
  changed while a run read it: repeat the same command.
- Expect warnings where Jin refused. A test file with no declaration, a declared level not in `levels`, a zone level
  on a file in no zone, and a declared file that holds no test are named and run; an undeclared test file runs at
  every level its place allows. A `jin.toml` with no `levels` is read as `zut`, `zit` and `rit`, with the line to add.
  A `--level` that `levels` does not list is the tool fault `unknown-level`.
- Expect a proof without a ready Ting. When Ting is missing, too old, still building or behind, `prove` runs wide:
  every test of the zones the change touches whose stored result does not hold, said as
  `full set, Ting not used: <reason>`. Only `init` still needs Ting, and ends as `ting-not-ready` or `no-ting`.
- Set your own limits in `jin.toml` under `[limits]`: `test` for one test (default 30 seconds) and `build` for one
  build or listing (default 6 minutes). A value Jin cannot read is the tool fault `bad-config`.
- Run Cargo's `#[ignore]` tests with `cjin prove --level <word> --include-ignored`. Without it they never run, and the
  run says how many there are.
- Find Jin's test builds in its state folder, apart from `target/` and `.build/`, so a product build and a test build
  never rebuild each other. A folder's first build starts from a cache kept per base commit. Rustc wrappers such as
  sccache are cleared for test builds. Set `CJIN_STATE_DIR` to keep the state folder elsewhere.
- Stop Jin with Ctrl-C, `SIGTERM` or `SIGHUP` (Ctrl-C, Ctrl-Break or closing the console on Windows): it ends every
  run it started within 2 seconds, keeps what finished, and exits 5.
- Expect no wait on a program that has exited: a process it left holding its output is read for 2 seconds more, then
  named.
- Expect results from programs the system protects from tracing, and from SwiftPM's sandbox: they run untraced, as
  they normally run, and Jin names them once.
- Read a test's output in a report as its last 50 lines and 16 KiB, with a line saying how much is not shown.
  A skipped test did not run: it is counted, and is never a pass, a failure or an error.
- Clone in full: a shallow clone is the tool fault `shallow-clone` where Jin needs its store.

## Jin 2.0.11

Jin is rebuilt on receipts kept in a tree: a receipt says the tests of one part of the repository, at one level,
passed on this code. If you used an earlier Jin, do these things differently:

- Run `cjin prove --level <word>` where you ran tests or `ccjin run`. Every run names a level.
- Install Code Chi Ting 1.0.1 or later and index the repository. Jin asks Ting what a change reaches and refuses
  when Ting cannot answer.
- Move `jin.toml` to the new form: `levels`, `[[zone]]` tables, `outside` and `[[runner]]` tables. A file in Jin 1's
  form is refused with the steps to move it; the README's "Moving from Jin 1" gives the same steps. With no
  `jin.toml`, `cjin init` writes the levels, a runner table for each Cargo, Python or Swift project at the repository
  root, and the zones. Where every file of a folder goes to one zone, it writes the folder, not its files.
- Declare each test file's level inside it, with a `codechi:test <level>` line on its first lines, before any code.
  The `level` setting on a test root is gone, and an undeclared test file is never run. `cjin init --undeclared`
  lists the line each file needs; `cjin new-test` creates new files with it. Committing the declarations selects
  nothing: adding the line is not a change to the test. For a test Ting cannot place, `init --undeclared` gives the
  line of the one file the build says holds it, or says it is left out until Ting's index places it.
- Delete the receipt files kept in the repository and the `.jin/` folder. Receipts now live in one database per
  repository per machine, under `~/.local/state/ccjin/` (`%LOCALAPPDATA%\ccjin\` on Windows).
- Make no recording run: there is none. Receipts appear where you work. A run of everything happens only when a
  person asks with `--full --because "<reason>"`.
- Bound a run yourself with `--within` and `--jobs`. The limits of 60 tests and 6 minutes per batch are gone. A
  call under `--within` makes progress or says why not: tests that finished are saved before it ends, a test the
  bound stops runs again on the next call, and a call that could make no progress exits 4. A stopped test leaves
  nothing running.
- Expect no rerun after a compiler, tool or package update. List a file outside the repository under `outside` if
  its changes should count.
- Clear an error or a dispute the machine caused with `cjin forget`. There are no flaky reruns and no `ccjin stats`.

## Jin 2.0

Prove only what changed. Jin records the inputs and outcome of each test.
It runs new tests and tests whose inputs changed. Restoring an earlier
version of a file lets Jin reuse results that match those inputs again.

Cargo and pytest record by file. Cases in one file normally run together
and share a list of inputs. Each case keeps its own result.

The command is `cjin`. It has five verbs.

- `prove` records results and runs the tests that still need an answer.
- `proven` checks the working tree or a commit without running tests.
- `tests-for` finds tests that used the current contents of a file.
- `show` explains findings, failures and gaps in the recording.
- `forget` sets aside a test's matching results for a stated reason.
