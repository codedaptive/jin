# SPEC: Jin, the proving tool

Bob, 2026-11-20: "The proving tool is Tensile". Later that day he asked "Where is the tensile spec", pointed to the page "Four tools for teams of coding agents" (`agent-tools/index.html`), and ordered a team: "we need a new jj team tensile to implement this spec; nothing has been created yet." (as `creator` relayed it to codeteam-jj, naming the mission as the spec). This document is the product spec under that mission. It describes the finished tool, in the page's words: zone, request, folder, squash, batch, integration, proven code.

**Bob's rulings on where receipts live, 2026-11-20.** A first draft kept them in a store beside git. Of that: "A database that store different records that don't auto build to be the same is a very dangerous practice." Then: "store them in a directory in the repo root /validation/tensile and build the database on the fly from that and put it in .tensile and git ignore the store; use the store for speed and the directory for sharing. read from store; write to both." And: "the receipts would go forward with the validation folder. similar to other things like minisign they improve confidence". Sections 7, 8 and 12 are built on those lines.

Only the quoted lines are Bob's. Every other line is his Claude chat session's proposal: the file names inside that directory, the verbs, the words for a verdict, and each rule. The mission governs. Where this goes past it, section 19 says so. Bob, 2026-11-20: "please decide and make sure there are nothing left here undecided because it will never surface again". At that direction the session decided those points; they stand as written, and nothing in this spec is left open (section 22). Designer-Jin rules on the mechanics. Nothing here is built. The examples of output show the shape asked for; none is a capture.

team-tensile was set up by codeteam-jj on 2026-11-20: repository `~/devlop/tensile`, crates `procio`, `checks`, `receipts`, `runners` and `cli`, binary `tn`. It was still halted when this was written.

**The name, 2026-11-25.** The tool is `ccjin` (PLAN-finish-jin step 2): the binary, the check file `jin.toml`, the directory `validation/jin/` and the store `.jin/`, with no second name (Bob, 2026-11-24: "the tools change as they land"). Bob's quotes and the history above keep the old names as he wrote them. Tensile is no longer a name of anything: the product, the repository and the team are Jin (Bob, 2026-11-28: "tensile no longer exists as a product name").

It rests on `MISSION-tensile-2026-11-20.md` and on the working logic in codeteam-jj's `bin/zone-tool`, read in full on 2026-11-20 at `7e16b3b5`. An independent review (codex, read-only) attacked the drafts for cases of false proof; it was run three times, the last on the design with receipts in the repository; its corrections are in sections 4 to 14.

Changed the same day for the test study (`25-PLAN-test-economy-2026-11-20.md`): rows of a table test are entries of their own (section 10); the mutation measure is out (section 15); a removed test is named as a fact (section 9); validation runs only what has no receipt (section 17).

## 1. What it is

| Command | Tool | Job |
|---|---|---|
| `ts` | Tessera | reads the code |
| `cctao` | Tao | checks the code |
| `ccwuji` | Wuji | writes the history |
| `ccjin` | Jin | proves the code |

**Jin: the tests, already run.** It runs the checks a repository declares, keeps a receipt for every run, and answers from the receipt when nothing the check covers has changed. An agent stops saying "the tests pass" and shows the receipt. Nobody runs the same tests on the same code twice.

The page calls the main branch proven code: "holds only code that has passed its tests". Jin is the tool that says, for any commit and any folder, what is proven and what is not, and by which run.

## 2. The problem it answers

The page's fourth problem is "Testing is too much or too little": "Running every test for every change is too slow. Running only the changed package's tests misses the packages that call it." Four more sit beside it.

- **The same tests are run again on the same code.** zone-tool's own text gives the count that made codeteam build a record: "63% of suite runs repeated an unchanged tree within the hour".
- **The agent's word is the only record.** Bob's request-lead loop draft (`request-lead-loop-draft.md` in the v5.5 catalog) counted the test runner returning no report 14 of 143 times on 1 to 9 November. Forge v1 found worse (`Sources/ForgeCore/BehavioralGate.swift` at `f61fdedf^` in `~/devlop/forge`): "six of eight expr-gauntlet arms shipped crashing or format-defective binaries that every static audit, human review, and unit test suite passed".
- **Raw test output is read by a model.** A run prints thousands of lines to say three tests failed. Every line read stays in the agent's context and is paid for again on later turns.
- **A run that says nothing about the code is taken as a verdict.** Here, a package that would not resolve and a build folder held by another build were each recorded as a failure of the code, and a run that ran no test was recorded as a pass (section 18).

Running a test command, reading its result, and knowing whether an earlier result still holds are mechanical work with one right answer. They belong in a program, not in a model's context.

| Without Jin, the agent has to | With Jin |
|---|---|
| Know each project's test command, its flags and its filters | Run one command: `ccjin run` |
| Run everything, or guess which tests a change needs | Only the checks whose covered code changed are run; with Tessera, only the tests the change reaches |
| Run again to be sure, or because another agent's result cannot be seen | The earlier receipt answers, in any folder and in any clone that has the commit, and nothing is started |
| Read the runner's whole output to find the failures | One report: each failing test with its place and its message. The whole output is kept on disk |
| Tell a failure from a broken run, a hang, or a run of zero tests | Each is a verdict of its own, and none of them is ever a pass |
| Say "the tests pass" in a report | Give the receipt. It is a file in the repository: anyone can read it, and a script can ask whether a commit is proven |

## 3. How it works

1. **One file declares the checks.** `jin.toml`, at the top of a repository or in a package. Each check names a command, what code it covers, and what kind of proof it is.
2. **Jin runs each check as a program** and keeps everything the program printed.
3. **Every whole run leaves one receipt, never changed afterwards.** It is a small file in the repository, under `validation/jin/`: the check, the code it ran against, the command, the platform and the tools, the verdict, and the failing tests.
4. **Receipts travel with the code.** They are saved, pushed and pulled like any other file. A commit carries the proof of its own code, and every clone reads the same receipts.
5. **A local store makes it fast.** `.jin/`, which git ignores, is an index built from that directory, with the logs beside it. It can be deleted at any time and no answer changes. Jin reads from the store and writes to both.
6. **A receipt answers a later run** only when nothing that could change the answer has changed: the covered code and the check's own definition.
7. **It says what a receipt does not show:** what the check covers and what it leaves out, where and with which tools it ran, tests that were skipped, tests that ran last time and did not run this time, and a run on the same code that disagreed.

It runs and records. It never edits code, never writes a test, never commits, and never decides what a verdict blocks.

## 4. The check file

```toml
[[check]]
id     = "store-unit"
run    = "cargo test -p store"
covers = "package"
level  = "unit"

[[check]]
id     = "search-unit"
run    = "pytest search/tests"
covers = ["search/", "store/schema/"]
also   = ["fixtures/queries/"]
env    = { SEARCH_BACKEND = "sqlite" }
level  = "unit"

[[check]]
id        = "notes-integration"
run       = "scripts/itest.sh"
runner    = "junit"
results   = "out/itest.xml"
tools     = ["docker"]
platforms = ["macos-arm64", "linux-x86_64"]
level     = "integration"
```

| Field | Meaning | Default |
|---|---|---|
| `id` | The check's name in every report, and the name of its folder of receipts | required |
| `run` | The command, run from the file's folder with no shell. A list of words, or a string split into words as a shell would split it, with quotes kept together and no variables, wildcards or pipes. A command that needs a shell says so: `sh -c '...'` | required |
| `kind` | What kind of proof it is: `test`, `command`, `drive`, `measure`, `model` (sections 10 and 15) | `test` |
| `runner` | Which adapter reads the results (section 10) | worked out from `run` |
| `covers` | The code the receipt stands for: a list of paths and globs (Bob, 2026-11-23), or `"package"` to take it from the build manifest | the whole repository |
| `package` | For `covers = "package"`: which package, when the runner cannot tell it from the command or from the file's folder | worked out |
| `also` | Paths in the repository that the run reads and that are outside `covers`: fixtures, test scripts. `also` wins over `ignore` | none |
| `outside` | What the run depends on that is not in the repository: a file git ignores, a checkout beside the repository. Its state is recorded in the receipt (section 8) | none |
| `ignore` | File names a build rewrites that are not a code change. Naming a lockfile here trades safety for fewer runs, and `ccjin checks` says so | none |
| `env` | Variables Jin sets for the run, with their values. They are part of the check's definition. Nothing is read from the caller's environment into the key | none |
| `tools` | Programs the check needs. A missing one makes the check `not available`. The version of each is recorded in the receipt, and a receipt answers `ccjin run` only where each version is the one this machine has now (section 8). The runner adds its own | per runner |
| `platforms` | Platforms that must each have a proof of their own, by operating system and architecture | one proof, from any platform, is enough, unless another platform's newest receipt failed (section 8) |
| `level` | A label: `unit`, `zone`, `integration`, `full`, or any word. A receipt of one level never answers for another | none |
| `fresh` | Always run; never answered from a receipt. Its receipt is a record with an age, not an answer (section 12) | false; true for `measure` |
| `flaky_ok` | A `flaky` verdict counts as proven for this check (section 9). It changes how a verdict is counted, not what runs, so it is not part of the check's definition, and setting it runs nothing again | false |
| `limit` | A wall-clock limit for the run | none |
| `idle` | How long a run may print nothing while its whole process tree uses under 1% of a CPU before it is `hung` (section 11): seconds, or a time such as `"90s"`, `"10m"` or `"2h"`. Like `limit`, it changes when a run is stopped, not what a finished run proves, so it is not part of the check's definition, and setting it runs nothing again | 600 seconds |
| `numbers` | For a `measure`, each number the run prints and its limit: `numbers = { p50_ms = { max = 40 }, qps = { min = 900 } }`. The limits are part of the check's definition (Bob, 2026-11-21); the order the numbers are written in is not, but the receipt keeps them in that order, and a reason names them in it | none |
| `parallel` | The check may run while another check runs in the same folder | false |
| `results` | A results file the run writes, for the `junit` and `tap` runners | none |
| `broken_when` | Extra phrases that mean the run broke and says nothing about the code | per runner |

There is no `signed` field: every receipt is signed (section 7), and the reader refuses the field with its fix (`CHARTER-jin.md`).

**Rules for the file.** Every `jin.toml` that git knows in the repository is read, as the folder holds it (section 8). One the folder's sparse patterns leave out is read from the folder's index in a git folder, or from `@` in a jj one, so a sparse folder declares the checks a full one does. One the folder has deleted is the folder's own edit: it is not read, its checks are not declared there, and where it is the top `jin.toml`, `ccjin init` may propose a new one. An id is unique across the repository; a second use is an error that names both places. A `test` check whose runner cannot be worked out is an error too, with the fix: name the runner, or make the check a `command`. Paths are relative to the file's folder. A `covers` item with `*` or `?` is a glob, anchored at the file's folder like a path: `*` matches any run of characters but `/`, `?` one character but `/`, and a glob covers each path it matches and everything under it. `**` is refused, since a glob already reaches every depth under what it matches, and `ccjin checks` names a glob that matches no path git tracks. `also` takes paths only: an `also` item holding `*` or `?` is refused, whether it was meant as a glob or names a file whose name holds one. A glob whose tracked paths are none of them checked out in the folder (a sparse folder, or files removed from disk) gets the note "matches no checked-out file" instead, and the exit code is unchanged (Bob, 2026-11-24). The file that `run` starts, when it is in the repository and is not a `jin.toml`, is always covered; Jin adds no other folder by itself, so a folder of test scripts is named in `also`. `validation/jin/`, `.jin/` and every `jin.toml` are never part of what any check covers: a check's own definition is already in its key (section 8), so a change to another check in the same file runs nothing again.

**A repository takes up shared receipts by having a check file.** `ccjin init` reads the repository's build files and proposes a `jin.toml`, never overwriting one. Before it writes the file it makes a learning run of each check it proposes (section 8, "A learning run") and adds to that check's `also` each path the run read that its cover leaves out (Bob, 2026-12-02). A path `also` cannot hold, one whose name holds `*` or `?`, is not written; the check's note names it with the folder to add instead. A check whose run could not be seen whole, or did not end, is written as drafted, with a note naming why. `--no-learn` writes the draft and runs nothing. It makes `validation/jin/`, and writes one line into `.gitattributes`, in place of its earlier line where that is there, that keeps receipts out of diffs and out of git's text merges (section 7, "Out of review").

**With no file,** `ccjin run -- <command>` runs that command as a check that covers the whole repository; its id is the command's own words. Its receipt is kept in the store only, and `ccjin status` lists it from there. It saves a second run on this machine and proves nothing to anyone else; `ccjin status` lists it apart and marks it local.

Jin runs only what the file declares, as the user who called it. That is the same trust as running the project's own test command.

## 5. What the agent sees

