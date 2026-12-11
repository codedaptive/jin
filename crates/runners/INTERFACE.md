# runners: the public surface

What this file is: every item `src/lib.rs` exports, grouped by module, with what each promises its caller: what it
takes, what it gives, when it errs and what it never does. Behaviour is the spec's (`docs/spec/SPEC-jin.md`): an entry
names the section it serves and does not restate it. A plain data type promises only its fields. A path inside an
entry or a result is repo-relative and `/`-separated. Modules `go`, `runner` and `sealed` export nothing: the go
runner, the `Runner` table and the sealed copy are reached only through the run functions. Every item below is also
reachable through its module's path (`runners::run::run_check` is `runners::run_check`); `cover::read_covered_code`
and the per-runner modules (`cargo`, `pytest`, `swift`, `vitest`) and the readers `broken`, `command`, `junit` and
`text` are reached through their module's path only.

## cover (spec s8)

A folder read is one moment: `read_folder` takes it, and each run takes its own read before the run and another after
it, so a run's before and after hashes are never one shared read. One read is shared only by read-only callers.

- `FolderRead`: one read of a folder: every entry git sees (tracked, and untracked but not ignored), sorted by path,
  every path git tracks, and the repository top it was taken from (`root`).
  - A file read from disk keeps its path, kind and git id with empty bytes. The id is the index's for an unchanged
    tracked file, `uncommitted_paths`' for a changed or untracked one, or, when git gives none, the SHA-1 blob id
    streamed from the file. A file with no id keeps its bytes. A path the folder's
    sparse patterns leave out holds what the index or commit gives for it. Its kind is the one git records: the exec
    bit from disk where core.fileMode is on, else from the index (an untracked file is then not executable), and a
    file the index holds as a link is that link where core.symlinks is off.
  - `FolderRead::entries(&self)`: the read's entries, sorted by path, borrowed, so a caller digests each without
    copying it.
- `read_folder(repo_root)`: a `FolderRead` of the folder at `repo_root`, the repository's top. A failure to list or read
  is an error saying what and why (its error is `read_folder_typed`'s, as text); a `.jj` folder where jj cannot run is
  an error, never a deletion. So is a git folder where it cannot be told whether the folder is sparse or whether the
  patterns leave a path out. In a git folder a tracked path the sparse patterns leave out is keyed by its index entry
  (the commit plus any staged change), whether or not its file is on disk, so an edit on disk there does not key it.
  A path with only the skip-worktree bit set is read as it stands when its file is on disk. A tracked path missing
  inside the patterns, with the bit set or not, is a deletion, the folder's own edit, and is not an entry. In a jj
  workspace a path `@` holds outside the patterns is keyed
  by `@` (its kind and id), on disk or not. In a jj workspace a tracked path `@` does not hold is a deletion and is not
  an entry, on disk or not; a gitlink still keys by its pin.
- `read_folder_typed(repo_root) -> Result<FolderRead, ReadError>`: `read_folder`'s read, with the same entries. A
  failure is a `ReadError`: its `kind` says which step failed and its `text` is the message `read_folder` gives.
- `ReadError`: a folder read's failure: `kind` (a `ReadErrorKind`) and `text`, the whole message. Plain data.
- `ReadErrorKind`: `AbsentListing`, the listing of absent paths failed (`folder_absences`: the first step that asks
  jj, which a missing jj breaks in a folder git can list); `Other`, any other step.
- `CoveredCode`: a folder's entries as one read held them (`entries`) and the covered-code hash of the ones a check
  covers (`hash`).
- `covered_code_in(folder, check)`: the `CoveredCode` of `check` from one read; the read's entries are copied into it.
  Its only error is a package cover that cannot be resolved, which is per check.
- `covered_code_and_package_in(folder, check) -> Result<(CoveredCode, Vec<String>), String>`: `covered_code_in`'s
  `CoveredCode`, together with the package paths its hash was taken over. Both come from one package resolution, so a
  manifest edit cannot split the hash from the paths. The list is empty for a repository or paths cover. Its only error
  is a package cover that cannot be resolved.
- `covered_hash_and_package_in(folder, check) -> Result<(String, Vec<String>), String>`: `covered_hash_in`'s hash
  together with the package paths it was taken over, as `covered_code_and_package_in` gives them, from one package
  resolution and borrowing the read: no entry is copied. The list is empty for a repository or paths cover. Its only
  error is a package cover that cannot be resolved. For read-only callers that need both, such as status.
- `covered_hash_in(folder, check)`: the same hash as `covered_code_in(..)?.hash`, borrowing the read: no entry is
  copied. For read-only callers; a run's before hash is not taken from a shared read. Its package manifests are read
  through `EntriesReader::of` over the read.
- `takes_in(path, check, package) -> bool`: whether `check` takes the repository-relative `path` into its covered code:
  `checks::in_cover` with the runner's pinning files and `package` (the paths a package cover resolves to, as
  `covered_hash_and_package_in` gives them), then what `ignore` takes out stays out unless `also` names it.
  `covered_hash_in` hashes the paths this takes in.
