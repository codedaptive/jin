# ccjin --json answers

What this file is: every member of the JSON each `ccjin` verb prints under `--json`, with its type as emitted and what it
holds. The JSON carries the same facts as the plain answer, plus `exit` and `next` (spec s16). Each answer is one
object on one line, then a newline; members are written in the order listed. The member names are pinned by cli's
tests (`*_json_tests.rs`, `verb_*_tests.rs`).

Types: string, string or null, bool, number, array of X, object. "number" is an integer unless marked "(fraction)"
or "(decimal)". Every verb's `exit` is a number (the exit code, spec s9) and `next` a string (the next step).

## check_json: one check object

Used by `checks`, `run`, `learn`, `status`, `proven` (in `checks`) and `reproduce` (as `check`). Always all members, in this order:

| Member | Type | Holds |
|---|---|---|
| `id` | string | the check's id |
| `kind` | string | the check's kind |
| `level` | string or null | the check's level, when it has one |
| `verdict` | string | proven, failed, flaky, no tests, hung, broken, not available, disputed or unproven |
| `tests` | object or null | the test counts, when the run reported them: `passed`, `failed`, `skipped` (numbers); `{"not_counted": true}`, that member alone, when a `command` check's tests were not counted (spec s10), and on a disputed check when any of the dispute's receipts was not counted, and `disputed` is then empty; null when there are no counts, and for a `measure`, which shows its numbers instead |
| `receipt` | string or null | the id (16 hex) of the receipt that answered or was written; on an unproven status check, the receipt it nearly had, which does not answer |
| `receipt_file` | string or null | the repo-relative path of the receipt this run wrote |
| `moved_results` | string or null | where this run moved an earlier results file found at the check's results path, repository-relative with `/`, under `.jin/moved-results/<millis>[-n]/<name>` (spec s10); it is kept there; set on a broken run too; null when nothing was moved, or when this call did not run the check (answered from a receipt, `status`, `show`, `proven`, `checks`, `reproduce`) |
| `answered` | bool | true when a receipt answered the check. Nothing ran on this machine, unless another named platform's receipt decides after this machine ran its part; then `ran_seconds` and `ran_duration` are this machine's run |
| `ran_seconds` | number or null | the run's wall seconds, rounded to whole seconds, when it ran and its wall was measured; null when a receipt answered and this machine did not run, or the wall was not measured (`ran_duration` says why) |
| `ran_duration` | string or null | when the check ran, what is known of its wall time: `measured` (beside `ran_seconds`), `pending`, `not_observed`, `not_applicable` or `invalid_order`; null when a receipt answered and this machine did not run |
| `failures` | array of objects | the failing tests the run named: `name` (string), `place` (string, `path:line`), `message` (string) |
| `log_tail` | array of strings | present only on a `failed` check whose report names no failing test (its tests not counted, or every counted test passed while the command failed) and whose log is on this machine: the last 20 lines of the run's log that are not blank, with the terminal's control sequences taken out, each cut at 400 characters with `...` after the cut; fewer lines are all given; left out on every other check, and where the log is not on this machine (the plain answer's `whole output:` line then says where it is not) (spec s5) |
| `flaky` | array of objects | the tests that failed and then passed on the one rerun of the failing tests (spec s11), with the first run's place and message: `name` (string), `place` (string), `message` (string); always present, empty when none |
| `gone` | array of strings | names of tests in the earlier list that did not run in this one, the earlier list being that of the latest whole-run receipt on this machine's platform (any build), a `not available` one passed over; never changes the verdict or exit |
| `reason` | string or null | why: the broken or hung reason, the not-available text, the unproven reason (for `status` and `proven`, `<file> <what>` for each file that is not a receipt in the check's folder, joined `; `), the disputed receipts, or a failed build's first errors; a failure beside a dispute whose tests were not counted has `not counted` before the disputed receipts (left out when the failed receipt's own tests were not counted) |
| `missing_tool` | string or null | the tool to install, when a missing tool stopped the check |
| `changed` | array of strings | `status` and `run`: the covered files changed since the receipt |
| `changed_not_known` | bool | true when the covered code changed but ccjin cannot tell which files changed here; `changed` is then empty |
| `receipt_verdict` | string or null | the verdict word of the receipt shown on an unproven check (status, proven) |
| `platform` | string or null | the platform the receipt was made on, when known |
| `covers` | array of strings | the paths and globs the check covers, repository-relative: as the receipt records them when one answered, else as the check declares them |
| `local` | bool | run with no check file: the receipt is kept in the store only |
| `in_store_only` | bool | the receipt that would answer is in this folder's store only, not in validation/jin/ (status) |
| `age_seconds` | number or null | whole seconds before the question the shown receipt started, when the answer depends on its age (`--max-age`, or a fresh check's receipt that does not count) |
| `here` | bool | the answer counted only receipts made on this machine's platform with its tool versions (`ccjin proven --here`); `run` and `status` match this machine by default and do not say so |
| `proof` | string or null | `"local"` when `ccjin proven` takes the check's proof from the local-mode receipt store, even for a failed or flaky verdict; null otherwise |
| `disputed` | array of strings | names of tests that both passed and failed on this code, on a disputed check; empty when the dispute's tests were not counted (`tests` is then `{"not_counted": true}`) |
| `owed` | array of strings | the named platforms with no proof of their own, in the order named, on an unproven answer; empty otherwise |
| `others` | array of objects | each other named platform's newest receipt, in the order named (`status`): `platform` (string), `verdict` (string, the verdict word) and `receipt` (string, its id); always present, empty when there are none, and always empty for `run` |
| `replaces` | array of strings | ids of the same-key receipts of the check on this platform that the shown receipt stands in place of, including the disputed ones it settled; empty for any other run |
| `settles` | array of strings | ids of the disputed receipts the shown receipt settled, each also in `replaces`; the answer then says `once disputed`; empty for any other run |
| `numbers` | array of objects | the named numbers the shown receipt holds, in its order; empty for any other check: `name` (string), `value` (decimal), `unit` (string) |
| `notes` | array of strings | notes on the check that never change the verdict or exit: for `checks`, a covers glob that matches only files in git's index that are not checked out (outside a sparse cone, or deleted). In local receipts mode, `checks` puts the missing `runs.log` union line note (below) on the first check declared in the top `jin.toml`, if any. For `reproduce`: when ccjin cannot read the folder to tell whether the code the check ran is the folder's own code now, `kept in the store only: ccjin cannot tell whether the code it ran is the folder's own code now: <why>`. For `status`: one note for each store copy under `.jin/receipts/`, in a folder of the check, that is not a receipt. A copy refused when the store's index was built reads `store copy of receipt <id> is not a receipt: <error> (as of the last index build)`: it is not read again on each call, so the note stands on that build's reading. A copy found not to be a receipt when status reads it reads `store copy of receipt <id> is not a receipt: <error>`. A copy that cannot be read, or that sits in a folder no declared check owns, gets no note. A note changes neither the verdict nor the exit. |
| `caller_env` | array of strings | the names, sorted, of the variables the check names in `caller_env` whose value now differs from the one the newest receipt of this key on this platform recorded (`run`: why the check ran again; `status`: why it is unproven); never a value; empty otherwise |

## run, status, proven, checks

One object: `verb`, `commit`, `checks`, `problems`, `partial`, optional `notes` (`checks` only), `exit`, `next`, and `saved` last, only for `run`.

| Member | Type | Holds |
|---|---|---|
| `verb` | string | the verb answered: `run`, `status`, `proven` or `checks` |
| `commit` | string or null | the commit `ccjin proven` was asked about; null for the other verbs |
| `checks` | array of objects | one check object (above) per check answered, in the order answered |
| `problems` | array of objects | the problems found, in the check file for one; each: `file` (string), `line` (number), `col` (number), `what` (string, what is wrong), `fix` (string, what to do about it). For `checks`: each file under `validation/jin/` that is not a receipt, as `file` (repo-relative), `line` 1, `col` 1, `what`, and `fix` `remove <file>, or restore it from history`; exit 2. For `show <check>`, a check whose folder holds such files: the same problems, exit 6. For `run`: the same problems for each selected check whose folder holds such files; that check is not run, the other checks run as usual and keep the run line and saving; exit 2. `status` and `proven` list no such file as a problem: the check whose folder holds it is unproven, with reason `<file> <what>` for each file, joined by `; `, and next `remove <files>, or restore it|them from history; then: <the usual step>`; exit 6. A file in a folder no declared check owns changes nothing. A file that cannot be read (`Io`) is unchanged. For `checks` in local receipts mode: each bad `runs.log` line, with `col` 1, `what` `not a run log line: TEXT` (`runs.log is not UTF-8 text` for `line` 0) and `fix` `delete the line; the next run on its platform writes it again`. For `checks`: each receipt file it cannot read, with `what` `cannot be read: <error>` and `fix` `make the file readable by ccjin (its permissions), then run again`; exit 5 when no other problem is present, else exit 2 with these listed after the others. For `checks`, `status`, `show` (when no receipt has its id), `init` (when it proposes a jin.toml), `run` and `learn`: each check file ccjin could not check, as `file` (the check file), `line` 1, `col` 1, `what` `ccjin could not check this check file: it is not on disk and the paths this folder leaves out cannot be listed, so it cannot be told left out from deleted: <error>` (a tracked check file missing from disk while the listing fails; `fix` `make the listing work (in a jj folder, where jj runs), then run again`) or `ccjin could not check this check file: it is left out of this folder and what the folder holds for it cannot be read: <error>` (a left-out check file unreadable from the index or `@`; `fix` `make the folder readable (in a jj folder, where jj runs), then run again`); in `checks` these come before the unreadable receipt files, with the same exit rule, except that `checks` answers exit 3, `jj`, when one of these is present, no exit-2 problem is, no receipt file is unreadable, and the folder is a `.jj` folder where jj is not installed; the other verbs answer, first that applies: exit 2 with the check files' problems alone when a check file has one (`reproduce` only for problems, before it runs; `show` only when no receipt has its id) (the check files that could not be checked are not listed then); else exit 3, `jj`, in such a folder; else exit 5 with only these (see the seam error). `status` lists no unreadable receipt file as a problem: the check standing on it is unproven, with reason `receipt <id> cannot be read: <error>`. |
| `partial` | bool | a `--failed` run: only the tests that failed in the latest whole-run receipt on this machine's platform (any build, a `not available` one passed over) were run; false for the other verbs |
| `notes` | array of strings | `checks` only: present only when the reply has notes. In local receipts mode, if the top `jin.toml` declares no check (even when there are no checks at all), the missing union line note goes here: `jin.toml: .gitattributes has no validation/jin/**/runs.log merge=union line: add it after validation/jin/** -diff merge=binary`. Otherwise it goes in the first top-level check's `notes`. |
| `exit` | number | the exit code |
| `next` | string | the next step. A command in it that names a path is written for the folder ccjin ran in: `git add` names each path from that folder (`../jin.toml` from `sub/`), with `./` before a path that starts with `-`; in a cone-mode sparse folder `git sparse-checkout add` names folders from that folder the same way, with no escapes; in a non-cone one `git sparse-checkout add` runs as `git -C <up> sparse-checkout add`, with its paths from the repository's top, each written as a gitignore pattern: a path with no `/`, or one that starts with `-`, gets a leading `/`; each `\`, `*`, `?` and `[`, a `!` or `#` that starts a path holding a `/`, and each space in the run of spaces ending the path is escaped with a backslash. `jj sparse set` and `ccwuji need` read paths from the repository's top, so theirs are from the top: `jj sparse set` names each path as one `--add=<path>` word, so jj never reads a path that starts with `-` as an option, and `ccwuji need` is given the path as it is, but a path that starts with `--` comes after `--` (`ccwuji need -- --json`). Every path, every `--add=<path>` word and every check id in a command is then one sh word: bare when it holds only ASCII letters, digits and `_ - . / + , : @ % =`, else in single quotes with each `'` inside it written `'\''`; a control character is quoted like any other, so the step spans lines. `remove <files>` names each file the same way. A step that runs an ad hoc check again (`ccjin run -- <command>`) is `ccjin run`, its options, `--` and the command's words, each one sh word, never `ccjin run` and the check's id. A step in words, not a command, is not quoted. A path the reply reports (`paths`, a receipt, a problem line) is from the repository's top. At exit 2 for `run`, `status` and `learn` with no problem to fix, when no check matches: `no check matches: see ccjin checks` with no words asked, `no check matches "<word>"[, "<word>"...]: see ccjin checks` with words asked |
| `saved` | object | `run` only: present when at least one check is counted, unless the call exits 2 with no check run or answered; in a session or not, and whatever the tokens-saved switch says; the tokens-saved count (below) |

A check file's problems found while `show`, `init` or `reproduce` run are answered in this same shape, with that verb's
name in `verb` (see the seam error). `reproduce` finds them before its run, so a refused reproduce runs nothing and
writes no receipt; `show` finds them only when no receipt has its id.

### saved (ccjin run)

A check is counted at most once for each receipt (keyed by session name, check id and receipt id; a new run or a new
receipt counts again). Where `CODETEAM_SESSION` is unset or empty, the working folder ccjin ran in stands for the
session name, so asking again from the same folder saves nothing more. At most 8 checks are counted per call: the first
8 not yet counted, in the order the call's runs and answers are listed. `counted` lists only those checks; `runs`,
`runs_made`, `runs_answered` and `baseline_*` are summed over them, and `seconds_saved` is the union of their measured walls (below).

| Member | Type | Holds |
|---|---|---|
| `counted` | array of objects | one per counted check, in order: `check` (string, the check's id), `chars` (number, characters of the run's raw output, or the length of the answering receipt's log), `ran` (bool, true when this call ran the check, false when a receipt answered it) |
| `runs` | number | K: counted runs made plus counted receipts that answered |
| `runs_made` | number | runs this call made |
| `runs_answered` | number | checks a receipt answered, with nothing run |
| `baseline_chars` | number | characters of the raw output of the K counted runs |
| `output_chars` | number | characters of what ccjin printed (the object without `saved`) |
| `baseline_tokens` | number | B: tokens of the raw output |
| `output_tokens` | number | X: tokens of what ccjin printed |
| `tokens_saved` | number | N: B - X, never below 0 |
| `percent` | number | P: N * 100 / B, rounded down; 0 when B is 0 |
| `seconds_saved` | number | whole seconds of the counted receipted runs that answered instead of running again: the union of their measured walls (`started_ms` to `started_ms` + wall), so runs that overlapped or touched count once, rounded once, half up; a wall not measured counts nothing |

## learn

`ccjin learn [<check or path>...]`: each selected check run under the tracer to find what its cover leaves out: once,
and on macOS a cargo check whose build linked is run once more at once, with both runs' reads reported together
(spec s8). It writes no receipt and no line in the record of runs. One object, in the shape of `run` without `saved`:
`verb`, `commit`, `checks`, `problems`, `partial`, `exit`, `next`.

| Member | Type | Holds |
|---|---|---|
| `verb` | string | `learn` |
| `commit` | null | always null |
| `checks` | array of objects | one check object (above) per check, in order, carrying its learning run's verdict (where a second run was made, the second run's verdict and what it could not watch, with both runs' reads); `receipt` and `receipt_file` are null, since a learning run writes none; `moved_results` names where the learning run moved an earlier results file, when it moved one (spec s8). Its `notes` hold, in this order: one line for each path the run read that the check's `ignore` takes out of the cover (`read <path>, which its ignore takes out of the cover`); one line for each program the tracer could not watch, with its fix (`<program> was not watched, so what it read was not seen: <fix>`); and, when the run's reads cannot be sorted, the runner's error (`its reads cannot be sorted, so it gets no also line: <error>`) |
| `problems` | array of objects | one per path a run read that its check's cover leaves out, in order; each: `file`, `line`, `col` (the check's place in its jin.toml), `what` (`check <id> read <path>, which its cover leaves out`), `fix` (`add "<path>" to also`; for a path holding `*` or `?`, `add "<folder>" to also`, the nearest folder above it whose path holds neither, `.` at the top) |
| `partial` | bool | false |
| `exit` | number | the first that applies: 2 when no check was selected or a check read a path its cover leaves out; 5 when a check's reads cannot be sorted or a run hung or broke; 3 when a program was not watched or a check's tool is not available; else 0 (a failed run alone is 0) |
| `next` | string | the next step: for 2, the first problem's `fix`, or with none `no check matches: see ccjin checks` (with words asked, `no check matches "<word>"[, "<word>"...]: see ccjin checks`); for 5 and 3, the step to run again or the fix; for 0, that there is nothing to add |

What stopped the runs is answered as the seam error (below), with `learn` in `verb`.

## show

`ccjin show <receipt-id or check>`. One object: `verb` (string, `show`), then the receipt's facts, then the view's members,
then `exit` and `next`. A receipt found by id or by check:

| Member | Type | Holds |
|---|---|---|
| `receipt` | string | the receipt's id |
| `shared` | bool | the receipt is in validation/jin/, shared with everyone who has the repository; false when in this machine's store alone |
| `check` | object | `id` (string), `kind` (string, the grade of the evidence), `level` (string or null) |
| `verdict` | string | the verdict word (proven, failed, flaky, no tests, hung, broken, not available) |
| `reason` | string | why the verdict |
| `exit_code` | number or null | the exit code of the check's command, where it had one |
| `code` | object | the code the run was about, members below |
| `command` | array of strings or null | the words of the check definition's `run` member; null when it is not an array of strings |
| `platform` | string | `<os>-<arch>` the receipt was made on |
| `machine` | string | the configured machine name, or a short hash of the host name |
| `tools` | object | each tool name to its version (string) |
| `tests` | object | what the tests did, members below |
| `numbers` | array of objects | a measure receipt's named numbers, in its order: `name` (string), `value` (decimal), `unit` (string); empty for any other receipt |
| `log` | object | `chars` (number): the log's length in characters |

`code` members: `before` (string, the covered-code hash before the run), `after` (string, the hash after; differs from
`before` when the code moved under the run), `commit` (string or null, the commit the folder stood on), `clean` (bool or
null, whether the folder was clean), `sealed` (bool), `cover` (string, how the cover was decided: `whole`, `declared` or
`package`), `paths` (array of strings, the covered paths), `also` (array of strings, the `also` paths the check's definition names; empty when none), `starts` (string or null, the file the check's command starts, as its definition names it; null when it names none) and `pins` (array of strings, the runner's pinning files that the cover took in, in the runner's order; empty when the receipt holds no covered files). All three are always present.

`tests` members: `not_counted` (true; first, and present only when a `command` check's tests were not counted, with no `passed`, `failed` or `skipped`), `passed`, `failed`, `skipped` (numbers; none for a `measure` receipt), `failures` (array of `name`, `place`, `message` strings),
`flaky` (array of `name`, `place`, `message` strings: the tests that failed and then passed on the rerun, with the first run's place and message; empty when none),
`gone` (array of strings, names in the earlier list that did not run in this one; the earlier list is that of
the latest whole-run receipt on this machine's platform, any build, a `not available` one passed over).

The plain facts view adds a line `numbers  <name>=<value> <unit>` (comma-separated; `<name>=<value>` when the unit is empty) after the tests' lines and before `log`, when the receipt has numbers.

The plain facts view adds an `also`, a `starts` and a `pins` line after `covers`, each a comma-separated list, each left out when empty.

Added after those, only when the receipt was found for a check on its code here (not by id): `for_check` (bool, always
true), `disputed` (bool, the receipts that count for that code disagree, so the receipt shown answers nothing), `owed`
(array of strings, the named platforms with no proof of their own, in the order named), `others` (array of
`{platform, verdict, receipt}` strings, each other named platform's newest receipt, in the order named; empty when none).
The plain facts view adds a line `other    <platform>  <verdict>  receipt <id>` for each, after the receipt's facts.

Then, with `--log`: `log_text` (string or null: the receipt's whole log, null when it is not on this machine).
With `--tests`: `test_names` (array of strings or null: the receipt's test names, null when not here) and `tests_note`
(string: what one entry is, "one entry per test the tool reports; a loop inside a test is one entry").

`exit` is the verdict's code, except for the two shapes under "show: no receipt answers on this machine" (below), 2 for the problems answer, and 5 when the check's receipts disagree, 7 when the receipt is flaky and flaky does not count
for it (by check or by id; `next` names the check), 6 when a pass (proven, or flaky where flaky counts) is found for an
undisputed check with `owed` not empty (`next` is then `ccjin run`'s step naming those platforms); a log not here exits 0
unless one of those three holds.

### show: no receipt answers on this machine

Exit 2 is only for no receipt found at all (the target shape below), a fresh check's record and the problems answer. The other two shapes
are by check only, and the `error` text is about this machine while `exit` is the receipt's.

A check with no receipt that answers on this machine, while a receipt stands for its code elsewhere (without
`--anywhere`); `exit` is the receipt's verdict code (proven elsewhere with nothing owed gives 0), or 6 with the owed
step when a platform the check names is owed; its members are these only, with no `owed` or `others`: `verb`, `error` (string, `no receipt answers check <check> on this machine`), `receipt` (string, its id),
`verdict` (string, its verdict word), `differs` (string, `platform` or `tool`), `tool` (string, the tool's name; only when
`differs` is `tool`), `recorded` (string, the platform or tool version the receipt records), `current` (string or null,
this machine's platform or version of that tool; null when it has none), then `exit`, `next` (`ccjin run <check>, or to
see it: ccjin show <check> --anywhere`, unless the owed step replaces it). The plain answer is `ccjin: no receipt answers check <check> on this machine:
receipt <id> (<verdict>) was made on <recorded>, this machine is <current>` for a platform, or `... receipt <id>
(<verdict>) records <tool> <recorded>, this machine has <current>` (`none` when it has no version) for a tool.

A check whose newest receipt on this code here answers nothing (verdict hung, broken or no tests; not available never
appears), by check only: `verb`, `error` (string, `no receipt answers check <check> on this machine`), `receipt` (string,
its id), `verdict` (string, its verdict word), `reason` (string or null, null when the receipt gives none), then `exit`
(5 for hung or broken, 4 for no tests) and `next` (`ccjin run <check>`).

A target nothing answers for (exit 2): `verb`, `error` (string, `nothing answers for <target>`), `exit`, `next`. Where a check file has a problem and no receipt has the id, the answer is the problems answer of lines 64-66 instead: `verb` `show`, `checks` empty, `problems` filled, exit 2.

A fresh check given by name (exit 2; always run; its newest receipt is a record with an age, not an answer): `verb`, `error`
(same string), `fresh` (bool, true), `receipt` (string, the newest receipt's id), `age_seconds` (number, how long before
the question that receipt started), then, only when its receipts that count on this code disagree: `disputed` (bool, true), then `tests` (`{"not_counted": true}`, present only when any of the dispute's receipts was not counted; `disputed_tests` is then empty),
`disputed_tests` (array of strings, the tests the dispute is about), `dispute` (string, the reason naming the receipts
that disagree), then `exit`, `next`.

## reproduce

`ccjin reproduce`: one check run again and compared with a receipt or a claim. Members in order:

| Member | Type | Holds |
|---|---|---|
| `verb` | string | `reproduce` |
| `check` | object | the check object (above), absent in the problems answer below: the second run's answer for the check; its `notes` may hold the reproduce note (`kept in the store only: ccjin cannot tell whether the code it ran is the folder's own code now: <why>`) |
| `repeats` | object | what the run repeated: `{"receipt": <id string>}` or `{"claim": {name (string), value (decimal), unit (string)}}` |
| `tolerance` | number (fraction) | how far apart two numbers may be, as a fraction: 0.1 is 10% |
| `agreed` | bool | whether the second run agreed with what it repeated |
| `past` | array of objects | each first number the second run did not reproduce within the tolerance, in the first's order: `name` (string), `first` and `second` (each an object `value` (decimal), `unit` (string); `second` is null when the second run printed none) |
| `cannot` | string or null | why the receipt cannot be reproduced from its commit, or at the `--at` commit when given, when it cannot (the run wrote no receipt); null when it can |
| `exit` | number | the exit code |
| `next` | string | the next step |

Where a check file has a problem, `reproduce` answers before its run with the problems answer (the shape above): `verb` `reproduce`, `commit` null, `checks` empty, `problems` filled, `partial` false, exit 2, `next` the first problem's `fix`; no receipt is written.

## init

`ccjin init [--no-learn]`: before writing a proposed jin.toml it makes a learning run of each check (spec s4), unless `--no-learn`. Members in order:

| Member | Type | Holds |
|---|---|---|
| `verb` | string | `init` |
| `check_file` | string | what it did about the jin.toml at the repository's top: `written`; `kept` (one on disk, or one git tracks that the folder's sparse patterns leave out; never written over); or `no shape` |
| `shapes` | array of strings | the shapes the checks were proposed from (`cargo workspace`, `pytest`); empty unless `written` |
| `checks` | array of strings | the written check ids in file order; empty unless `written` |
| `notes` | array of strings | init's notes on the checks it wrote, in check order: `check <id> read <path>, which its cover leaves out; also cannot hold a path with * or ?: add "<folder>" to also`, or why a check is written as drafted (`check <id> is written as drafted: ...`: not installed, did not start, hung, broke, a program not watched with its fix, or reads that cannot be sorted); empty unless `written` |
| `why` | string or null | the text of why no shape was found; null unless `no shape` |
| `folder` | string | `made` if it made validation/jin/, else `there` |
| `gitattributes` | string | `added` if it added the line `validation/jin/** -diff merge=binary` to .gitattributes, `replaced` if it put that line in place of an earlier `validation/jin/** -diff` line, else `there` |
| `run_log_line` | bool | true when `init` added `validation/jin/**/runs.log merge=union` to `.gitattributes` (local receipts mode) |
| `changed` | bool | whether it changed any path (jin.toml, validation/jin, .gitattributes) |
| `exit` | number | 0; when `check_file` would be `kept` for a jin.toml that git tracks but that is not on disk while the folder's absent paths cannot be listed, nothing is written: 3 (`error` `not available`, `tool` `jj`) in a `.jj` folder where jj is not installed, else 5 (`error` `broken`, as the seam error below) with `reason` `jin.toml is tracked but not on disk, and the folder's absent paths could not be listed, so left out and deleted cannot be told apart: <error>`; when a proposal is to be written and another tracked check file cannot be placed (not on disk while that listing fails, or left out and unreadable), 5 as the unreadable problems above, or 3 `jj` for a `.jj` folder where jj is not installed, and nothing is written; any other seam error as below |
| `next` | string | the next step |

## install, uninstall

`ccjin install` and `ccjin uninstall`. Members in order:

| Member | Type | Holds |
|---|---|---|
| `verb` | string | `install` or `uninstall` |
| `lines` | array of strings | the plain answer's lines without `next:`: for install the notes on harnesses not wired, the plan's notes, then one line per step (`placed <path>`, `wired skill <path>`, `kept <path>: ...`); for uninstall one `removed <path>` per removal, or that there is no install record; a failure as `ccjin: cannot install: <what>` or `ccjin: cannot uninstall: <what>` |
| `placed` | array of strings | install only: each path this run recorded (the binary, skill files, folders it made), in order |
| `removed` | array of strings | uninstall only: each path removed, in order |
| `exit` | number | the exit code: 0 done (skips included); 2 (install) a path the install record cannot hold; 5 the record could not be read or written, or a disk step failed |
| `next` | string | the next step |

## stats

`ccjin stats [--since <time>]`: what the record of runs (runs.jsonl, below) and savings.jsonl (below) say for the window
from `since` to now; it starts no check. `--since` takes the `--max-age` grammar (a positive whole number and one of
`s`, `m`, `h`, `d`) and defaults to 7 days; a `--since` that does not read is a usage error (see the
seam error and usage error), exit 2.
Members in order:

| Member | Type | Holds |
|---|---|---|
| `verb` | string | `stats` |
| `since` | string | the start of the window, UTC, `YYYY-MM-DDTHH:MM:SSZ` |
| `record` | bool | false when neither runs.jsonl nor savings.jsonl holds a readable line (a line counts when it is JSON with a readable `time`, whatever its date); then every number is 0 |
| `tokens_estimate` | string | how `tokens_saved` is counted: `characters / 4 of the raw output the answered and run checks would have shown, less this output` |
| `calls` | number | `ccjin run` calls recorded inside the window |
| `checks_run` | number | checks those calls ran (a check with no receipt is neither run nor answered) |
| `checks_answered` | number | checks a receipt answered. An answer counts once per session (per working folder where the line has no session), check and receipt, and only where its first appearance in the whole record is inside the window |
| `share_answered` | number | `checks_answered` * 100 / (`checks_run` + `checks_answered`), rounded down; 0 when both are 0 |
| `answered_unmeasured` | number | counted answers whose recorded line has no start or no wall |
| `seconds_running` | number | the wall seconds of the runs: within one call, walls that overlap count once; the calls' milliseconds are summed and rounded once, half up |
| `seconds_saved` | number | the same for the counted answers: the wall seconds the answering receipts' runs took |
| `tokens_saved` | number | the estimated tokens saved: the sum, over the savings.jsonl lines inside the window, of `baseline_tokens` less `output_tokens`, each line at least 0 |
| `repositories` | array of objects | one per repository, sorted by name: `name` (string, the last folder name of the line's `top`), then `calls`, `checks_run`, `checks_answered`, `share_answered`, `answered_unmeasured`, `seconds_running`, `seconds_saved`, `tokens_saved` (numbers, as above, over that repository's lines); a line with `top` null, or with no `top`, is in the totals only; a repository named only in savings.jsonl appears with zero counts and its tokens |
| `exit` | number | 0 |
| `next` | string | `ccjin run` |

The plain answer: each facts line (the totals, then one per repository) ends `, ≈ N tokens saved (estimate)`. After the
totals line comes `  tokens saved is an estimate: characters / 4 of the raw output the answered and run checks would
have shown, less ccjin's output`.

The record: each `ccjin run` call that does not exit 2, or exits 2 beside checks that ran or answered, appends one compact line to `runs.jsonl` in `~/.local/state/ccjin/` (on Windows
`%LOCALAPPDATA%\ccjin`), unless `stats = false` is set in `~/.config/ccjin/config.toml`. Members in order: `time`
(string, UTC), `top` (string or null, the repository's top folder; null when no store was opened), `folder` (string,
the working folder), `session` (string, only when `CODETEAM_SESSION` is set and not empty) and `checks` (array of
objects: `id` (string), `receipt` (string or null), `answered` (bool), `verdict` (string), `started_ms` (number or
null) and `wall_seconds` (number or null, null where unknown)).

MOOT-aware mode (spec s16) adds no member to any answer: the output, `--json` and exit code are the same with it on or
off. Beside runs.jsonl it keeps `moot-days`, one line for each repository and day already filed (`YYYY-MM-DD`, a tab, the
repository's top folder as runs.jsonl holds it), and `moot-paused`, the RFC 3339 UTC time a pause ends.

The saving: each `ccjin run` call that has a saving (at least one check counted, not exit 2 with no check run or
answered) appends one line to `savings.jsonl` beside runs.jsonl, whatever the tokens-saved switch says: `time` (string,
UTC), `top` (string or null, the repository's top folder; null when no store was opened), `folder` (string, the
working folder), `verb` (string, `run`), `output_tokens` and `baseline_tokens` (numbers). Older lines have no `top` and
count in the totals only.

## clean

`ccjin clean [--older-than <time>]`: removes the store's old logs and moved results files; receipts are kept. Members in order:

| Member | Type | Holds |
|---|---|---|
| `verb` | string | `clean` |
| `older_than_ms` | number | the age used, in milliseconds: 2592000000 for the 30d default |
| `logs` | array of strings | the paths removed under `.jin/logs/`, repository-relative, in name order |
| `moved_results` | array of strings | the paths removed under `.jin/moved-results/<folder>/<file>`, repository-relative, in name order |
| `failed` | array of objects | present only when the sweep failed to remove or list something: `path` (string, `.jin/`-relative; may be a folder when it could not be listed: `.jin/logs`, `.jin/moved-results` or `.jin/moved-results/<folder>`) and `why` (string, the error's text), in the order the sweep met them; after `moved_results`, before `exit`. With no failures the object is unchanged |
| `exit` | number | 0 when the sweep is done (also when nothing was old enough or there is no store); 5 when `failed` is not empty |
| `next` | string | `ccjin run` at exit 0; with failures `<n> path(s) in the store could not be removed or listed; run ccjin clean again` (`1 path in the store ...` for one) |

Both arrays are empty when nothing was older than the age, or when the repository has no `.jin/`.

When clean cannot finish (the store cannot be opened): `verb` (`clean`), `error` (string, `broken`), `reason` (string, why), `exit` (5), `next`
(`<reason>; run ccjin clean again`). An age `--older-than` cannot read is a usage error (exit 2, see the seam error and usage error). Outside a git repository, or in a jj workspace with no `.git` of its own (not colocated): `verb` (`clean`), `error`
(string, `not a git repository`), `exit` (2), `next` (`run ccjin inside a git repository` for a plain folder; `run in a
colocated jj folder or a git checkout` for the jj case).

## seam error and usage error

When the seam cannot give a verb its checks, the verb answers one object: `verb` (string, the verb), the error members
below, `exit`, `next`.

| Case | Error members | exit |
|---|---|---|
| a needed program is not installed | `error` (string, `not available`), `tool` (string, the missing program; `jj` in a `.jj` folder where jj is not installed, for every verb that stops on the folder's absent-path listing (spec s9): `run` and `learn` when listing the left-out paths fails; `status` and `show` (by check) when reading the folder fails at that listing; `init` when a jin.toml git tracks is not on disk; and `checks`, `status`, `show`, `init` (proposing), `run` and `learn` when a tracked check file is missing from disk and that listing fails (`checks` only when no exit-2 problem is present and no receipt file is unreadable; `status`, `show`, `run`, `learn` and `init` (proposing) only when no check file has a problem, since a problem answers exit 2 first)) | 3 |
| a program ccjin ran failed. When the folder's absent paths cannot be listed because jj ran and failed (jj not installed is the row above): `run` and `learn` refuse (reason `the paths this folder leaves out cannot be listed: <error>`); `status` answers each check unproven with its reason (`could not tell which paths are absent from the folder: <error>`), not through git; `show` by check is this row, reason `the code check <id> covers cannot be read: could not tell which paths are absent from the folder: <error>`; `checks` answers through git and `init` from disk. Where a tracked check file is missing from disk while the listing fails, left out cannot be told from deleted: `status`, `show`, `run` and `learn` refuse with the check file as a problem ccjin could not check (exit 2 first when a check file has a problem, else exit 5, or 3 `jj` above; see the last row), `checks` names it as a check file it could not check (exit 5 when nothing else is wrong; 3 `jj` above), and `init` writes nothing and exits 5 (3 `jj` above) when the top `jin.toml` is tracked and not on disk; when it proposes, a check file's problem answers exit 2 first | `error` (string, `broken`), `reason` (string) | 5 |
| `ccjin proven` at a commit with a receipt file git cannot read | `error` (string, `broken`), `reason` (string, `cannot read the commit: git failed: <git error>`); `next` is `the run broke: <reason>; run again`. It is never 2. | 5 |
| a commit with no check file | `error` (string, `no check file`); `next` is `add a jin.toml, then: ccjin run`, except for `ccjin reproduce <receipt>` without `--at` when HEAD's tree holds a jin.toml: `ccjin reproduce <receipt> --at HEAD` | 6 |
| not a git repository, a commit that does not resolve, no check file here, nothing to reproduce, no proposal for `init` | `error` (string, the message itself, e.g. `not a git repository`); for `not a git repository`, `next` is `run ccjin inside a git repository` in a plain folder, `run in a colocated jj folder or a git checkout` in a jj workspace that is not colocated | 2 |
| `ccjin checks`, `run`, `status` and `learn` with no tracked jin.toml and an untracked one on disk at the repository's top or at or under the folder asked (with none on disk, the row above, unchanged) | `error` (string, `not tracked`), `paths` (array of strings, the untracked check files, repository-relative, sorted); `next` is `git add <paths>, then: ccjin checks`, each path written from the folder ccjin ran in (`git add ../jin.toml` from `sub/`) as one sh word, as `next` above says | 2 |
| `ccjin run` and `ccjin learn`: the selected checks take in paths the folder left out; a check file the folder leaves out is read from the index or `@`, so its checks are declared, and only a selected check that takes in a left-out path is refused (what a check covers, with its `also`, `starts` file and runner's pinning files, but not a path its `ignore` takes out that `also` does not name; a check's own check file; or under `validation/jin/`); nothing runs | `error` (string, `not checked out`), `paths` (array of strings, sorted, each once: every left-out entry a selected check takes in, either a path or a folder named once without a trailing slash, when every tracked path under it is left out and taken in by a selected check; the topmost such folder, never `validation` itself, so a missing `validation/jin/` is `validation/jin`), `checks_by_path` (object: each entry of `paths`, in that order, to the sorted ids of the checks taking it in; for a folder, of any path under it); `next` is one fix for them all: `jj sparse set --add=<a> --add=<b>` in a jj folder (each `--add=<path>` one sh word, `'--add=a b'` for a path with a space), else `ccwuji need <a>; ccwuji need <b>` where Wuji is installed (both with paths from the top, ccwuji's as they are, but `ccwuji need -- <a>` for a path that starts with `--`), else, in a cone-mode sparse folder, `git sparse-checkout add <a> <b>` naming folders only: a left-out file by its folder, a folder as it is, none under another named folder, none for a file at the repository's top; each written from the folder ccjin ran in with no escapes, `./` before one that starts with `-`, with `--skip-checks` after `add` when any holds `*`, `?`, `[`, `]` or `\`; and `git sparse-checkout reapply` when only top files are left out; in a non-cone one `git -C <up> sparse-checkout add /<a> <b/c>`, where `<up>` is the way from the folder ccjin ran in to the top (no `-C` at the top), and a path with no `/`, or one that starts with `-`, gets a leading `/`; each `\`, `*`, `?` and `[` in a path, a `!` or `#` that starts a path holding a `/`, and each space in the run of spaces ending the path is escaped with a backslash; in every form each path is then one sh word, as `next` above says | 2 |
| the check files have problems (for `reproduce`, before its run), or, for `checks`, `run` and `show <check>`, a file under `validation/jin/` that is not a receipt | not this shape: answered as the report above, `problems` filled | per the report (2; 6 for `show`) |
| a receipt file under `validation/jin/` that `ccjin checks` cannot read, or a check file ccjin could not check (not on disk while the left-out listing fails, or left out and unreadable from the index or `@`; `checks`, `status`, `show`, `init`, `run` and `learn`), and no other problem | not this shape: answered as the report above: `problems` names every such file, `exit` 5, `next` `<files> cannot be read: make it readable, then run ccjin checks again` (`ccjin <verb>` for the other verbs; `<files>` are all of them, joined by `, `; `make them readable` for more than one); a check file not on disk while the left-out listing fails is not "cannot be read" but `<files> cannot be told left out from deleted: make the listing work (in a jj folder, where jj runs)`, alone or after the `cannot be read` part (joined by `; `), then `, then run ccjin <verb> again`; in a `.jj` folder where jj is not installed, the `not available` row (exit 3, `jj`) answers instead, except for `checks` when a receipt file under `validation/jin/` is unreadable (5) | 5 |

A command line ccjin cannot act on has no `verb`: `error` (string, `usage`), `what` (string, what is wrong), `fix` (string,
what to do), `exit` (number, 2), `next` (string, the same text as `fix`).