```
$ ccjin run
store-unit    test  proven         214 tests            receipt 3fa9c2e1b07d55a0, macos-arm64; nothing it covers has changed; not run again
search-unit   test  failed         88 tests, 2 failed   ran 41 s
  search/tests/test_filters.py:57  test_date_range_is_inclusive
    assert 3 == 4
  search/tests/test_filters.py:91  test_empty_query_matches_all
    IndexError: list index out of range
  receipt: validation/jin/search-unit/8b21d04c7e11a3f2.json
  whole output: ccjin show 8b21d04c7e11a3f2 --log
notes-integration  test  not available  it names the tool docker, which is not installed

3 checks: 1 proven, 1 failed, 1 not available
next: fix the 2 failing tests above, then run: ccjin run search-unit --failed
```

```
$ ccjin status
store-unit    test  proven     on this code   receipt 3fa9c2e1b07d55a0  (unit; macos-arm64; covers store/, Cargo.lock)
search-unit   test  unproven   search/filters.py changed since receipt 8b21d04c7e11a3f2 (failed)
next: ccjin run
```

Every reply ends with the next step, but for `--version` and help (section 16). `--json` gives the same facts as one object. Nothing is started by `ccjin status`, and it writes nothing into the repository. A run that writes a receipt names the file, so whoever ran it saves the file with the work.

## 6. The verbs

An agent needs three. Scripts and reviewers use the rest.