- `read_covered_code(check, repo_root)`: `read_folder` then `covered_code_in`; the run's own read at its start when
  `RunOptions::before` is `None`.
- `EntriesReader`: a `checks::RepoReader` over cover entries, so a package cover resolves from one read.
  - `EntriesReader::new(entries)`: a reader with no repository folder. It gives the bytes an entry holds. An entry that
    holds only its id is an error, except git's empty-blob id, which reads as empty bytes.
  - `EntriesReader::at(root, entries)`: the same under the repository top `root`, for a reader over a folder read's
    entries or covered code's entries (a run given no package, `before_and_package`, and cli's readers). An entry that
    holds only its id is read from the file on disk, except a path the folder's sparse patterns leave out, which is
    read from git's object store by its id (the index's in git, `@`'s in jj); a path not on disk is read from that
    store too. Which paths are left out is asked of the folder once, on the first read of an entry holding an id
    other than the empty blob's.
  - `EntriesReader::of(folder)`: the same over a folder read, under the read's `root`, with the read's own left-out
    paths, so it asks nothing more of the folder. A folder read's manifests and way-finding files are read through
    it; a `Cargo.toml` of a folder read holds only its id, so it reads through `of`.
  - A link or submodule at a path is "`<path>` is not a file"; no entry is "no file at `<path>`". Its folder listing is
    `folder_listing` over the entries' paths.
- `folder_listing(items, folder, kind_of)`: the entries directly in `folder` among repository-relative paths, each name
  once in first-seen order; a path equal to `folder` lists nothing.
- `Absence`: why a tracked path's file is not in the folder: `LeftOut`, a tracked path the sparse patterns leave out (in
  a git or jj folder, even when its file is on disk), or `Deleted`, a tracked path missing inside the patterns, with the
  skip-worktree bit set or not (in a jj workspace also a path `@` does not hold, inside the patterns or out, whether or
  not its file is on disk).
- `absent_paths(repo_root)`: each path the folder holds whose file is not on disk, or that its sparse patterns leave
  out (in a git folder whether or not its file is on disk; in a jj workspace each path `@` holds outside its patterns,
  on disk or not; and, in a jj workspace, each tracked path `@` does not hold, on disk or not, as `Deleted`), with its
  `Absence`, sorted by path. It is the decision `read_folder` keys by. A `LeftOut` path on
  disk is listed and refused like one that is not. The refusal (spec s7, s8) is of a `LeftOut` path under a check's
  `covers` or `also`, or a check's own `jin.toml` or a path under `validation/jin/`; a `Deleted` path is never refused.
  It errs where it cannot be told whether the folder is sparse or whether the patterns leave a path out.
- `missing_from_disk(repo_root, tracked) -> Vec<String>`: each path of `tracked` whose file is not on disk under
  `repo_root`, UTF-8 paths only, `/`-separated, in `tracked`'s order, whatever its skip-worktree bit. Git only, and it
  never fails: a path whose presence cannot be looked at counts as present. It does not tell left out from deleted, so
  it is the answer only when `absent_paths` cannot be made; `absent_paths` still errors there, and run and learn
  refuse (spec s7, s8).
- `folder_clean(repo_root)`: whether the folder holds no edit of its own against its commit, a sparse folder with
  nothing changed inside its patterns being clean (spec s7). An unstaged edit on disk to a file the patterns leave out
  is not an edit. A staged change to such a path, an edit to the content of a file with only the skip-worktree bit
  set or, where core.fileMode is on, to its exec bit alone, and a deletion git status shows or a bit-only one are
  edits; a path `absent_paths` lists as `Deleted` whose file is on disk is an edit; an absent declared submodule is
  not. It errs where it cannot be told
  whether the folder is sparse or whether the patterns leave a path out. A path under `validation/jin/` or `.jin/` is
  never an edit, whether added, edited, deleted or staged; a `jin.toml` edit is (spec s7).
- `way_finding_in(folder, check)`: the paths its runner reads only to find its way, which a learning run does not report
  (spec s8, s10); empty when the check has no runner or its runner names none.
- `way_finding_reads(check, repo_root)`: `read_folder` then `way_finding_in`.
- `InputState`, `OutsideState`: the state of one input a check reads from outside the repository, and that state beside
  the entry as the check declares it. A machine path never enters one.
- `outside_state(check, repo_root)`: one `OutsideState` per `outside` entry, in its order. A path with nothing there
  (a dangling link included) is `Absent`. An entry that is `.jj` or under one, of any type (a file, a link or a
  folder), is the digest of no entries and is never read. Its path decides this: the components below `repo_root` when
  the entry lies under it, otherwise every component of its path; an entry that resolves into a `.jj` (a link, for
  instance) is treated the same way, its target judged against the resolved `repo_root`. A file is keyed by its
  content; a plain folder by every entry under it; a folder that is the top of its own repository by its commit and
  changes; a git store (a folder git names as its own git directory)
  by its `HEAD` commit with no changes; a jj workspace that is not colocated (`.jj`, no `.git`) by every entry outside
  any `.jj` entry, at any depth, that its own `.gitignore` files do not ignore, plus every file jj's working-copy
  commit `@` holds even where a `.gitignore` matches it (jj is asked read-only with `--ignore-working-copy`; where
  those ignore files or jj cannot be read, every entry outside any `.jj` entry counts). A checkout or git store found
  inside a plain folder, or inside a jj workspace outside any folder its `.gitignore` files ignore, counts by its
  commit (a checkout with its changes too), never by its files. Under such an ignored folder a checkout or git store
  counts for nothing, and only the files `@` holds count there, by content. It writes nothing.

## run (spec s8, s9, s10, s11)

- `Watch`: how one run is watched: the sampling tick, the kill grace after SIGTERM, the interval of the alive line
  (`None` prints none) and whether the output also goes to stderr. It has no hang window: how long a silent, idle run
  may go before it is stopped as hung is the check's own `idle_secs`. `Watch::default()` is procio's own settings.
- `RunOptions`: the caller's choices for one run: named tests, a sealed run, the last list of test names and the
  caller's before-read. `run_measure_and_versions_from` does not read `before`; it takes the before read with its
  package paths as a parameter of its own.
- `CheckRun`: what one run gives: the outcome, the test entries, `tests_not_counted`, procio's report, the covered-code
  hash before and after, the missing tests, and where the results file is and where an earlier one was moved. A
  `command` check's entries are what its runner read from the output (`run/counted_reader.rs`); they never change the
  verdict, which is the exit code, and the check is never rerun. `tests_not_counted` is true for a started `command`
  check's run that read no entries (no runner named or worked out from `run`, none found in the output, or the run hung
  or was killed): its receipt says the tests were not counted, never 0. It is false for every `measure` run, which has
  no entries, and for a run that never started. The default is a run with no verdict: `broken`,
  nothing started.