| Verb | What it gives |
|---|---|
| `ccjin run [<check or path>...]` | Each selected check proven, failed or not: answered from a receipt where one holds, run where none does. Each whole run writes its receipt into `validation/jin/`. A path selects the checks declared at or under it, and the checks whose cover takes in a file at or under it, the cover being the set its receipts hash (`covers`, `also`, the file `run` starts, the runner's pin files); a check with no `covers` covers the whole repository, but a path selects it only when the check is declared at or under that path, so a narrow run never starts a whole suite by default (Bob, 2026-12-01, rollout plan: "runs only the checks covering those paths"). A check whose `"package"` cover cannot be resolved stays selected, so its `broken` report shows. A selector that is no check's id and names no path git tracks (no file, and no folder holding one) selects nothing: exit 2. `--sealed` runs in a clean checkout of exactly the code that was hashed (section 8). `--failed` runs only the tests that failed last time. `--reach <base>` runs only the tests that reach what changed since `<base>` (needs Tessera). `--only <tests>` runs a named set. `--failed`, `--reach` and `--only` cannot be combined. `--fresh` runs even where a receipt would answer. A receipt answers only where it was made on this machine's platform with the tool versions this machine has now (section 8); `--anywhere` lets a receipt from any platform and tool versions answer, its key and build still matching. `--here`, which that replaced, is still accepted and changes nothing. `--flaky-ok` counts a `flaky` check as proven for this call (section 9). `--level <label>` selects by level. `--live` also passes the run's output through, for a person watching. A receipt answers a run only when this same build of `ccjin` wrote it (section 7), so after a new build each check runs once again |
| `ccjin status [<check or path>...]` | What is proven on the code as it stands in this folder, and for what is not, what changed. Starts no check. It asks each tool its version and, as `ccjin run` does, counts only receipts from this machine's platform and tool versions (section 8); `--anywhere` counts one from any, and `--here` is still accepted and changes nothing. A path selects checks as it does for `ccjin run`. `--level <label>` selects by level. `--reach-ok` counts proof by reach (section 13). `--max-age <time>` counts the receipt of a `fresh` check that is younger than that. `--flaky-ok` counts a `flaky` check as proven (section 9). These four are on `ccjin proven` too |
| `ccjin show <receipt or check>` | One receipt: verdict, code, command, platform, tools, each failing test, and for a `measure` its numbers (section 7), each as `name=value unit`, since they are its evidence. Given a receipt's id, that receipt. Given a check, the receipt that answers for its code now, matched to this machine's platform and tool versions as for `ccjin status` (section 8), or from any platform and tool versions with `--anywhere`. Where none answers, the reply shows the newest receipt for the check's code that still stands, whatever its verdict (`hung`, `broken` and `no tests` included) and wherever it was made, and says that it does not answer here and why: its verdict, or the platform or tool that differs. The exit code is the first of these that applies (Bob, 2026-11-21 and 2026-11-23). Given a check: 6 where its folder holds a file that is not a receipt, naming the file (section 7), or where a platform the check names is still owed a proof, as `ccjin run` and `ccjin status` give, with `--log` too, wherever the log is; then 5 for a dispute with nothing answering, which shows the newest receipt in it, with `--log` too. Then, in either form: 0 with a next step where `--log` finds no log on this machine; 2 where no receipt for the check's code stands, as for a check never run, or the id names no receipt; otherwise the shown receipt's verdict code from section 9, whether it answers here or not. So a receipt named by its id never gives 6, or 5 for a dispute: it gives its own verdict code, or 0 under `--log` with no log here. `--log` prints the whole output where the log is on this machine; `--tests` lists every test |
| `ccjin proven <commit>` | Whether a commit is proven, check by check, read from the commit's own receipts. It needs no checkout and no store, and gives the same answer in every clone: it counts a receipt from any platform and tool versions. Starts no check; `--here` counts only receipts from this machine's platform and tool versions, and asks each tool its version (section 12). For landing scripts. `--sealed` counts only sealed runs. A receipt from any build counts, where its signature matches its build (section 7) |
| `ccjin reproduce <receipt>` | Runs the receipt's check again at its commit in a clean checkout and compares. `--at <commit>` runs it at another commit whose covered code is what ran (Bob, 2026-11-23). `ccjin reproduce --check <id> --at <commit> --claim <name>=<value>` runs a check at a commit and compares its number with a claim made somewhere else. `--tolerance` sets how far apart two numbers may be (section 14) |
| `ccjin checks` | Reads and checks every `jin.toml`: each check, its runner and whether it is installed, what it covers. It also checks every receipt file: its name against its text, and its signature against its build. Problems print as `file:line:col  what  fix`: the line and the column count from 1, and the column counts characters, so a byte that falls inside a character is shown as the position after that character. A note that changes no exit code, such as a glob that matches no checked-out file, prints as an indented `  note:` line under its check, and `--json` carries it in a `notes` member (Bob, 2026-11-24). A tool whose version cannot be read on this machine gets the note that its check runs every time here (section 8) |
| `ccjin init` | Proposes a `jin.toml` from the repository's build files after a learning run of each check it proposes (`--no-learn` skips it; section 4), makes `validation/jin/`, and writes its line into `.gitattributes` (section 7) |
| `ccjin learn [<check or path>...]` | Runs each selected check once, whole, with Jin's tracer watching every process the run starts, and reports each path git tracks that the run read and that the check's cover leaves out, as a problem in the check file with the `also` line that adds it (section 8, "A learning run"). It writes no receipt and answers nothing. A path selects checks as it does for `ccjin run` |
| `ccjin stats` | What `ccjin run` did on this machine: the calls, the checks run, the checks answered from a receipt, the time spent running and the time saved, in total and for each repository (section 16, "The record of runs"). `--since <time>` sets the start, 7 days back unless told otherwise. Starts no check |
| `ccjin clean` | Removes logs in the store older than a given age (`--older-than <time>`, 30 days unless told otherwise), counted from when the log was written, and the earlier results files moved into the store before a run (section 10) that were moved longer ago than that. A moved file whose move time cannot be read is kept. Nothing else needs sweeping: the next run of a check removes its receipts made under another key, and git history keeps the rest |
| `ccjin install`, `ccjin uninstall`, `ccjin help`, `ccjin --version` | As the other tools (section 16). `--version` prints one line, `ccjin <semver> (build <id>)`, with the build id (section 7) and no next step |

Every verb is safe to repeat. `ccjin run` twice is one run and one answer, except where the caller asks for a run with `--fresh` or the check is marked `fresh`. A whole run leaves a new file under `validation/jin/`, so the folder has something to save afterwards; that is the design, not a side effect.

## 7. The receipt, the directory and the store

**The directory: `validation/jin/`, at the top of the repository.** One file for each receipt, `validation/jin/<folder>/<id>.json`, tracked by git. It is the record, and it is all another machine needs. A check's folder is named after its id when the id is already a safe name on every platform: 1 to 64 bytes of lowercase letters, digits, `.`, `_` and `-`, not starting or ending with `.`, the part before the first `.` not a Windows device name (`con`, `prn`, `aux`, `nul`, `com0`–`com9`, `lpt0`–`lpt9`), and not ending in `-` and 16 hex digits. Any other id gets `<prefix>-<hash>`: the id lowercased with every other character made `-` (dots included), each run of `-` made one, none left first, cut to 40 bytes, none left last, and `check` when nothing is left (so `cargo test --workspace` becomes `cargo-test-workspace-<hash>`); then the first 16 hex digits of the SHA-256 of the id. The name is the same on every platform and for every run.

**The store: `.jin/`, at the top of the working folder, ignored by git.** An index of the directory, the logs, each run's full list of test results, the earlier results files moved out of the way before a run (section 10), the locks, and the receipts that are not shared (below). Jin makes the folder ignore itself, with a `.gitignore` inside it, so the repository's own ignore file is not touched. Delete the store and no answer changes: the index is built again from the directory on the next call, and `ccjin status` and `ccjin proven` say what they said before. A store copy is checked when the index is built: one that is not a receipt is passed over and noted, as if the store did not hold it. Where the directory holds that receipt, it answers in its place; where it does not, as for a receipt that is kept only in the store, the check is answered as if that receipt had never been made, and with nothing else to answer it is `unproven`. What goes with the store is local and is not part of any answer: the logs, the full test results, the moved results files, partial receipts, and the marks of runs that never finished.

**Read from the store, write to both.** Every answer is looked up in the store. Every whole run of a declared check writes its receipt to the store and to the directory. The store notices when the directory has changed under it, after a pull, a merge or a checkout, and reads it again. If the store holds a receipt for this code that is not in the directory, such as one made before an edit was undone, `ccjin run` writes that file into the directory before it answers, unless the directory holds a newer receipt for the same code and platform: a write-back never takes the place of a newer attempt (the newest governs, section 8), and the older receipt then answers nothing. A `--reach` receipt in the store for the same base and code is written back the same way, so a batch made smaller after it was proven by reach keeps that proof (Bob, 2026-11-23). `ccjin status` never writes: it calls such a check unproven and says a run will bring the receipt back. So no answer is ever given from the store alone, and what `ccjin status` says depends only on what is in the folder.

| | In the directory (shared) | In the store (local) |
|---|---|---|
| The receipt of a whole run of a declared check, whatever its verdict, except `not available` | Yes | Yes |
| A `not available` result | No: it is about the machine, not the code | Yes |
| The receipt of a `--reach` run | Yes | Yes |
| The receipt of a `--failed` or `--only` run | No: it proves nothing | Yes |
| The receipt of a run with no check file | No | Yes |
| The run's whole output | No: too big | Yes |
| Every test's result | No: the counts, the failures and the list of names | Yes |

**One receipt standing for each check and platform.** A new whole run of a check replaces that check's earlier receipts for the same platform: it stands in their place, and they answer nothing after it. Those made under another key (other covered code, or another definition of the check, section 8) are removed from the directory, and git history keeps any that were saved. Those made under the same key stay (Bob, 2026-12-07: "a side run must never overwrite a receipt a verdict counted"): the new receipt names them in its `replaces`, so every clone reads them as replaced, and whoever counted one can still read it where it was. So the directory grows only while the code stands still, by one receipt for each run under an unchanged key (a `fresh` check, `--fresh`, a new build, a new tool version, a changed outside input), and the next run under a new key takes it back to one. Where more than one receipt for a platform matches the code and none names the other, as after a merge, the one that started last stands; the clocks of two machines only roughly agree, and that is close enough for this. And in any one line of history the newest attempt on a platform is the one that stands for it, whatever its verdict: a pass cannot hide a later run that broke. A `not available` result is the exception. It writes nothing to the directory and replaces nothing, so a machine that lacks a tool cannot take away proof made on one that has it.

**Parallel work merges without conflicting text.** A file's name is its receipt's id, so two folders never write different text to the same path. Git can still report a conflict where two branches each replaced the same receipt, reading the old file as renamed two ways (Bob, 2026-12-09): it is resolved by keeping both new receipts, each with the text its own side wrote, and leaving out the one both replaced. Receipts are marked `merge=binary` (below), so git never writes a text merge of two receipts into one file; a file such a merge damaged anyway is not a receipt (below). After a merge a check may have two receipts. If neither matches the merged code, both are stale and the next run replaces them. If both match, are from the same platform and agree, the newer stands and the other answers nothing; both stay, as receipts under the same key do (above). If one is `proven` and the other `failed` on the same platform, and neither names the other in its `replaces`, the check is `disputed` (section 9); across platforms each platform's newest stands (section 8) (Bob, 2026-11-23). For a dispute a `flaky` receipt is a pass: beside a `failed` one it makes the check `disputed`, and beside a `proven` one the two agree and the newer stands. A merge can also drop a receipt that one side replaced and the other kept; the cost is a run, never a wrong answer. A receipt with no signature, or one that does not match its build (section 7, guard 4), proves nothing anywhere: it never answers, never takes part in a dispute and never gets another receipt removed. It still stands as the newest attempt on its platform, so it hides an older pass there, as a broken run does. When `ccjin run` keeps a valid signed newest receipt, it removes from the directory the older unsigned or mismatched receipts of the same check and platform: they prove nothing, so nothing can have counted them.

**Adding a receipt never changes what any check covers.** `validation/jin/` and `.jin/` are left out of every cover. So the commit that carries a receipt is still exactly the code the receipt is about, and a commit can hold the proof of itself.

**What a receipt holds.** One JSON file, written once under a temporary name and moved into place.

| Part | Holds |
|---|---|
| `id` | The first 16 hex digits of the SHA-256 of the receipt's text with the `id` and `signature` fields left out, keys sorted (Bob, 2026-11-24). It is the file's name. A file whose name does not match its text is not a receipt: Jin refuses it and names it, and only its check pays (below) |
| `build`, `signature` | The build id of the `ccjin` that wrote it, and the signature over the receipt's id with the key made from that build id (section 7, guard 4) |
| `check` | Its id, its kind, its level, and the check as declared, so the run can be repeated from the receipt alone: every field from the check file, `limit` and the others the hash leaves out included, and for a `measure` its numbers with their limits. Two fields are left out: `idle` and `flaky_ok` (section 4), which are read from the check file whenever they are needed. Beside it, the definition's hash, which counts only the fields section 8 names as the check's definition. The hashed text begins with the header `tensile-check-definition 2`, which keeps its old name through the rename so that committed receipts still match; it appears in no output. The kind is the grade of the evidence (section 9) |
| `code` | The hash of the covered code before the run and after it, the covered paths, how the cover was decided (`whole`, `declared`, `package`), the commit the folder stood on and whether the folder was clean, meaning it held no edit of its own against that commit (a tracked path the folder's sparse patterns leave out is not an edit, section 8, unless a change to it is staged, in a git folder, or held in `@` against the commit below it, in a jj folder (section 14); so a sparse folder with nothing changed inside its patterns and no such change outside them is clean; a file git neither tracks nor ignores is the folder's own edit, inside the patterns or out; nothing under `validation/jin/` or `.jin/` is an edit, whoever wrote or removed it, since no cover takes them in (above), so a check that runs after another in the same folder is still clean), whether the run was sealed, and the state of anything named in `outside` |
| `platform`, `tools`, `machine` | The operating system and architecture; each tool and its version, where a declared tool whose version cannot be read is recorded as `(unreadable)` (Bob, 2026-11-23), and a tool whose version a pinning file in the cover fixes is not recorded (section 8); and a label for the machine, which is the name set in that machine's own config or else a short hash of its host name |
| `outcome` | `proven`, `failed`, `flaky`, `no tests`, `hung`, `broken` or `not available`, with the reason and the exit code |
| `tests` | Counts of passed, failed and skipped; for each failing test its name, its place and its message; the hash of the list of test names; the names of the skipped tests (Bob, 2026-11-21, so a dispute names exactly the tests that both passed and failed); and the names of tests that ran in the check's earlier receipt and did not run in this one. For a `command` check these are what its runner read where it found its tool's test results in the output; where it found none, the receipt says the tests were not counted, and never records a count of 0 for them (section 10) |
| `flaky` | For each test that failed and then passed in the same run, on Jin's rerun or on the test tool's own retry (section 11): its name, and its place and message from the first failing run or attempt where the output shows them. Left out when empty |
| `numbers` | For a `measure`: each named number, its value and its unit |
| `selection` | `all`, `reach` or `only`. For `only`: the test names the caller gave (section 13). For `reach`: the tests selected, the base commit, and the whole-run receipt the rest stand on, carried whole inside this one so that nothing outside the commit is needed to check it |
| `time` | When it started, wall seconds, CPU seconds of the whole process tree, build seconds apart from test seconds where the runner can tell, and the machine's load at the start. Each time carries a word (MISSIONS-from-gortex-2026-11-28.md, Jin item 4): `durations` is an optional `{wall, cpu, build}`, each one of `measured`, `pending`, `not_observed`, `not_applicable` or `invalid_order`; with `durations` present, all three of `wall_seconds`, `cpu_seconds` and `build_seconds` are always there, a number when `measured` (zero is a valid measurement) and null otherwise: a time never stands in as zero. Without `durations`, wall and CPU are numbers. A text with a time key missing, a `measured` time null, or a time not measured holding a number is not a receipt. An answer shows a time that was not measured as its word, never as a number |
| `log` | The log's length in characters and its hash. The log itself is in the store of the machine that ran it |
| `reproduces`, `replaces`, `settles` | For a `ccjin reproduce` run: the receipt it repeats or the claim it tests, the tolerance used, and whether it agreed. For every whole run: the receipts of the check under the same key and platform that it found in the directory and now stands in place of, which stay there (above). For a run that settled a dispute: in `settles`, the receipts that disagreed, which its `replaces` names too. Any other run has no `settles`, so a rerun under an unchanged key is never read as having settled one |

**The list of test names travels too,** once for each distinct list: `validation/jin/<folder>/tests-<hash>.txt`, in the check's folder, one name to a line, sorted. A receipt names its list by hash. The file is rewritten only when the set of tests changes, so the next run can be compared with it in any clone. What a run found missing is written into its own receipt, so the finding stays when the older list is gone. A receipt whose list is no longer in the tree, as can happen after a merge, is still a receipt; the next run says it had no earlier list to compare with.

**A file that is not a receipt** (Bob, 2026-12-09). A file in a receipt's place, `validation/jin/<folder>/<name>.json`, whose text is not a receipt or does not match its name, such as one a text merge damaged, answers nothing and is never passed over as if it were absent: it may be its check's newest attempt or name the receipts that attempt replaced, so passing it over could let an older pass stand again (above). Only the check whose folder holds it pays. `ccjin status`, `ccjin proven` and `ccjin show` answer that check `unproven` (6), with why naming the file, and `ccjin run` does not run it: it names the file and exits 2. Every other check is answered and run as usual. `ccjin checks` names every such file and exits 2 (guard 2, below); one in a folder no declared check owns costs no check anything. The next step names the file: remove it, or restore it from history.

**A shared receipt is scrubbed.** It goes forward with the code, so it holds no path outside the repository that was worked out on the machine (paths are written from the repository's top; an `outside` entry is written exactly as the check file declares it, absolute or relative, since those are the check file's own words, and never expanded, followed or made absolute), no host name, no value from the caller's environment and no log. Values of 8 characters or more are taken out wherever they appear; the values of `USER`, `LOGNAME` and `HOME` are taken out whatever their length, as they name the person and the machine (Bob, 2026-11-21), and so are `USERNAME` and `USERPROFILE`, their Windows names. Each value, and the host name, comes out whole, a space inside it included, so cutting a path at a space never leaves part of one behind. Where values overlap in the text, the whole stretch they cover comes out as one, so no part of any of them shows; a stretch that holds the whole host name is marked as the host, so a host name that holds the person's name goes as the host. A person's value or a host name shorter than 8 characters is taken out where it stands as a word of its own. Inside a longer word it is left alone: taking it out there would wreck the text, and it never shows as the name. The check's definition holds only what the check file says, a measure's numbers and limits included, and that file is already in the repository, so it adds nothing new. A flaky test's name, place and message are scrubbed as a failing test's are. A failing test's message is cut at a fixed length, and anything in it that looks like a key or a token is taken out. Test names get the same treatment, in the receipt and in the list: a name that looks as if it holds a secret is replaced by its hash, which still compares. orchestrate scrubs text in the same way before it posts it.

**Receipts go forward** (Bob, above). MOOTx01 keeps its evidence under `docs/validation/`, which its own page calls "The evidence layer", and ships each release with a minisign-signed list of checksums. Receipts are of that kind: what the code shows for itself. Anyone who clones the repository can ask `ccjin proven HEAD` and see what was proven, on which platform and with which tools, and can run `ccjin reproduce` to check it. A receipt goes forward with the check it belongs to: where a check is left behind, so are its receipts. Where the Backporter changes the code on its way to `main`, a receipt counts there only if the covered code on `main` is what ran; otherwise the checks run again there.

**Keeping receipts honest.** A receipt is an ordinary file in the place agents edit, so making one up is easier than if it sat beside git. The guards:

1. The name is the hash of the text. That shows a receipt changed by mistake or by a careless hand. It does not stop one made up with care, since whoever writes the text can work out the name.
2. `ccjin checks` checks every receipt file and exits 2 on one whose name and text do not agree. A harness can run it at any gate.
3. Only `ccjin` writes under `validation/jin/`. Jin cannot hold that rule from inside; a harness holds it with a hook, or Tao with a rule.
4. Signing with a key built in (`CHARTER-jin.md`; Bob, 2026-11-24). Every build of `ccjin` has a build id, made when it is compiled: the full commit it was built from; that commit and `+` and 12 hex digits of a hash of the changes, when the tree was not clean; and with no git at hand, the commit the packager names in `CCJIN_BUILD_COMMIT`, or else `src+` and a hash of the sources. `ccjin --version` prints it. The key is the SHA-256 of a fixed tag and the build id, so nothing is stored and nothing is set up, on any platform. Every receipt carries its `build` and a `signature`, the HMAC-SHA256 of its id with that key; the id is the hash of the whole text but the signature, so the signature covers every byte. A receipt with no signature, or one that does not match its build, counts as absent everywhere (section 7). `ccjin status` and `ccjin proven` accept a receipt from any build whose signature matches; `ccjin run` answers only from a receipt this same build wrote, so a new build runs each check once more. Anyone who knows a build id can work out its key. That is accepted (Bob: "a 0.00001% chance"): the guard stops a receipt made by hand or copied carelessly, not a determined forger.
5. `ccjin reproduce` is the check on any single receipt, and a landing step that wants more asks for sealed runs (section 8).

**Out of review.** The line `ccjin init` writes into `.gitattributes` is `validation/jin/** -diff merge=binary`, so receipts do not fill the diffs a reviewer reads and git never merges two receipts' text into one file (Bob, 2026-12-09; above). Where `.gitattributes` holds a line equal to the earlier one, `validation/jin/** -diff`, `ccjin init` puts the new line in its place; otherwise it adds the new line, and it leaves every other line as it is.

**Sparse folders.** `jin.toml` and `validation/jin/` have to be present in every folder a check runs in. Where they are not checked out, `ccjin run` and `ccjin learn` refuse with the fix (section 8).

**A run that never finished.** If Jin itself is killed or interrupted there is no receipt. A run that Jin stops because it hung does leave one, with the verdict `hung`. Each attempt is marked in the store when it starts, with its key and its process. A mark whose process is gone and that has no receipt is a run that never finished: on that machine `ccjin run` runs the check again, whatever the directory holds. The mark changes what `ccjin run` does there, not what `ccjin status` or `ccjin proven` say, and it goes if the store is deleted.

**Evidence outlives cleanup.** Jin stops what it started and removes nothing else. In the directory it removes only receipts of the check it just ran, on its platform: those made under another key, and unsigned or mismatched ones (above); and the lists of test names that no receipt refers to any more. Logs in the store, and the earlier results files moved there before a run (section 10), are removed only by `ccjin clean`.

## 8. When a receipt answers

A receipt answers a run when it is of a whole run (section 13), its key is the key of the code in front of it, this same build of `ccjin` wrote and signed it (section 7, guard 4), and it was made on this machine's platform with the tool versions this machine has now (below). **The key is made only of what is in the repository,** so every machine works out the same key for the same code.

| Part of the key | Why |
|---|---|
| The covered code, by content | zone-tool: "it is the content, not the commit". Edits not yet saved and untracked files under the covered paths count. The hash is taken over each covered file's path, kind (file, link, executable or not) and content, whether git tracks the file yet or not, so committing the same files does not change it. Kind and content are taken as `git add` would store them from this folder: the end-of-line conversion and clean filters that the repository's attributes and the machine's git config apply, and the kind git records (the index's, where `core.filemode` or `core.symlinks` is off). So a checkout with CRLF line ends hashes as its LF commit on every platform, and `ccjin proven`, which reads the commit's blobs, gets the same hash. A link's content is its target, as git stores it: a link is never followed, so one that points nowhere or at a folder hashes as any other. Where git cannot give that stored form, as when a clean filter fails, the files read from the folder are hashed by their bytes as they stand. Such a key matches only a receipt made from the same bytes: where they differ from what git would store, the check runs again and `ccjin proven` does not count its receipt, but no answer is wrong. A submodule counts by its commit and by the content of any change in it not yet committed |
| The check's definition | Its command, runner, kind, level, cover, `also`, the file its command starts (`starts`), `env`, and its `numbers` with their limits (Bob, 2026-11-21: loosening a limit makes the check run again). A run corrected by its command alone must run (section 18). A unit result never answers for an integration run |