- `run_check(check, repo_root, log, scratch, watch, options)`: `run_check_and_versions`' run alone.
- `run_check_and_versions(check, repo_root, log, scratch, watch, options)`: the `CheckRun` and the tool versions the run
  ran with. It starts the check's program, logs its whole output to `log`, takes the tick, grace, alive line and
  pass-through from `watch`, and stops the run as hung after the check's `idle_secs` of no output with the whole
  process tree idle, or at its `limit_secs` (spec s11). A run stopped so, or killed by a signal Jin did not send, is
  `broken` when its log holds a line that says the run broke, or cannot be read (`broken_line`). A run whose covered
  code differs after it from before is `broken` (spec s8, "The code must have stood still"), its reason naming the
  covered paths that changed, were added or were removed, in byte order, the first three and then how many more:
  `covered code changed during the run: <p1>, <p2>, <p3> and <N> more` (one path:
  `covered code changed during the run: Cargo.lock`). A package cover's paths (its package folders and the
  top-of-repository files, as listed) are worked out once from the read before the run, and the after hash is taken
  over those same paths in a fresh read after it: a new file the check covers inside a package folder, or an edit to a
  manifest, breaks the run; a new file at the top of the repository is not covered. Nothing is started, and the report
  is `None`, when the covered code cannot be read, the check's kind has no runner Jin has (a `test` check whose runner
  is missing, a `drive`, `measure` or `model` check), a sealed copy cannot be made, a tool is missing (`broken` for a
  program in the repository that is missing or cannot be executed; else `not available`) or a results file cannot be
  moved. A whole run (no `options.names`) reruns its failing tests once; a named run does not. A run that never starts
  gives an empty version map.
  - A sealed run (`options.sealed`) runs in a copy under `scratch` of every entry git sees, removed when the run is
    done. The copy writes a file that holds its bytes from them, and a file that holds only its id from the file on
    disk, or from its stored blob for a path the folder leaves out. A clean submodule or nested repository is copied;
    one with changes not yet committed refuses the sealed run, as `broken` with the reason.
- `probed_words(check)`: the leading words of the command `tool_versions` asks its version probes with, read for the
  check; it runs nothing (spec s7, s10 duty 3). Lossy UTF-8 text for each word; the program as written, not reduced to
  its base name. A pytest check: the words through the pytest word the run starts (`python3 -m pytest`,
  `poetry run pytest`), else the program alone. A vitest check whose program is node: the words through the vitest
  script node starts, else all of node's words. A cargo check: the program and the `+<toolchain>` selector when the
  command starts cargo itself. Any other check: the program alone. An empty run gives no words. For words that are
  UTF-8, two checks with the same kind, runner, folder, `env`, declared `tools` and `probed_words` get the same
  `tool_versions`, given the same files under the root (and, for a vitest run through yarn on Windows, the package.json
  and yarn.json files its probe reads, above the root too, and the node_modules/.bin folders) and the same Jin
  environment.
- `tool_versions(check, root)`: tool name to version for the check's run under `root`, never running the check (spec
  s7, s10 duty 3), asked as the check's runner says. A tool the runner records (cargo's `cargo` and `rustc`, go, swift,
  vitest's node and vitest, pytest), or the check declares, that cannot be run or read is `(unreadable)`, never left
  out. A pytest a launcher starts is left out only in the exact form `<poetry|uv|pipenv|pdm|rye> run pytest` (after an
  optional `env NAME=VALUE...`), where that launcher's lock at the repository root names pytest. Through `env` or
  `python` alone it is asked as a direct pytest. Every other launcher form is `(unreadable)`, unasked. A vitest is
  asked through the program that runs it (`node <its vitest script> --version` included; on Windows a yarn run's vitest
  is asked as the first `vitest` found under PATHEXT in the node_modules/.bin folders yarn 1 puts first on PATH (yarn's
  own folder's, then its workspace root's), read from disk, never from the process PATH, and is `(unreadable)` when
  none is there), and is `(unreadable)` where Jin cannot tell which vitest runs (`env CI=1 vitest run`,
  `npm exec vitest`, `pnpx vitest`). For a cargo check whose command is not
  cargo itself, `cargo` is asked as `cargo --version` on the check's PATH, in the check's folder, with no selector,
  and `rustc` as `rustc --version` (or the `RUSTC` program) with none; a leading `+<toolchain>` is kept for `cargo`
  and `rustc` only when the command starts cargo itself. The run and this call give the same map.
- `build_time_from_log(check, log)`: the build time the check's runner reads from the run's log in the file at `log`,
  read line by line, as a `TimeAnswer`: `NotObserved` where it shows none or cannot be read, never `NotApplicable`
  (spec s7, s11).
- `narrows(check, names)`: whether a run with `names` runs only those tests: the decision `run_check` makes, false with
  no names (spec s10).
- `pinning_files_for(runner)`: the files that pin that runner's toolchain and dependencies, which go into every cover;
  empty for `None` or an unknown runner (spec s8, s10 duty 1).
- `skipped_names(run)`: the names of the run's skipped entries, sorted, each once.

## reach (spec s13)

- `reach_command(check, files, repo_root)`: the check's `run` words narrowed to the test files named, or `None` when its
  runner cannot run that set, so the caller runs the check whole.
- `reach_filter(check)`: the one glob `ts affected --filter` is given for the check's test files, or `None`.
- `reach_unplaced(check)`: globs of files the check's runner reads by name that Tessera cannot place; a change to one
  sends the reach run whole. Empty when the runner has none.
- `run_reach_and_versions(check, files, repo_root, log, scratch, watch, options)`: a reach run as
  `run_check_and_versions` makes a run, with the same watch, hang and limit, and no named tests and no rerun;
  `None`, with nothing started, when `reach_command` gives `None`. Its `missing` is always empty.

## learn (spec s8)

- `LearnRun`: a learning run: the `CheckRun`, the tracked paths it read that the cover leaves out (`left_out`), those
  the check's `ignore` takes out (`ignored`), the programs the tracer did not see (`unseen`) and the error that kept the
  reads from being sorted (`read_error`).
- `learn_check(check, repo_root, log, scratch, watch)`: the check run once, whole, under procio's tracer, with the same
  command, folder, watch, hang and limit as `run_check`, and no rerun and no receipt. One read of the folder before the
  run gives the covered code the run is keyed on, the package cover and the way-finding files (spec s8 item 3); the
  tracked paths the run read are sorted against those and against the tracked paths of one read taken after the run. A
  before-read that fails starts nothing and is broken. A run that never starts has no traced reads, so `left_out` and
  `ignored` are empty. `learn_check` makes one run; the second run spec s8 makes of a cargo check on macOS whose output
  holds cargo's `Compiling <name> v<version>` line (`cargo::cargo_compiled`) and in which a program under `/usr/bin`,
  `/bin`, `/sbin` or `/System` was not watched is the caller's, made by calling `learn_check` again.

## measure (spec s15) and reproduce (spec s14, s15)

- `MeasureRun`: a plain measure's run, with its outcome read from its numbers, and the numbers.
- `run_measure_and_versions(check, numbers, repo_root, log, scratch, watch, options)`: a measure's `MeasureRun` and its
  tool versions, watched and stopped as hung and at its limit as `run_check_and_versions` is. A check of another kind
  runs as `run_check_and_versions` runs it, with no numbers.
- `run_measure_and_versions_from(check, numbers, repo_root, log, scratch, watch, options, before: (CoveredCode,
  Vec<String>)) -> (MeasureRun, BTreeMap<String, String>)`: as `run_measure_and_versions`, with `before` the pair
  `cover::covered_code_and_package_in` returns, used as the run's before read and its package. `options.before` is not
  read: the pair's covered code replaces it. `sealed`, `names` and `last_tests` behave as in
  `run_measure_and_versions`. The run resolves no package of its own, and the after-run hash rereads exactly the
  pair's package paths (spec s8, item 3).