**What is not in the key, and why.**

- **The platform and the tool versions.** They are recorded in every receipt and shown with every answer, and they are matched beside the key, not put in it (Bob, 2026-12-02: "a receipt answers only for the same tool versions and platform as now"). `ccjin run` and `ccjin status` count a receipt only where its platform is this machine's and each tool it records has the version this machine has now, so a new compiler on a machine makes each check that uses it run once again there. A tool recorded as `(unreadable)`, or whose version cannot be read now, never matches, and the check runs. Of a platform's receipts the newest still governs (section 7); it answers only where its tool versions also match, and where they do not the check runs again and its receipt replaces that one. The reply names the platform or the tool that differs. `--anywhere` widens one call to any platform and tool versions. That match judges this machine's own platform. For a check that names `platforms`, each other platform it names is judged by its own newest receipt as recorded, since its tools cannot be read here and no run here can replace it: whatever its tool versions, outside state and build, where its signature matches its build (section 7, guard 4), as `ccjin status` and `ccjin proven` accept any build. `ccjin run` and `ccjin status` call such a check proven with a matching receipt from this machine and a proven one from each other platform it names, `failed` where any named platform's newest is `failed` (then `flaky` where one is and flaky does not count, as above), and owe each named platform where no proof stands: none, or a newest that answers nothing (`no tests`, `hung`, `broken`), whose verdict the reply names. Another platform's receipt never answers a run here: `ccjin run` makes this machine's part when no receipt of this machine's answers, even when another platform's has already made the check `failed`. `ccjin status` shows this machine's receipt as the answer and each other named platform's newest beside it. Without `platforms`, `ccjin run` and `ccjin status` look at this machine's platform alone, and the rule across platforms of section 12 is `ccjin proven`'s. `ccjin proven` reads the commit alone and counts a receipt from any platform and tool versions unless asked with `--here` (section 12), so every clone gives it the same answer. A repository that needs proof on each platform says so with `platforms`. A toolchain the repository pins is a file, and each runner adds the files that pin its toolchain and its dependencies to the cover of every check it runs, whatever `covers` says. So changing a pin changes the covered code for every machine. A tool whose version such a file fixes is neither asked nor recorded, since the key already holds it: a `pytest` run as `<launcher> run pytest` by poetry, uv, pipenv, pdm or rye, where that launcher's lock at the top of the repository names `pytest` and, for uv, no setting in the check's `env` moves the run off that project. Asking it would mean starting the launcher, which may build an environment. A `pytest` started through `env` or `python -m` is asked as a plain one is; any other a launcher starts (another shape, a lock that does not name it, hatch, `pipx run`, `uvx`) is recorded `(unreadable)` unasked, so the check runs again rather than answer for a version Jin did not see.
- **The caller's environment.** Nothing is read from it into the key. A variable that changes which tests run is set by the check itself, in `env`, and so is part of the definition.
- **Anything outside the repository** (below).

Only `proven`, `failed` and `flaky` answer. A receipt that is `no tests`, `hung`, `broken` or `not available` never answers; the check runs again. Four more rules guard against a false answer.

- **The newest attempt governs.** A whole run replaces the check's earlier receipts for its platform (section 7), and where two match the code the one that started last stands. So a run that could not finish leaves nothing older on that platform to answer in its place.
- **The code must have stood still.** The covered code is hashed before the run and again after it. If the two differ, something changed under the run. The failures are still listed, the verdict is `broken` with that reason, and the receipt answers nothing and proves nothing. A check that writes into its own covered paths will always be in this state, and `ccjin checks` names it. An edit made and undone while the run goes on is not seen this way. A caller that needs more asks for a sealed run.
- **A sealed run is cut off from the folder.** `ccjin run --sealed` writes out the files git sees in the folder, the saved ones and the unsaved ones alike (the hash covers only the cover; Bob, 2026-11-20), into a scratch folder and runs there. No one editing the folder can change the code under it. What the run does to its own scratch copy is caught only by the hash before and after, as above. On Windows the copy records executables and links by their kind as git has them, so the hash is the same on every platform. A clean nested repository or submodule is copied with the rest. Where one has changes not yet committed, a sealed run refuses and says to save them first. A declared submodule that is absent or empty is recorded at the commit it is pinned to (Bob, 2026-11-21). It costs a copy and a cold build, so it is for the step where the proof matters, such as landing, and `ccjin proven --sealed` counts only such receipts. The receipt is written to the folder that asked, not to the scratch one.
- **Receipts that disagree answer nothing.** If, after a merge, one receipt that matches the code is `proven` and another from the same platform is `failed`, and neither names the other in its `replaces` (section 7), the check is `disputed` (section 9). Across platforms there is no dispute: each platform's newest receipt stands, and a `failed` receipt on any platform that counts makes the check `failed`, naming the platform; it is never `proven`. Where none is `failed` and one is `flaky`, the check is `flaky`, naming the platform. A pass on one platform beside a fail on another is a real result about the second, and no fresh run on one machine could settle it as a dispute. A repository that does not count a platform says so with `platforms` (Bob, 2026-11-22). A `broken` or `hung` run beside a pass is not a dispute.

**What makes a check run again, and what does not.**

| Change | Runs again |
|---|---|
| A file under `covers` or `also`, saved or not | Yes |
| The check's entry in `jin.toml`: its command, a value in its `env`, its cover | Yes |
| A file that pins the toolchain or the dependencies, such as `rust-toolchain.toml` or a lockfile | Yes: the runner adds it to every cover |
| A file outside what the check covers | No |
| A receipt added or replaced under `validation/jin/` | No |
| A new commit, a rebase or a squash that leaves the covered code the same | No |
| A file named in `ignore` | No |
| The folder: the same code in another folder, or in another clone that has the commit, on the same platform with the same tool versions | No |
| The platform, or a tool's version on this machine, where the repository does not pin it | Yes, for `ccjin run` and `ccjin status`, unless widened with `--anywhere`; `ccjin proven` only with `--here` |

The rows about commits and about folders are the ones that change a team's day. When Wuji moves a request onto a zone that has moved, only the checks whose covered code the move changed run again. When a zone's work becomes one squash, the squash is proven by the runs already made, if the code is the same, and it carries their receipts.

**How wide the cover is.** Three choices, each narrower than the last, and each receipt records which was used.

1. **The whole repository** (the default), apart from Jin's own two folders. Any change to a file git sees makes the receipt stale. It is the safe choice.
2. **Declared paths.** The receipt stands until something under them changes. It is as right as the list.
3. **`"package"`.** The runner reads the build manifest: the package that holds the tests, every local package it depends on by path, followed through, and the files at the top of the repository other than its `.md` files and its `jin.toml` (section 4). It adds what it can find out: a path outside the package that a test's source names by a relative path. zone-tool does all of this today for Cargo and Swift packages, and adds the folder that holds the test scripts. What the runner cannot find out has to be named in `also`. A run works out this cover once, from the manifests as they stand before it starts, and uses that one answer throughout: for the key and the covered paths its receipt names, for the hash after the run (which reads the files under those paths again, manifests included, so an edited manifest still breaks the run), and in a learning run for telling the reads inside the cover from those outside it and for the files that are the tool finding its way. So a run that edits a manifest cannot move its own cover.

**Inputs outside the repository.** A file git ignores, or a checkout beside the repository, cannot be part of a key that every machine can work out. A check that depends on one names it in `outside`. Its state is recorded in the receipt: a hash of its content, or for a checkout its commit and any change not yet committed. A version-control store is never hashed as content, at any depth: a checkout or a git store found inside counts by its commit (a checkout with its changes too), and a `.jj` entry, a folder, a file or a link, is never read. A folder whose `.git` git passes over as no repository, such as an empty or broken one, holds no store: it is read as any other folder, its `.git` included, which costs a run and never gives a wrong answer. A jj workspace git cannot see (one with no `.git`), named or found inside, counts by what it holds as it stands, since its store does not move with `@`: the content of every file outside `.jj` that its `.gitignore` files do not ignore, and of every file `@` holds even where they do. A file it ignores and `@` does not hold counts no more than one a git checkout ignores, and nor does a checkout or a git store under a folder it ignores; a check that reads one names it in `outside` itself. Where the ignore files or jj cannot answer, every file outside `.jj` counts, which costs a run and never gives a wrong answer. `ccjin status` and `ccjin proven` do not look at the outside inputs on the machine: the receipt counts, and the line says which outside inputs it rested on, the same in every clone. `ccjin run` does look, because it is about to act: where the outside state on this machine differs from the receipt's, it runs the check again. The outside state partitions nothing: of a platform's receipts for the code the newest still governs (section 7), whatever outside state it was made under. It answers only where its outside state matches this machine's, and where it does not the check runs again and its receipt replaces that one, as for the tool versions above. An older receipt made under this machine's outside state does not answer in its place.

**What a receipt cannot know.** A build's output and anything else git ignores are not hashed unless named in `outside`. Nor is where the folder is, which branch is checked out, the time zone, a variable the check does not set, or anything on the network. A check that depends on one of these is marked `fresh`. This is the limit of every receipt: it stands for the code and for what the check declares, not for the state of the machine it ran on.

**A learning run.** A receipt stands while nothing its cover takes in changes, so a file the check reads that its cover leaves out can change without the check running again: the receipt is only as right as the cover (Bob, 2026-12-02). `ccjin learn` finds those files. It runs each selected check once, whole, in the folder, with its own command and `env`, while Jin's tracer watches every process the run starts, and records each path a process opened, read, listed or asked about. It reports each path git tracks that the check's cover leaves out, other than Jin's own (`validation/jin/`, `.jin/` and every `jin.toml`), as a problem in the check file: `<jin.toml>:<line>:<col>  check <id> read <path>, which its cover leaves out  add "<path>" to also`. A folder is named as the folder when every tracked file in it was read and every one is left out of the cover, none taken out by `ignore`, since an `also` on the folder would bring an ignored file back; otherwise its files are named one by one. A path whose name holds `*` or `?` cannot be written in `also` (section 4), so its line names the nearest folder above it whose path holds neither: `add "<folder>" to also`. A path git does not track, such as a build's output, and a path outside the repository, which is for `outside`, are not reported. Nor are the files a runner names as its tool finding its way rather than inputs of the tests, such as the manifests of the workspace members a Cargo package does not depend on. Nor is the check's own `results` file, which the run writes: it is the run's output, not its input. An earlier file at that path is moved into the store before a learning run too, and the report names where it went (section 10). A path the check's `ignore` takes out of the cover is the repository's choice and is not a problem either, since an `also` line would undo it; it prints as a note under the check, which changes no exit code, so the choice stays in view. A run whose tests failed still ran to its end, so its reads count. The run's verdict is shown, but a learning run writes no receipt and answers nothing: the tracer slows the run, and what it reports may change the cover. All it may leave in the store is that moved results file, and the `.gitignore` in its folder that keeps the store out of git (section 7).

The tracer is Jin's own, started by `procio` with the run, and needs nothing installed and no administrator. On Linux it follows the run's processes with `ptrace`. On macOS and Windows it loads a small library of Jin's into each process the run starts (on macOS through `DYLD_INSERT_LIBRARIES`), which reports each path the process uses and passes itself on to every process that one starts. Where part of a run cannot be watched, the report names the program and says that what it read was not seen, with the fix for its cause. On macOS a program the system protects (one under `/usr/bin`, `/bin`, `/sbin` or `/System`, such as `/usr/bin/swift` or `/bin/sh`) drops the library for itself and everything it starts: start the tool by a path outside those folders, or make the learning run on Linux; a program elsewhere that drops it, as a hardened program does, or as a script does when its interpreter is one the system protects (a wrapper script run by `/bin/sh`): make the learning run on Linux. On Linux a machine may forbid `ptrace`, by a container's or the kernel's security setting: make the learning run where `ptrace` is allowed; a 32-bit program's calls cannot be read: run a 64-bit build of it, or name what it reads in `also`; a call that could not be read while its program was alive: run `ccjin learn` again, and if that repeats, name what the program reads in `also`. On Windows a program the library cannot be loaded into, such as one built for another processor (a 32-bit program): run a build of it for this machine's processor, or make the learning run on Linux. On any of them, a tracer that cannot start on this machine: make the learning run on another machine. A learning run never calls a cover complete when part of the run was not seen.