- `reproduce_measure_and_versions_in(check, numbers, repo_root, commit, log, scratch, watch, cargo_home: &Path)`: the
  check run again at `commit`, in a clean checkout made under `scratch` and removed whatever the outcome. A commit or
  checkout that cannot be made is `broken` with the reason, nothing runs, and it is never `proven` without a run. The
  program keeps only the variables the reproduction's allowlist names, plus a scratch home. `RUSTUP_HOME` is kept
  when Jin's environment sets it, else the real home's `.rustup` where that is a folder, so a rustup proxy finds its
  toolchains. `CARGO_HOME` is kept when Jin's environment sets it, else `cargo_home`, a folder the caller owns and
  keeps between runs as cargo's download cache; the real home's `.cargo` is never used. The run and its version
  probes get both; the check's own `env` wins over them. A run that failed or broke while its log shows cargo's
  offline message is `broken`, by the same rule the cargo reader applies to every cargo run (`offline_cold_cache`;
  spec s9:301, a dependency that would not resolve, and s10, the runner's broken phrases): its reason is the
  outcome's own when it was already `broken`, else the log's first `error:` line, else its first offline line,
  followed by `; fill the cargo cache: CARGO_HOME=<path> cargo fetch`, where `<path>` is the cargo home the
  reproduce run used. A hint the cargo reader already ended the reason with (the fill hint, or
  `; no CARGO_HOME, HOME or USERPROFILE is set`) is replaced, never doubled.
  Exported as `runners::reproduce::reproduce_measure_and_versions_in`, not at the crate root.

## entry (spec s10)

- `TestEntry`: one test of a run: name, outcome, place, message and whether it was flaky. The place is `file:line` or
  `file:line:col` (junit's may be `file` alone) as the tool printed it, except that on Windows each `\` in its file
  path is written `/`; the message is always as printed.
- `TestOutcome`: `Passed`, `Failed` or `Skipped`.

## Readers (spec s9, s10)

Each reads what a run left (its log, a `text::RunLog`, or a JUnit results file) and decides nothing about how the
run is started.
`hung` is decided by the run, never by a reader. A run Jin stopped as hung or at its limit, or one something else
killed, is `broken` instead when `broken_line` reads a reason from its log: the line that says the run broke (the
runner's phrases, go's read from its transcript by `go_broken`, the check's `broken_when`, a full-disk line), trimmed,
or `could not read the run's log: <error>`. `not available` is decided by the run for a tool missing before it
starts, and by `cannot_execute` (in `read_exited`) for an exited run: exit 127 whose shell line names a program outside
the repository, or cargo's could-not-execute with os error 2 on one. Exit 126 is `broken`: for a program inside the
repository (the one the run started, even when the shell's line names another file) the reason is
`<program> is in the repository but cannot be executed: exit 126`, for one outside it
`exit 126: the program could not be executed`, each followed by `: <line>` when the log's last line holds "Permission
denied", "cannot execute", "Exec format error" or "bad interpreter". A 127 without such a line, and an in-repository
program, are also `broken`. These exec readings are for a run that printed no broken line (`broken_line`); a go
module lookup `module_absent` reads as the code's is not one, so a go run that printed one and exited 126 or 127 is
read by its exit. `read_exited` lets the reader keep the outcome of a run that printed one.

- `broken::find_broken(lines, builtin, extra)`: the first of `lines` (a run's `text::RunLog::plain_lines`, colour
  already stripped), trimmed, containing a phrase of the runner's, the check's `broken_when`, or a full-disk line
  (`DISK_FULL`, read whatever the others hold), ignoring case, or `None`. An empty phrase is left out.
- `command::command_verdict(exit_code, log, broken_when)`: a `command` check's outcome from its `text::RunLog`:
  `broken` on a full-disk line or a `broken_when` line, whatever the exit code, or on a signal; else `proven` on
  exit 0 and `failed` otherwise. It never gives `no tests`.
- `junit::read_junit(reader)`: the entries of a JUnit XML file read from `reader` as it streams, or an error naming why
  it cannot be read.
- `junit::junit_verdict(..)`: the outcome of a run whose results are that file; results that cannot be read are
  `broken`, never a pass. A full-disk line or a `broken_when` line in the log is `broken` with that line, before
  anything else.
- `text::strip_colour(text)`: the text without terminal escape sequences.
- `text::RunLog`: a run's log, read one line at a time and never held whole: `RunLog::file(path)` for a log file,
  `RunLog::text(text)` for text a caller already holds. `lines()` and `plain_lines()` (colour stripped from the stream,
  so equal to stripping the whole text then splitting it) each give a pass from the start; `error()` is the first read
  error of any pass. A run whose log cannot be read is `broken` (spec s9).
- Each of `cargo`, `pytest`, `swift` and `vitest` exports the same duties of spec s10, each from the run's
  `text::RunLog`:
  - `read_tests(log)`: one entry per test, read line by line.
  - `ran_no_tests(log, entries)`: true when nothing shows a test ran.
  - `build_errors(log)` (`pytest`: `collection_errors(log)`): the first errors of a build that failed, or `None`.
  - `<runner>_verdict(..)` (`cargo_verdict`, `pytest_verdict`, `swift_verdict`, `vitest_verdict`): the outcome of a
    finished run. A build that failed is `failed` with the build's errors as the reason; no test ran is `no tests`
    (spec s20 item 8). `cargo_verdict(log, entries, exit_code, broken_when, cargo_home)` also makes a `failed` or
    `broken` outcome whose log shows cargo was offline `broken`, its reason ending
    `; fill the cargo cache: CARGO_HOME=<cargo_home> cargo fetch`, or `; no CARGO_HOME, HOME or USERPROFILE is set`
    when `cargo_home` is `None`; `cargo_home` (`Option<&OsStr>`) is the cargo home Jin reads from its environment for
    an ordinary run: the check's own `CARGO_HOME`, else the inherited one, else `HOME` (or `USERPROFILE`) `/.cargo`,
    and `None` when none of `CARGO_HOME`, `HOME` and `USERPROFILE` is set. Command checks: their exit code is the
    verdict unless the run broke (a full-disk line or `broken_when`, s10). For every check, runner checks included,
    `read_exited` gives `cannot_execute`'s outcome in place of the reader's on exit 126 or 127, and on cargo's
    could-not-execute line with any non-zero exit, unless `broken_line` reads a reason from the log (the
    runner's `broken_phrases`, go's read by `go_broken`, which skips a line `module_absent` reads as the code's; the
    check's `broken_when`; a full-disk line; or why the log could not be read). Such a run keeps its reader's outcome
    whatever its exit, and one whose log could not be read is `broken` with `could not read the run's log: <error>`.
  - `failed_command(run, names)` (`swift`: `filter_command`): the `run` words narrowed to the named tests, or `None` to
    run whole. `pytest`'s is also its reach command.
  - `pinning_files()` and `BROKEN_PHRASES`: the files that pin the toolchain and the phrases that mean a run broke;
    for cargo, its offline marks (`OFFLINE_MARKS`, in `offline_cold_cache`) also make an exited run broken. The
    operating system's full-disk lines (`DISK_FULL`) are read for every runner beside these.
  - The tool's version parsers: `cargo::parse_version`, `cargo::parse_rustc_version`, `pytest::parse_version` and
    `swift::parse_swift_version`; each gives `None` for any other output.
  - `swift::xctest_entries`, `swift::testing_entries` and `swift::testing_name`: the two libraries' halves of
    `swift::read_tests`.
  - `cargo::cargo_compiled(log)`: true when some line of `log`, after its leading whitespace, is cargo's
    `Compiling <name> v<version>` line, the version starting with a digit (spec s8, a learning run's second run).