`ccjin learn` exits 2 when a check read a path its cover leaves out; 5 when a run hung or broke, so what it would have read is not known, or when the runner cannot work out the files that tell its tool's own reads from the run's inputs (a manifest it cannot read or parse, a command cargo refuses, or a package name it finds in no folder or in two), in which case the report keeps the runner's error and gives that check no `also` line, since its reads cannot be told apart (a run that builds every member, at the top of a virtual workspace or with `--manifest-path` naming that workspace's manifest, is not this: its list is empty); 3 when part of a run could not be watched, or the tracer cannot start on this machine; and 0 when every selected check's run was seen whole and read nothing its cover leaves out. The first that applies wins, in that order. A `-p` name that cargo cannot select is a command cargo refuses, even when exactly one folder holds that package. cargo can select the package of the manifest it loads, a member of that manifest's workspace, or a package one of those depends on by path, directly or through another.

The hash is taken from git's tree plus the folder's own edits, so a sparse folder and a full one give the same hash for the same code. A sparse folder is one whose sparse patterns, git's or jj's, leave some tracked paths out: in a git folder a path the patterns leave out is hashed as the folder's index holds it, which is its commit with any change staged there, the folder's own edit; and a tracked path missing inside the patterns is a deletion, the folder's own edit too. In a jj folder the folder's commit is its working-copy commit `@` as jj last recorded it: `ccjin` never has jj record the folder again, since that would write to the repository. Inside the patterns the files are read from the folder as they stand, so an edit jj has not recorded yet counts all the same. In a jj folder a path the patterns leave out is as `@` holds it, and one `@` does not hold is deleted. A path `@` does not hold is never refused as not checked out. Jin reads every folder through git: its index, its attributes and the form `git add` would store. So a jj folder must be one git can see. A jj workspace with no `.git` of its own, one that is not colocated, is not a git repository (section 9, exit 2), even where it lies inside another repository's folder, and the next step is to run in a colocated jj folder or a git checkout. A check takes in its cover as its receipts hash it (`covers`, `also`, the file `run` starts and the runner's pin files, less what `ignore` takes out where `also` does not name it), its check file and `validation/jin/`, but not its `results` file, which the run writes. If a tracked path that a selected check takes in is not checked out in the folder, `ccjin run` and `ccjin learn` refuse, exit 2, and nothing runs, because a run without its files would fail for the wrong reason, and a learning run would read the wrong set. One refusal names every such path, for all the selected checks, each once and sorted (Bob, 2026-12-07: "a sparse folder reports every missing root file at once"). A folder is named once, as the folder, where every tracked path under it is left out and taken in: the topmost such folder. `validation/jin/` is always named on its own, never folded with a folder beside it into their parent. The refusal's last line is the fix, one command for all the paths where the tool takes several: in a jj folder `jj sparse set` with an `--add <path>` for each, else, where Wuji is installed, `ccwuji need <path>` for each, joined with `; `, else `git sparse-checkout add` with every path.

## 9. Verdicts and exit codes

**Never falsely proven.** Tao's rule is "Never falsely clean". Jin's is the same rule for runs.

| Verdict | Meaning | Answers later runs |
|---|---|---|
| `proven` | The check ran to its end and passed. For a `test`, at least one test ran. For a `command`, the exit code was 0 | Yes |
| `failed` | The check ran to its end and failed. This says something about the code | Yes |
| `flaky` | The check ran to its end and every test passed in the end, but at least one failed first and passed when run again in the same run, by Jin's one rerun or by the test tool's own retry (section 11). It counts as proven only where the check sets `flaky_ok = true` or the caller asks with `--flaky-ok`; otherwise it is not proven (Bob, 2026-12-02) | Yes |
| `no tests` | The run ended well and ran no test. A run of only skipped tests, or of only expected failures, is this | No |
| `hung` | No output, and the process tree used almost no CPU, for a whole window; or the run passed the check's own `limit`. Jin stopped it | No |
| `broken` | The run says nothing about the code as it stands: no disk space, a dependency that would not resolve, a build folder held by another build, a run that something other than Jin killed, results that could not be read (for cargo, a gap between the counts and the test lines is that only where a count says a test failed, section 10), covered code that changed during the run | No |
| `not available` | The runner or a tool the check needs is not installed | No |
| `disputed` | Two receipts from the same platform match this code, one `proven` or `flaky` and one `failed`, and neither names the other in its `replaces` (section 7). The tests that both passed and failed are named. Where any receipt in the dispute did not count its tests (section 10), no test is named, since none is known to have both passed and failed, and the report says the tests were not counted | No |
| `unproven` | (`ccjin status`, `ccjin proven`, and `ccjin show` given a check, only) No receipt answers for this code, or the check's folder holds a file that is not a receipt (section 7) | |

pstack's three answers map onto these: verified is `proven`, and `flaky` where it counts; not verified is `failed`; inconclusive is `flaky` where it does not count, `no tests`, `hung`, `broken`, `not available` and `disputed`.

**The grade of the evidence is the check's kind.** A `drive` ran the product. A `test` ran tests. A `command` may be no more than a type check. Every report names the kind beside the verdict, so "the unit tests pass" is never read as "the product was run". orchestrate keeps the same distinction as a grade on each task.

Exit codes are fixed. The first that applies wins. The caller decides what blocks.

| Code | Meaning |
|---|---|
| 2 | Usage error, a problem in a check file, a file under `validation/jin/` that is not a receipt (for `ccjin checks`, and for `ccjin run` of the check whose folder holds it; section 7), no check matches, not a git repository, a path a selected check takes in that a sparse folder has not checked out (section 8), a commit that does not resolve |
| 1 | At least one check failed |
| 5 | A run hung or broke, or a check is disputed |
| 3 | A check's runner or tool is not available; or, in a jj folder, jj is not installed and the answer needs jj's list of the paths the folder leaves out (section 8): `run`, `learn`, `status` and `show` by check always read it, `checks` and `init` only for a tracked check file that is not on disk. A jj that runs and fails is not this, nor is a git folder whose list cannot be made, as when git cannot read its index or its sparse patterns: either way the verbs that need the list, as above, stop as broken, 5, except that `status`, once it has read every check file (section 4), answers each check unproven, with why |
| 4 | A check ran no test |
| 7 | A check is `flaky`, and flaky does not count for it (Bob, 2026-12-02) |
| 6 | A check is unproven: no receipt answers (`ccjin status`, `ccjin proven`, and `ccjin show` given a check, section 6), or a `--failed` or `--only` run passed, which does not prove the check |
| 0 | Every selected check is proven, or `flaky` where flaky counts for it |

The last line names the next step by code: 1 "fix the failing tests above, then run: ccjin run <check> --failed"; 3 "install <tool>"; 4 "this check ran no test: see its command"; 5 "the run broke: <reason>; run again"; 7 "a test passed only when run again: see ccjin show <check>; fix it, or count it with --flaky-ok"; 6 "ccjin run", for a check still owed a platform it names "each platform the check names needs its own receipt: on <P2> and <P3>, run: ccjin run <check>", or after a partial pass "those tests pass; now the whole check: ccjin run <check>" (Bob, 2026-11-23).

`ccjin init` uses the same table: 0 when the file is written or kept, or no shape is found; 2 for an id clash, a build file that cannot be resolved, or a folder that is not a git repository; 5 when a disk read or write fails (Bob, 2026-11-23). What its learning runs find goes into `also` or into a note, and changes no exit code.

`ccjin clean` uses it too: 0 when the sweep is done, also when nothing was old enough or there is no store; 2 for a usage error, an age it cannot read, or a folder that is not a git repository; 5 when the store cannot be read or a file it should remove could not be removed. Its report says how many logs and moved results files it removed and that receipts are kept, or that nothing in the store was older than the age. A sweep that stopped part way also names what it had removed and the file it could not remove. Its last line is `ccjin run`, or after a 5 the reason and "run ccjin clean again". It never suggests a shorter age: what is swept is evidence, and the age is the caller's to choose.

**A receipt file that cannot be read** (a disk error, not a file whose text fails its name) is not shown to be no receipt, so it is never exit 2. `ccjin checks`, whose work is to check every receipt file, names it as a problem it could not check and exits 5, as `ccjin init` and `ccjin clean` do for a failed disk read; it never passes it. `ccjin status` answers from the store and reads a receipt's file only to name what changed since it: where that file cannot be read, the check is still `unproven` (6), and the reason says the receipt cannot be read and why. `ccjin proven` reads the receipts from the commit, and one it cannot read there might be the proof, so it cannot vouch for the commit: it names the file and exits 5.

A `--reach` run that passes on a valid base exits 0 and says "proven by reach": the caller asked for exactly that.

**A disagreement is a verdict.** A test that passed and failed on the same code proves nothing either way, so a disputed check is never reported as proven. It is settled by a new whole run, `ccjin run --fresh`. That run's receipt names the two that disagreed in its `settles` (section 7), so the record that the check once disagreed with itself goes forward with it, and every answer from that receipt says so. What to do about such a test is the caller's.

**What a run no longer contains is named.** A run's list of test names is compared with the list the check had when the run began. Tests that ran then and did not run now, whether removed or skipped, are listed by name, in the report and in the receipt. It is a fact, not a finding. Deleting a test that another test supersedes is right, and this list is what lets whoever checks the deletion see that no behaviour lost its last test.

## 10. Runners

A runner is the adapter for one test tool, as an engine is for one linter in Tao. Bob, 2026-11-20, of Tao: "We are building a general purpose tool so leaving linters for common language out is a short fall". The same holds for test tools.

An adapter does eight things: names the files that pin its toolchain and its dependencies, which go into every cover; names the files its tool reads only to find its way, which a learning run does not report (section 8, "A learning run"); says whether its tool is installed and at what version; reads the run's results into one entry per test, where each row of a table test is an entry of its own wherever the test tool reports it as one (pytest's parametrize, Go's subtests, Swift Testing's arguments, Rust's `rstest` or `test-case`), so that folding many test functions into one table loses nothing there and `--failed` runs the failing rows; a plain loop inside one test is one entry, which `ccjin show --tests` and the docs say once, in general: "one entry per test the tool reports; a loop inside a test is one entry" (Bob, 2026-11-21); says when no test ran; tells a build that failed from tests that failed, and gives the first errors of the build; builds the command that runs a named set of tests, for `--failed`, `--reach` and `--only`; and names the phrases that mean the run broke.

| Runner | Tool |
|---|---|
| `cargo` | `cargo test`, `cargo nextest` |
| `swift`, `xcodebuild` | `swift test`, `xcodebuild test` (XCTest and Swift Testing) |
| `pytest` | pytest, and unittest through it |
| `go` | `go test` |
| `jest`, `vitest` | The JavaScript and TypeScript runners |
| `junit` | Any tool that writes JUnit XML: Maven, Gradle, `dotnet test`, PHPUnit, RSpec, CTest, GoogleTest |
| `tap` | Any tool that writes TAP |

A check whose tool has none of these is of kind `command`: the exit code is the verdict, and Jin never runs any of its tests again (section 11). Its runner, named in `runner` or worked out from `run`, still reads the output, so that the receipt holds the count the run printed (Bob, 2026-12-07: "receipts must record the right test count"): where it finds its tool's test results there, as libtest's lines in the output of a `cargo test` command, the receipt records the counts and the failing tests it read, and they change neither the verdict nor the exit code. Where no runner finds any, there are no test entries, the receipt says the tests were not counted, never 0, and Jin cannot tell that no test ran. The report says so on every line for that check.

**Swift's build systems.** The swift runner reads `swift test` output from either of SwiftPM's build systems, Swift Build (the default) and native: the test lines come from XCTest and Swift Testing under both. A run that exits 0 with none of the lines the reader knows is `broken`, never `no tests` and never `proven`, and its reason says what was not recognised (Bob, 2026-11-22).

**Cargo's own count** (Bob, 2026-12-02, through creator). libtest ends each test binary's part of the run with its own count, `test result: ... P passed; F failed; ...`, and the cargo runner compares the counts with the test lines it read. Where every count says 0 failed, a gap between them never makes the run `broken`: the counts are libtest's, the verdict comes from them and the exit code as for any run, and the reason names the gap. No test is then listed as failed: a line that reads as a failure is not libtest's, so it gives its test no entry, and the reason names it. Where a count says a test failed and the lines do not show the same, the results could not be read and the run is `broken` (section 9). A test line on which a test's own output follows its status, as `test <name> ... ok<output>`, is read as that status.

**Launchers.** A launcher wraps a test tool a runner already reads: `yarn` and `bun` for JavaScript; `poetry`, `pipenv`, `pdm`, `hatch` and `rye` for Python. The reader is the tool's. What belongs to the launcher is how the test tool is found behind it and how a named set of tests is passed through it; each is checked against the real tool. Windows' `py` launcher waits for a Windows target. Under a launcher the runner does not know, the check runs whole and the report says it could not narrow (Bob, 2026-11-22).

**A results file must be this run's.** For `junit` and `tap`, Jin moves any file already at the path named in `results` out of the way before the run, into the store (`.jin/`), and the report names where it went. It is not this run's to remove, so it is kept there as a log is: only `ccjin clean` removes it, by its age from when Jin moved it (section 7, "Evidence outlives cleanup"). Whatever is at the path afterwards was written by the run. No file, or one that cannot be read, makes the run `broken`, never `proven`. A command that writes a false report is outside what Jin guards against: the check's command is trusted as the project's own.

codeteam-jj already reads four of these by pattern (`share/lane_ran_no_tests.py`, `lane_count_lines.py`, `lane_failing_files.py`): cargo, swift and xcodebuild, pytest, vitest. Their rules are the first test cases: a count of files is not a count of tests; a run of only skipped tests ran nothing; one empty part of a run does not outweigh another part that ran.

## 11. How a run is made

- **One place starts a program,** the `procio` crate, Jin's own; git alone is run by ccvcslib, which Jin pins (section 22, item 5). The run's output goes whole to the log in the store, not to the caller. While a run goes on, Jin prints one short line at intervals on stderr, so whatever called it can see it is alive. stdout carries only the report. `--live` passes the output through on stderr as well.
- **No wall-clock limit unless the check sets one.** A run is `hung` when it prints nothing and its whole process tree uses under 1% of a CPU for a full window: the check's `idle`, 600 seconds unless it sets one. If CPU use cannot be read, the run is not called hung. A run that passes the check's own `limit` is `hung` too (section 9), its reason naming the limit. Jin then stops the tree: the children first, a polite signal, and after 15 seconds a kill.
- **It stops what it started,** by process, never by name.
- **One run at a time in a folder.** A second caller waits, says that it is waiting at intervals so nothing above it takes the wait for a hang, and is then answered by the first run's receipt if the key is the same. A check marked `parallel = true` does not wait for other checks in its folder, and they do not wait for it: it waits only for another call of the same check. A call that changes a check's receipts, a run or a write-back (section 7), takes the folder's lock unless the check is parallel, then the check's own lock, always in that order, so two callers never each wait for the other.
- **The caller's environment is passed to the run,** so its tools work as they do by hand, with the variables in the check's `env` set on top. None of the caller's environment goes into the key or into the receipt.
- **A flaky test is rerun once, and recorded** (charter "always true" 2; Bob, 2026-11-28: "my rule about flakey test was to avoid lopping and deferrals"). When a test check's run reports failing tests, the runner runs those tests once more, alone, in the same run, through the command it builds for a named set (section 10). If every one passes, the check is `flaky` (section 9; Bob, 2026-12-02, in place of `proven`), and its receipt holds a `flaky` list: each test's name, place and message from the first failing run. A test the test tool itself retried in the same run until it passed (nextest's retries, surefire's flaky reports, Vitest's `retry`, pytest-rerunfailures) is flaky in the same way: it is listed with the place and message of its first failed attempt where the output shows them, Jin does not rerun it, and it makes the check `flaky` unless a test failed. The tool's output shows such a retry when it prints a failed attempt (nextest's `TRY 1 FAIL`, surefire's `<flakyFailure>`, pytest-rerunfailures' `RERUN` line) or marks a pass as coming after one (nextest's `FLAKY 2/3`, Vitest's `(retry x2)` on a passing test); a mark alone is enough. Where the output shows neither, the test is read as passed, since Jin cannot see a retry the tool does not report. If any fails again, the check is `failed` and the receipt shows the second run's output for it. A run that broke, hung, crashed or reported no results is never rerun; nor is a `command` check, even where its runner read its tests from the output (section 10). A failing test whose name the runner cannot narrow to (Swift's quoted names, Vitest names without ` > `, Go subtests of uneven depth) is not rerun and stays failed. The rerun's output follows the first run's in the log. A test is flaky only when every rerun test passed: a test missing from the rerun, or one that passed while another failed again, keeps its first-run entry and is not listed as flaky. There is never a second rerun, and Jin files no request about a flaky test: what repeated flaky records lead to is codeteam-jj's. `ccjin status`, `ccjin show` and `ccjin run` list a check's flaky tests, each with its place and name; `--json` carries the same list as a `flaky` member, `[{name, place, message}]`, always present and empty when none (on each check object; for `show`, inside `tests`; `ccjin reproduce --json` carries it too). A `flaky` receipt that is owed another platform's proof still lists its flaky tests.
- **Time is recorded so it can be compared:** CPU seconds as well as wall seconds, and the machine's load at the start. Build time is kept apart from test time where the runner can tell: the cargo and swift runners sum the build times their tool prints in the run's output (cargo's `Finished ... in T`, swift's `Build complete! (N sec)`), the rerun of failing tests included. Where none is printed, and for every other runner, the build is `not_observed` (section 7).

## 12. Proof at a commit

`ccjin proven <commit>` reads everything from the commit itself: `jin.toml`, the code each check covers, and the receipts under `validation/jin/`, all as they are in that commit's tree. It needs no checkout, no store and no network. **The answer is a function of the commit, so every clone gives the same one.**

A check is `proven` at a commit when a whole-run receipt in that commit matches the commit's covered code and the check's definition, and its verdict is `proven`, or `flaky` where flaky counts for the check (its `flaky_ok` in the commit's `jin.toml`, or `--flaky-ok`; section 9). A check that names `platforms` needs such a receipt from each. Without `platforms`, every platform counts: one `proven` receipt is enough unless another platform's newest receipt is `failed`, which makes the check `failed` there (section 8) (Bob, 2026-11-22). The other verdicts follow the same way, and a check with no matching receipt is `unproven`. For `covers = "package"` the build manifests are read from the commit's tree too.

```
$ ccjin proven 4c1e9a7 --level unit
store-unit    test  proven    receipt 3fa9c2e1b07d55a0  macos-arm64, cargo 1.83.0
search-unit   test  proven    receipt c07a11e5d2f04b19  macos-arm64, pytest 8.3.3
exit 0
```

The proof follows the code, not the commit's name. A receipt made in a folder with unsaved edits proves a commit only if the commit's covered code is exactly what ran. A rebase or a squash that leaves the covered code the same leaves it proven.

**At landing.** The step that lands work asks this one question of the tree it is about to publish. The receipts written while that tree was tested are saved with it. Receipts are outside every cover, so the commit that carries them is still the code that was tested, and proven code carries the proof of itself from then on.

**What a caller can narrow.** `ccjin run` and `ccjin status` match this machine's platform and tool versions by default (section 8); `ccjin proven` does so only when asked, because its answer is about the commit. `--here` counts only receipts made on this machine's platform with its tool versions, and for a check that names `platforms` judges each other named platform as `ccjin status` does (section 8); the answer then depends on who asks, and the report says so. `--sealed` counts only sealed runs. `--reach-ok` counts proof by reach (section 13). Each of these makes the question stricter; none of them changes what the commit holds. `--max-age` makes the answer depend on when it is asked, as `--here` makes it depend on who asks. Both are asked for; neither is ever the default. `--flaky-ok` loosens instead: it counts a `flaky` check as proven, and the answer is still the same in every clone.

A `fresh` check is never proven by an old run. `ccjin status` and `ccjin proven` show its newest receipt on this code with its age, and count it only under `--max-age`. Where the commit has no check file, there is nothing `ccjin proven` can require, and it exits 6.

## 13. Running less

- **`--failed`.** After a failed run, only the failing tests are run, through the runner's own filter. Their passing gives a partial receipt, kept in the store only, and exit 6. It does not prove the check: the next whole run does, and it is one run.
- **`--reach <base>`, with Tessera.** Jin asks Tessera which tests reach what changed since `<base>` (`ts affected`, with no limit on how far it follows callers, and counting as a test every file in which the runner's tool can hold one), runs those, and writes a receipt that says so: which tests ran, the base commit, and a copy of the whole-run receipt in that commit that the rest stand on. That receipt must be `proven`, or `flaky` where flaky counts for the check (section 9: its `flaky_ok` in the `jin.toml` in front of the run, or `--flaky-ok` on the call), with the same definition. Everything runs instead when there is no such receipt; when something changed since `<base>` that Tessera cannot place in the code, such as a fixture, a build file or a path under `also`; when Tessera's index is not current for the folder, or Tessera cannot answer; when a changed path is one the test tool reads with no import naming it, such as pytest's `conftest.py` or Cargo's `build.rs`; or when the runner cannot run the set by name. The page says this of landing today: "Tessera names the changed functions and the code that calls them, and the integration tests run for those."
- **`--only`.** The caller names the tests. The receipt records the list and is kept in the store only.

A partial receipt always says it is partial, in the report and in `--json`. It never answers a whole run. `ccjin status` and `ccjin proven` call a check proven only on a whole-run receipt. They count a reach receipt, together with the whole-run receipt it stands on, only when the caller asks with `--reach-ok`; The reach receipt carries that base receipt whole, so `ccjin proven` needs nothing but the commit, even after a squash has left the base commit behind. Without `--reach-ok` the check is `unproven` and the line says a reach receipt exists. So whether proof by reach is enough at a given step is the caller's choice, made in the open.

## 14. Reproduce

`ccjin reproduce <receipt>` makes a clean checkout of the receipt's commit in a scratch folder, runs the check there with a short list of environment variables, a scratch home folder and a time limit, and writes a second receipt that points at the first. The scratch folder is removed afterwards. Because receipts are in the repository, anyone with a clone can do this, on any machine.

- A `proven`, `flaky` or `failed` receipt reproduces when the two verdicts agree. As for a dispute (section 7), `flaky` is a pass: `proven` and `flaky` agree with each other, and `failed` agrees only with `failed`.
- A number reproduces when it has the same unit and the size of the difference, divided by the larger of the first value's size and 1, is within the tolerance (10% unless `--tolerance` says otherwise). This is orchestrate's rule.
- A claim made somewhere else needs no receipt. `ccjin reproduce --check <id> --at <commit> --claim <name>=<value>` runs the check at that commit in the same clean way and compares the number it prints with the one claimed. A claim with no unit takes the unit the check printed; a claim that writes a unit is compared with that unit (Bob, 2026-11-22).
- A receipt whose folder was not clean cannot be reproduced from its commit unless that commit's covered code is what ran, and the reply says so. `ccjin reproduce <receipt> --at <commit>` reproduces it at another commit whose covered code is what ran, such as the commit that carries the receipt. That is how a receipt made in a jj folder is reproduced: its recorded commit is the one below the working change (Bob, 2026-11-23).
- The exit code answers whether it reproduced, not what the second run's verdict was. It is 0 when the second run agreed and 1 when it did not. A second run that agreed exits 0 whatever its verdict, `failed` or `flaky` included; the reply shows that verdict and lists the run's flaky tests (section 11). Exit 7 is a run's answer and is not used here. Where there is nothing to compare, section 9's code for that applies first: 5 when the receipt cannot be reproduced from its commit or the second run hung or broke, 3 when a tool is missing, 4 when it ran no test.

The new receipt is kept in the store. Where the code it ran is the folder's own code now, it is also written to the directory as any whole run is, and it says which receipt it repeated and whether it agreed.

This is the mechanical half of two things: a number someone claims is run again before anyone acts on it, and a reviewer's finding stands on a run anyone can repeat. The logic to port is orchestrate's `scripts/measurements.ts` (MIT): a fresh checkout, an allowed list of variables, a scratch home, a limit, a tolerance.

## 15. The later kinds

The first build is the `test` and `command` kinds, `ccjin reproduce`, and the plain form of `measure`: one run that prints named numbers (`name=value unit`, one to a line), kept in the receipt and compared by `ccjin reproduce`. That is the mission's "A claimed number is run again". A `measure` is `proven` when it ran and printed every number it names, `failed` when a number is past a limit the check sets, and `broken` when a named number is missing. The rest follows later: `drive`, `model`, and `measure` with repeated runs. Each is a check in the same file, with a receipt of the same shape.

**`drive`: the real product is started and used.** Forge v1's reason stands: "A unit suite that passes is not the same as running the shipped artifact against a behavioral spec." Two forms.

```toml
[[check]]
id       = "web-smoke"
kind     = "drive"
launch   = "scripts/serve.sh"
ready    = "curl -fsS localhost:8080/health"
run      = "scripts/smoke.sh"
evidence = ["out/screens/*.png", "out/server.log"]
covers   = ["web/", "api/"]

[[check]]
id     = "cli-cases"
kind   = "drive"
build  = "cargo build --release -p cli"
run    = "target/release/notes"
cases  = "tests/cases.toml"
```

The first follows pstack's sections: launch, a readiness check, the drive, evidence, cleanup. Jin starts the product, waits until it is ready, runs the drive, keeps the evidence in the store and its hash in the receipt, and stops what it launched. The second is Forge v1's case table: each case gives the input and the output, exit code and crash markers to expect. A drive that could not start is `broken`, never `failed`.

**`measure`, in full.** Jin runs the check several times (five by default), keeps every value, the middle value and the spread, and compares with a limit or with an earlier receipt. A measure is always run fresh. The receipt carries CPU seconds and the machine's load, so two numbers can be compared fairly.

**`model`: a formal check.** Jin runs the checker and keeps the receipt. A model has one field more, `describes`: the code the model is about. When that code has changed since the model last did, the status says so, even though the model still passes. pstack's warning is the reason: a check that describes code can go stale and keep passing.

**No hunt for code no test reaches.** An earlier draft ran a mutation tool as a measure with a limit. It is out. The test study of 2026-11-20 (`test-bloat-study/HANDOFF-for-planning-model.md`, F4) shows what such a hunt does to a suite: reviewers went looking for guards no test turned red, and the tests followed the branches of the code, not what the work order asked for.

Writing the drive, the cases, the benchmark or the model is an agent's work. Jin keeps the receipt that shows it was run.

## 16. The agent surface, the saving, and install

These follow the contracts the other three tools already have.

- **Surface.** Plain text whose last line is the next step, except `ccjin --version` and `ccjin help`: `--version` prints one line, `ccjin <semver> (build <id>)`, for machines and scripts to read, and help is the reference itself; `--json` with the same facts plus `exit` and `next`, and nothing else on stdout; fixed exit codes; safe to repeat.
- **The saving.** Exactly Tao's contract (R-2; `docs/spec/SPEC-savings.md` in the tao repository), with "engine run" read as "run" and the names changed: the first line of `ccjin run`, `[ccjin] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K run(s) ≈ B tok (estimate).` and the same ask; characters / 4 rounded half up; no line when K is 0, at exit 2 or under `--json`; `saved` in `--json`; `savings_line = false` in `~/.config/ccjin/config.toml`; one line per call in `~/.local/state/ccjin/savings.jsonl`. Two differences, both the session's. K counts the runs this call made and the runs whose receipts answered it, and B is the raw output of both, from each receipt's log length. And `saved` also carries the seconds of the runs that were answered and not run: the union of those runs' measured walls, so overlapping walls count once, rounded once (MISSIONS-from-gortex-2026-11-28.md, Jin item 4: overlapping walls are never summed).
- **What is credited** (Gortex's count, MISSIONS-from-gortex-2026-11-28.md, last section; Bob, 2026-11-28). With `CODETEAM_SESSION` unset nothing is counted: no line, no `saved` member and no line in `savings.jsonl`. Each (session name, check id, receipt id) is credited once, as an empty marker file in `.jin/credits/` at the working copy's top; a ledger that cannot be read or written counts as empty and never fails the call, and deleting `.jin/` forgets the credits. At most 8 checks count per call: the first 8 not yet credited. The baseline is each counted check's raw output, not the whole repository's. Exit 2 credits nothing.
- **The record of runs** (Bob, 2026-12-02: "add 'ccjin stats' (runs answered from receipts, time saved)"). Every `ccjin run` call that does not exit 2 adds one line to `runs.jsonl` beside `savings.jsonl` (on Windows, in the user's local application data folder), whatever the environment: the time; the repository's top folder and the working folder; `CODETEAM_SESSION` when it is set; and for each selected check its id, the receipt that answered it or that its run wrote, whether it was answered or run, its verdict, and the receipt's start and wall time (null where the wall was not measured). `stats = false` in `~/.config/ccjin/config.toml` stops the record. The file holds local paths, so it stays on the machine and is never shared; a line that cannot be written never fails the call. `ccjin stats` reads it and reports the calls, the checks run, the checks answered from a receipt and the share answered, the time spent running and the time saved, in total and for each repository, named by its top folder's name only; `--json` gives the same facts. A check answered from the same receipt again counts once for each session, or for each working folder where no session is set, so asking again in the same place saves nothing more. The time saved is the answered receipts' measured walls and the time spent is the runs' measured walls; within one call, walls that overlap count once, as for the saving above. An answer whose receipt has no measured wall adds to the counts and not to the time, and the report says how many did. With no record yet it says so; it exits 0 with a report and 2 for a `--since` it cannot read.
- **Install.** `ccjin install` as for `ts`, `ccwuji` and `cctao` (Bob, 2026-11-18): the file `ccjin` placed in the user's own bin folder, no link and no second name, and the agent's skill offered, never required. `ccjin uninstall` removes what install placed and leaves every receipt.

## 17. Alone, and in the family

**Alone.** One agent, a plain repository, nothing else installed. `ccjin init`, then `ccjin run`. The receipts are files, saved with the change they prove. The person supervising reads `ccjin status` and knows what was run against the code in front of them, and so does anyone who pulls the commit. "Each tool is useful by itself; the next one pays off when the work grows."

**With Tessera.** `--reach` (section 13). Tessera's report of what a test reaches (the clock, the network, the environment, a process; item T4 in `14-SUMMARY-tatertot-what-each-tool-owns.md`, in Tessera's mission for after its Done) lets `ccjin checks` warn that a check depends on more than code, so its receipt proves less than it seems. Tessera can also tell `ccjin checks` when a check's tests reach code outside the cover the file declares, which is the one way a declared cover gives a wrong answer.

**With Tao.** Tao runs first and answers in seconds; Jin runs what takes minutes. Neither calls the other. A Tao rule can hold the line that only `ccjin` writes under `validation/jin/`. Both start programs through the same code, shared and not copied (section 22).

**With Wuji.** Receipts are files in the folder, so `ccwuji save` keeps them with the work, a join carries them to the zone, and the zone's squash holds the proof of the zone's work. A join or a squash that leaves a check's covered code the same leaves it proven. Wuji's folders have to include `jin.toml` and `validation/jin/`.

**In codeteam-jj.** The page's four kinds of test are four levels in the check file, and the page's "Each kind once" is what the receipt key enforces. Which level may be proven by reach and which must be a whole run is the harness's to say.

| Today, in the harness | With Jin |
|---|---|
| `zone-tool test --cached`, and a record file in each folder | `ccjin run`, and receipts in the repository that every folder and every clone reads |
| `zone-tool test-status` and `covered` | `ccjin status` |
| `zone-tool commit-record`, and a log of answers per folder | `ccjin proven <commit>`, read from the commit |
| Patterns for each test tool's output in `share/lane_*.py` | Jin's runners |
| The tests that reach a change, worked out at landing | `ccjin run --reach`, with Tessera |
| A failing test matched to the squash that caused it | Still the harness's. It reads the failing tests from the receipt, in one shape for every test tool |
| Validation re-runs each zone's own tests, one file after another | A run that asks for every level starts only the checks that have no receipt for that code. Where a unit or zone check covers its own zone's paths, its receipt in the published commit answers, so validation runs the tests between zones and the drive of the product, and any zone check whose code a merge did change |
| The run on the validation host, started over ssh, its result read back by `codeteam-land` | Still started by the harness. How that host's receipts reach the repository is the harness's: saved there and fetched like any other commit |
| Type-check first; the budget of whole runs and the coordinator's grant; the failing tests alone before the whole zone again; the build queue | Stay the harness's. They are rules about who may run what and when. They read receipts; they are not in the tool |

zone-tool hands its record over when Jin's `make accept` passes, and the test-runner seat goes with it. That is objective tatertot's Stage 5, decided on 2026-11-20; its item 5.2 takes up the first line of item 10 of Bob's loop draft (`request-lead-loop-draft.md` in the v5.5 catalog: "Tools, not agents, for steps with no judgement").

**The Backporter.** Receipts go forward with the validation folder (Bob), to `main` and to a public edition, as evidence a reader can check.

**In Forge.** A neighbour with an adapter, as every neighbour has. Forge's gates and its run of the shipped artifact keep their meaning and call Jin to run and to keep the receipt.

**For the page's last section,** "Start with one, add the next", Jin's line would be: an agent that says the tests pass; `ccjin` Jin; it shows the receipt, and nothing runs twice.

## 18. Where each rule comes from

Every rule below was paid for once already. The first column is this spec; the second is what happened, from zone-tool's own text unless another source is named.

| Rule here | What happened |
|---|---|
| The key is the code's content, not the commit | A record for the tree before a merge passed for the merged tree, "and 22 red tests sat on exchange" (TF1, 2026-10-25) |
| A changed command runs | "a FAIL from a wrong invocation answered the corrected one, so it could not be corrected without a code change" |
| A run of no tests is not a pass | "a zone folder missing its crates recorded PASS with no test run" |
| A count of files is not a count of tests | `share/lane_ran_no_tests.py`: vitest's summary of test files "counts a file whose tests may all be skipped or todo" |
| A broken run is not a failed one | "A disk-full run says nothing about the code, so it must not become a cached FAIL". Two builds racing on one package folder "left a cached FAIL that refused the retry" (moot, 2026-11-11) |
| `also`: fixtures outside the package are covered | A fix to a fixture alone was answered "nothing these tests touch has changed", with the old FAIL (Orc-Moot, 2026-11-14) |
| `ignore` exists, and is empty unless the file says otherwise | "a build's lockfile churn is not a code change". zone-tool leaves `Package.resolved` out by default; here the repository has to say so |
| `outside`: a pinned checkout beside the repository is recorded with the receipt | "their commit is part of the code, so moving a pin makes the record stale" (2026-10-24) |
| A level never answers for another | Integration and validation runs were labelled "unit" (Orc-Moot) |
| `env` is set by the check, so a variable that turns tests on is part of its definition | "an opt-in variable turns tests on, so a pass with it off never unlocks a whole rerun with it on" |
| Hung is no output and no CPU, with no wall-clock limit | zone-tool's `--timeout` has had "no effect since v5.2": "There is no absolute runtime limit." |
| The whole output is kept with the receipt | zone-tool records Bob, 2026-10-29: "evidence is a tool, not ceremony" |
| CPU seconds and load are recorded; build time apart | "so test time can be compared fairly whatever else the machine is doing" (Bob, 2026-10-29); "A build is not test run time" |
| Proof is looked up by the commit's own code | "a lane read the record file's old commit and took a logged answer for a missing one" (Orc-Moot) |
| A waiting caller says it is waiting | "Waiting is not testing" |
| A check runs once until what it touches changes | zone-tool records Bob, 2026-11-01: "a test runs once and not again unless something that touches it changed" |
| The shipped program is run | Forge v1, `BehavioralGate.swift`: six of eight arms shipped crashing or defective binaries that review and unit tests passed |
| A claimed number is run again | orchestrate: "the script re-runs each command on the worker's branch and flags numeric drift >10% or unit mismatches" |
| A blocked check is never rounded up | orchestrate: "Use this rather than misrepresenting a thinner check." |
| It stops what it started | pstack: "Never kill by process name; kill what you started." |

## 19. Where this goes past the mission

Bob's own, and so not on this list: receipts in `validation/jin/` in the repository, the store in `.jin/` built from it, reading from the store and writing to both, and receipts going forward with the validation folder. The mission now says all four.

The rest is the session's. On 2026-11-20 Bob left what was open to the session to decide, and these stand as written:

1. **One file for each receipt, named by its id; one receipt standing for each check and platform,** replaced by the next whole run. This is what keeps parallel work from conflicting and the directory from growing. Since 2026-12-07 (Bob: "a side run must never overwrite a receipt a verdict counted") a replaced receipt under the same key stays in the directory, named by the one that replaced it, so the directory grows only while the code stands still (section 7).
2. **The key is made only of what is in the repository.** The check sets its own `env`; the platform and the tool versions are recorded and kept out of the key. `ccjin run` and `ccjin status` match them beside the key (Bob, 2026-12-02, in place of "recorded, not matched"), and `ccjin proven` matches them only with `--here`; `platforms` is how a repository asks for more. This is what makes every clone give the same answer about a commit. The mission had the tool versions in the key.
3. **Proof at a commit is read from the commit** (`ccjin proven`), with no store and no checkout.
4. **Runners read each test's result,** and the list of test names travels. The mission had "a test command" and a verdict. Per-test entries are what make `--failed`, `--reach`, the list of tests that went missing, and one failure shape for every test tool possible.
5. **`ccjin reproduce`** is the mission's "A claimed number is run again", widened to any receipt.
6. **The words.** `proven` for a pass, after the page's "proven code". The mission used pstack's "verified", "not verified" and "inconclusive".
7. **Rules against false proof** that zone-tool does not have: the code is hashed before and after the run; a sealed run is bound to its code; receipts that disagree make a check `disputed`; a results file must be the run's own. One limit stays: without `--sealed`, an edit made and undone during a run is not seen.
8. **The grade of evidence is the check's kind,** not a separate field. The mission listed it as a field on the receipt.
9. **`ignore` is empty by default.** zone-tool leaves one lockfile out unless told otherwise.
10. **What keeps a shared receipt safe to share and hard to fake:** it is scrubbed, it is kept out of diffs, its name is the hash of its text, and it is signed with a key made from the build that wrote it (section 7, guard 4). That key can be worked out by anyone who knows the build id, so past that a receipt is as good as the rule about who may write under `validation/jin/`. The mission had it signed with minisign where a repository wanted it; that was replaced by the build key (`CHARTER-jin.md`).

## 20. Layout, tests and acceptance

Rust, one Cargo workspace, one crate per lane, as the team was set up: `procio` (the one place that starts a program other than git, Jin's own; git goes through the pinned `ccvcslib`, as section 22 says), `checks` (the file), `receipts` (the key, the directory, the store and the lookup), `runners`, and `cli` (the verbs, the report and the binary `ccjin`). Tests by rule 11: unit tests of the key, the verdict choice and each runner's reading of recorded output; zone tests against throwaway repositories; validation that runs the built `ccjin`.

`make accept` runs on throwaway repositories, with real test tools and no codeteam variable set, and Bob reads its report. It extends the mission's Done:

1. A declared check runs and leaves a receipt file under `validation/jin/` with its verdict, its failing tests and the hash of its log. The log is in the store.
2. Run again with nothing changed, it answers from the receipt, starts nothing and writes nothing.
3. Each of these makes it run again: a change to a covered file, to the check's entry, to its command, to a value in its `env`. A change outside the cover does not, and neither does a new file under `validation/jin/`.
4. A fresh clone of the commit, with a clean folder and no store, gives the same `ccjin status` and `ccjin proven` answers as a clean folder on the machine that ran the check, and starts nothing.
5. With `.jin/` deleted, the next call builds it again and `ccjin status` and `ccjin proven` give the same answers; the logs are gone. After a pull that brings new receipts, the store answers from them without being told.
6. After a rebase that leaves the covered code the same, `ccjin proven <new commit>` says proven and nothing runs.
7. A failing check exits 1 and lists each failing test with its place and message.
8. A run of only skipped tests is `no tests`, exit 4. A run that prints a broken phrase is `broken`, exit 5. Neither answers a later run, and each replaces the check's older receipt for that platform, so an earlier pass there on the same code does not answer either (Bob, 2026-11-23). A missing tool is `not available`, exit 3, and writes nothing to the directory.
9. A run that goes silent and idle is stopped as `hung`, with every process under it gone.
10. If `ccjin` itself is killed part-way there is no receipt, and the next run on that machine is a full run. Two callers at once in one folder make one run and get one answer.
11. `--failed` runs only the failing tests. When they pass it exits 6, and its receipt is in the store only.
12. A test that ran before and does not run now is named, in a clone that never made the earlier run, and its name is in the new receipt.
13. `ccjin reproduce` repeats a receipt in a clean checkout and reports a number past the tolerance. With `--claim`, it does the same for a number claimed elsewhere, with no receipt to start from.
14. The saving in `--json` equals a hand count, and the line matches it.
15. `ccjin install` and `uninstall` into a temporary home place and remove exactly their own files.
16. `ccjin status` exits 6 where a covered file changed since the receipt, and names the file. `ccjin checks` reports a bad check file with its place and the fix, exit 2, and refuses a receipt file whose name does not match its text; with that file in place, `ccjin status` answers its check `unproven`, naming the file, and every other check as before.
17. Runners in the first build: `cargo`, `swift`, `pytest`, `go`, `vitest` and `junit`, each with a failing and a passing case; and one check of kind `command`.
18. A covered file edited while the run goes on gives `broken`, exit 5, and a receipt that answers nothing. A change to a covered file's executable bit alone makes the check run again where `core.filemode` is on (section 8), and so does an uncommitted edit inside a submodule. A `--sealed` run passes or fails on the hashed code whatever is edited meanwhile.
19. Two folders run the same check and their work is merged: no two receipts hold the same path, and where both replaced the same receipt, git's conflict is settled by keeping both new receipts, with no receipt's text merged. Where one passed and one failed on the same code, the merged tree is `disputed`, exit 5, with the test named. A fresh run settles it, and its receipt names both in its `settles`.
20. A results file left by an earlier run, with a command that now writes none, is `broken`. A run that writes the same results as before is read normally.
21. A check with two `platforms` is unproven with one platform's receipt and proven with both, in `ccjin status` and in `ccjin proven`. `ccjin status`, and `ccjin proven --here`, exit 6 on a machine whose platform has no receipt. A change to `rust-toolchain.toml` makes a cargo check run again though its `covers` does not name the file.
22. A shared receipt holds no path outside the repository, no host name and no log, and a token in a failing message is taken out.
23. A receipt with no signature, or one that does not match its build, proves nothing: `ccjin status` and `ccjin proven` call the check unproven and `ccjin run` runs it (`CHARTER-jin.md`; this replaces the minisign case).
24. A `fresh` check is unproven without `--max-age`.

Added 2026-11-23 for what Bob ruled that day (items 25 and 30) and for milestone 4's `--reach` (items 26 to 29):

25. A check covering `src/*.rs` runs again after an edit to `src/a.rs` and not after one to `src/sub/b.rs` or `README`; `ccjin proven HEAD` in a fresh clone agrees with `ccjin status`; `covers = ["src/**"]` is refused with its fix.
26. After an edit that one of two test targets reaches, `ccjin run --reach <base>` runs only that target, exits 0 with "proven by reach", and leaves a receipt that carries the base's whole-run receipt. `ccjin status` calls the check unproven and names the reach receipt; with `--reach-ok`, proven; `ccjin proven HEAD --reach-ok` in a fresh clone says the same after the base commit is squashed away.
27. `ccjin run --reach <base>` runs the whole check, and says why, when the base has no proven receipt, when a changed path is under `also` or pins the toolchain, when Tessera is not installed, and for a `command` check.
28. A plain `ccjin run` after a reach receipt runs the whole check, and its receipt replaces the reach receipt.
29. A reach receipt held only in the store, for the same base and code, is written back by `ccjin run --reach <base>` without a run; `ccjin run` without `--reach` still runs the whole check.
30. After a rebuild of `ccjin`, `ccjin run` runs each check once again and then answers from the new receipts; `ccjin proven` still accepts the old build's receipts (`CHARTER-jin.md`; this replaces the `ccjin key` case).

Added 2026-11-25 for the build id:

31. The built `ccjin --version` id matches `^[0-9a-f]{40}(\+[0-9a-f]{12})?$` and never starts `src+`, which would mean `build.rs` read the wrong top of the tree (`crates/cli/tests/accept`).

Added 2026-12-02 for 0.5.0 (Bob, through creator), each on macOS, Linux and Windows:

32. A check that names a tool runs again when that tool's version changes, and its new receipt replaces the old one; `ccjin run --anywhere` answers from the old receipt instead. A receipt from another platform does not answer `ccjin run` or `ccjin status` here, and `ccjin proven HEAD` in the same clone still says proven.
33. A test that fails and then passes when rerun alone makes the check `flaky`, exit 7, with the test listed; a second `ccjin run` answers from that receipt with exit 7 and starts nothing. With `--flaky-ok`, or `flaky_ok = true` in the check, it exits 0, and setting `flaky_ok` runs nothing again. A `flaky` receipt merged beside a `failed` one on the same code makes the check `disputed`.
34. `ccjin learn` on a check whose test reads a fixture its cover leaves out exits 2 and names the fixture with the `also` line; after that line is added it exits 0. A check run through a program the tracer cannot watch exits 3 and names the program. `ccjin init` on a fresh repository with such a fixture proposes the check with the fixture in `also`; `--no-learn` proposes it without and runs nothing.
35. After one `ccjin run` that runs a check and a second that is answered from its receipt, `ccjin stats` reports one check run and one answered, with the first run's wall as the time saved; a third answer in the same folder adds nothing. `stats = false` stops the record.

Added 2026-12-07 for what Bob required that day, through creator:

36. A second run of a `fresh` check on the same code, and a `--fresh` run of a proven check, leave the earlier receipt in `validation/jin/` and name it in their `replaces`; `ccjin status` and `ccjin proven` answer from the newer, as before (for the `fresh` check, under `--max-age`), and `ccjin show` still shows the earlier one by its id. Neither run has a `settles`, and no answer says the check was once disputed. Where the newer has failed, the check is `failed`, not `disputed`. After an edit to a covered file, the next run leaves only its own receipt. Two folders' disagreeing receipts on the same code, merged, neither naming the other, are still `disputed`.
37. A `command` check that runs `cargo test` with one passing test records 1 passed, and one with one failing test records 1 failed and names it, with the verdict still the exit code and the failing test not run again. A `command` check whose output holds no test results records that its tests were not counted, never 0, and its report says so.

`drive`, `model`, `measure` with repeated runs, and `--reach` are accepted when they are built, each with its own cases. The plain `measure` is in the first build, under item 13.

## 21. What it does not do

- **Decide what a verdict blocks.** The caller's.
- **Say who may run what, when, or how often.** The harness's: the build queue, type-check first, run budgets.
- **Write or judge a test.** Whether a test can fail, and whether it tests behaviour, are an agent's and a reviewer's work. Rules about how tests are written and filed are Tao's.
- **Read the code.** What a change reaches is Tessera's answer; Jin asks for it.
- **Write git.** It never commits, stages, pushes or moves a branch. It writes receipt files under `validation/jin/` in the working folder and its own store in `.jin/`. Saving the receipts is the caller's, as for any file.

## 22. Decided

Bob, 2026-11-20: "please decide and make sure there are nothing left here undecided because it will never surface again". These are the session's decisions, made at that direction. With every other decision of that day they are indexed in `24-DECISIONS-2026-11-20.md`. The mechanics stay Designer-Jin's.

1. **The ten points of section 19** stand as written.
2. **Replaced (`CHARTER-jin.md`, Bob, 2026-11-24).** Every receipt is signed with a key made from the build that wrote it (section 7, guard 4); there is no secret key to hold. Earlier text, for the record: signing is in the first build, and in the factory the landing step holds the secret key (objective tatertot, item 5.5).
3. **The words for a verdict** stand. The file's name was `tensile.toml` until the rename of 2026-11-25; it is `jin.toml` (PLAN-finish-jin step 2).
4. **zone-tool hands over its record** when Jin's `make accept` passes (objective tatertot, item 5.1). Designer-CodeteamJJ's answer to item 4.4 supports it: `zone-tool test --cached` already runs in a plain repository with no codeteam variable set.
5. **Reversed (Bob, 2026-11-24).** Git goes through the shared library ccvcslib (git behind a generic interface; `CHARTER-ccvcslib.md`), which runs git itself. Jin built it from Tessera's `crates/vcs` and the git code it used from Tao's `procio`; it is now `codedaptive/ccvcslib`, first tagged v0.1.0, and the workspace `Cargo.toml` pins one tag of it for every git question. Jin has no dependency on Tao's `procio`: its own `procio` keeps a copy of the program-running part it used (`run`, `Cmd`, `Output`, `ProcError`, `which`), plus its own `which_for`: the program a `Cmd` would start, found the way the run will look for it (the Cmd's own PATH; on Windows PATHEXT; a program holding a separator under the Cmd's cwd), or none; it reads files only and runs nothing. The rest of `procio`'s surface is Jin's own: the logged run (`run_logged`, section 11), the clean run (`run_clean`, `CleanRun`, section 14) and the traced run (`run_traced`, `TracedRun`, `Unseen`, `UnseenWhy`, section 8), with the `RunSpec`, `RunReport` and `Outcome` they share; and `under_protected_folder`, whether a program is under a folder macOS protects from the tracer library (`/usr/bin`, `/bin`, `/sbin`, `/System`; section 8), compared by path component and built on every platform, so the tracer and the fix texts read one list. The copy carries one provenance line and no duty to keep it in step, and runs every program but git. The text below is the earlier decision, kept for the record. ~~**Jin and Tao share the code that starts a program.**~~ Bob's standing rule, in the small-files charter: "When a second kit needs a function, it moves up a level instead of being copied." Tao's `procio` holds that code today. Jin links it, as Tao links Tessera's measures crate, and Jin's own `procio` crate keeps only what Tao has no use for: the log, the hang watch and stopping a process tree. The same charter: "The orchestrator approves every promotion into shared code." So the two orchestrators approve the cut.
6. **The licence is MIT,** as Tessera, Wuji and Tao have, with a notices file for the logic ported from orchestrate and pstack, which are both MIT.
7. **The four-tools page** is another session's work and is not edited from here. What it would say of Jin is in sections 1 to 5 and in section 17's last line.
