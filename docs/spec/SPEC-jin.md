# SPEC: Jin

This is the one specification of Jin, the command `cjin`. It describes the finished product. It is folded from the
design page of 2026-12-15 (Bob) and the thirteen pages of rulings made on 2026-12-15 and 2026-12-16. It replaces the
specifications of Jin 1 (`ccjin`) and Jin 2.0.

Each rule is numbered and appears once. The tag after a rule names where it comes from: `[design]` is the design
page, `[r20]` is ruling 20, `[help]` marks a spelling taken from `cjin --help` where the design gives none,
`[config]` marks a `jin.toml` spelling taken from what the program reads, and `[answer]` marks a point the designer
settled when rulings 9 were handed over. Bob's own decisions are the design page and the rulings marked `Bob`; the
others stand unless he overturns them. Where a later ruling narrows an earlier one, the rule here says what the
later one says.

## 1. What Jin is

1.1 Jin is a command an agent or a person runs in place of running tests, as they would run lint. Given a change and
a level, it runs the tests that change needs, says which tests it did not run and why, and points out tests that are
not earning their place. [design]

1.2 Jin reports and exits with a code. It never decides what a result blocks. It knows no owners, gates, teams or
folders to widen; those belong to the caller. [design]

1.3 Jin exists to stop agents writing tests with no value, and to stop them rerunning tests because "only a run I
made can be trusted". [design]

1.4 Jin names no owner. Its output states facts and never says who should act. [r16]

1.5 Jin asks no questions. It prints facts, takes options and returns an exit code. [r53]

1.6 Jin never falls back to running more. When it cannot decide, it refuses and names the cause. [design]

## 2. The tree, zones and levels

2.1 The repository is a tree of nodes: the repository, its zones (kits, libraries), and the units inside them. The
depth is not fixed. [design]

2.2 For now the tree has three tiers: the repository, its zones, and each zone's units. A unit is one source file of
a zone. More tiers can come later; nothing may assume exactly three. [r3]

2.3 Zones are declared. `jin.toml` names each zone and the paths it holds. Nothing is guessed from crates or
folders, and Jin reads no other tool's files to find zones. `cjin init` drafts the first map (rule 9.9). [r2, r46]

2.4 A file in no zone belongs to the repository node only. It is nobody's unit. Jin gives the count of such files in
one line. [r26]

2.5 Every test has a level and faces inward. A ZUT tests one unit. A ZIT tests the units of one zone working
together. A test across zones is at the next level up, and the top level is repository-wide. ZUTs and ZITs never
leave their zone. [design]

2.6 `jin.toml` lists the level words in order, lowest first:

```toml
levels = ["zut", "zit", "rit"]
```

A level covers itself and every level before it in the list. Ting stores a level as a word and knows no order.
Every verb but `init` refuses a `jin.toml` that lists no `levels`, and prints the line above as the fix; `init`
writes that line when `levels` is missing (rule 9.9). [r1, r63]

2.7 A test belongs to the zone its file sits in, at the level it declares. A test of a level above the zones belongs
to the repository node, and may live outside every zone. [r4, r44]

2.8 `jin.toml` sits at the repository root. It holds:

| Key | What it holds |
| --- | --- |
| `levels` | The level words, lowest first (rule 2.6). |
| `[[zone]]` | One table per zone: `name`, one word, and `paths`, the folders or files it holds, relative to the root. A path belongs to one zone. |
| `outside` | Files outside the repository whose bytes count (section 8). |
| `[[runner]]` | One table per test tool: `name`; `kind`, one of `cargo`, `pytest` and `swift`; `roots`, the folders the runner lists tests in. |

```toml
levels = ["zut", "zit", "rit"]

[[runner]]
name = "rs"
kind = "cargo"
roots = ["catalog", "loans"]

[[zone]]
name = "catalog"
paths = ["catalog"]

[[zone]]
name = "loans"
paths = ["loans"]
```

[config]

2.9 A `jin.toml` in Jin 1's form (with `[[check]]` tables) is refused with the steps to move it to this form. [r67]

## 3. Declarations

3.1 A test file declares its level in the file, with the line `codechi:test <level>` written in the language's
comment form. In Rust that is `// codechi:test zut`; in Python, `# codechi:test zut`. Ting reads the line. The line
goes on the first lines of the file, before any code; an attribute such as `#![cfg(unix)]` is code. [design, r17,
r44, r84]

3.2 A test's level comes only from its declaration. `jin.toml` holds no level setting for a test or a folder; it
holds the ordered `levels` list and the zones. [r17]

3.3 A file is a test file when the runner lists tests in it. Ting's guess from a file's path never makes one, and no
product file is renamed to satisfy a tool. [r31]

3.4 A test file is undeclared when the runner lists tests in it, it is not a product file (rule 3.8), and it carries
no declaration. [r31]

3.5 An undeclared test file is never run. When the change reaches one, or one is new or edited, `prove` exits 3 and
names each such file with the exact line to add. When the file holds `codechi:test` text that Ting did not record as
a declaration, the refusal says on which line it is and that it must come before any code (rule 3.1). Undeclared
test files the change does not reach are counted in one line and do not stop the run. Only files inside the scope
(rule 6.1) are checked. [design, r18, r30, r84]

3.6 A declared level that is not in `levels` is refused, naming the file and the listed words. [r36]

3.7 A declared test file with no tests is a mistake. When a new or changed declared test file is in scope, its
listing succeeded, and the runner lists no test in it, `prove` refuses (exit 3). It names the file and the usual
causes and their fixes: wire it into the build, make the collector match it, stop ignoring its tests, or remove the
declaration line if the file is a helper. This is not the same as a level that has no tests, which holds (rule 5.8).
A declared file that may hold a test Ting cannot place, one the runner lists under the file's test target, is never
refused as holding no tests (rule 7.5). [r45, r67, r89]

3.8 A test written inside a product file runs. Jin never refuses a code layout. Such a test is a test of the lowest
level, of its own file. Each run that includes one prints one line per file with its cost and its fix. The cost: an
edit to the test changes the product file, so every result that reaches that file goes stale. The fix: move the test
body to a sibling test file that declares its level; in Rust, `#[cfg(test)] mod tests;` with the body in `tests.rs`,
which keeps access to private items. The line is feedback and never changes the exit code. It is given only for test
bodies written inside a file that also holds product code, never for a test module in a file of its own (rule
3.11). [r19, r77, Bob]

3.9 The standard Code Chi's own repositories follow is that tests live in their own files, each declaring its level.
The Rust project holds its compiler to the same standard (its `tidy` check `unit_tests`). Holding a repository to it
is a lint rule, not Jin's. [r29]

3.10 A test that declares a zone level and lies in no zone is refused by `prove`. Jin names the file and the two
fixes: add its path to a zone, or declare a higher level. [r56]

3.11 A test module in a file of its own is a test file. A Rust `tests.rs` or `*_tests.rs` that product code mounts
with `mod` or `#[path]` holds only tests: it needs the declaration like any test file, and without one it is not run
and `prove` gives the exact line to add (rule 3.5). [r77]

3.12 Adding the declaration line is not a change to a test. A test file whose only difference from the base is its
`codechi:test` line is not a new or changed test file for selection (rule 6.4), so committing declarations selects
nothing. The check costs nothing when nothing changed: only test files that differ from the base are read, in one
batch. [r75, r83]

## 4. Results, receipts and what makes them stale

4.1 A result is what one run of one test gave on the code it ran on: a pass, a failure or an error. Results of the
same code that disagree are a dispute. Each test has one identity, and each result has an id. [design]

4.2 A receipt says: these tests of this node, at this level, passed on this code. It holds the hash of the code it
covers and the receipts below it that it relied on. [design]

4.3 A receipt is only ever a pass. An error, a dispute or a blocked child writes no receipt. [r24]

4.4 Receipts live in Jin's database, never in the tree. [design]

4.5 A receipt stores the hash of each file of its node, so the next run can name what changed without a base. It
also stores the hashes of the declared `outside` files its tests carry (rule 8.3). [r23]

4.6 A receipt says what it stands for: every test of its node at that level (complete), or only the tests that have
results (partial). A complete receipt means every listed test of the node at that level holds. Undeclared tests that
were left out make the receipt partial, and the output says how many were left out. So does a test Ting cannot place
whose level cannot be told (rule 7.5). [r34, r74, r81]

4.7 Tests the change does not reach keep their stored results. A node's receipt is written when every one of its
tests at that level that has a result holds, whether it ran now or earlier. The receipt is complete when every listed
test has a result and holds, and partial otherwise (rule 4.6). [r9, r34, r66, r74]

4.8 A zone's receipt holds the hash of the zone's code as git sees it (index entries, with worktree edits), and the
fact that every test of the zone at that level and below holds. When that hash matches, nothing inside the zone is
looked at. [r7]

4.9 A file left out of a sparse checkout is its git index entry, unchanged. It is never missing. [design]

4.10 A ZUT's result covers the test's own file, the files of its own zone that Ting says it reaches, and the files
of its own zone it was seen to read. A file it reaches or reads outside its zone is not covered and never makes it
stale. Jin reports it: `<test> is declared zut but reads <path> in zone <zone>`. [r5]

4.11 A ZIT's result covers the same, across its whole zone. [r6]

4.12 A test above the zones covers its own file and, for each zone it reaches, that zone's interface when Ting says
the reach goes through the interface. Until Ting can answer that, it covers the zone's whole code hash, and Jin says
so each time: `Ting cannot yet say whether <test> reaches <zone> through its interface`. [r8]

4.13 What a test is built from is not a read outside its zone. The sources of a unit that the test's own unit
declares as a dependency are compiled into it through that unit's interface. Only a file a test opens while it runs
can be reported as a read of another zone. What a test is built from and what it was seen to read are kept apart,
in the store and in every rule: build inputs decide what a result covers, and observed reads only add files the
test opened while it ran. What a test is built from is what the compiler read, and nothing else in the package: a
README or an unrelated file never makes a result stale. [r57, r69, r79]

4.14 A read of a file in no zone is not a read of another zone. It is not reported per test. [r40]

4.15 Rules 4.10 to 4.12 say what makes a stored result stale. They do not make Jin collect a list of covered files
for each test. [r21]

4.16 A receipt goes stale only when the code it covers, or the test itself, is edited. A new compiler, tool or
package changes nothing: untouched code is not being worked on. [design]

4.17 Ting's reach alone makes a result stale. A stored result answers for a test that Ting reaches from a changed
file only when it was recorded at the current content of every changed file that reaches it. What the test was seen
to read cannot overrule that. [r32]

4.18 The same code and the same failure is never run again. A stored failure, error or dispute for the same code
answers before any selection rule is applied. [r32, r43]

4.19 A failure, error or dispute recorded for a test removes every receipt that stood on it, at its node and above,
in the same database transaction. [r35]

4.20 A missing receipt is treated as a stale one. There is no first recording and no baseline: receipts appear where
work happens and spread upward as each level is asked. [design]

4.21 A failure a tool reported is never lost. Whatever happens after a test's failure is reported (the rest of its
group gives no clear result, a retry is stopped by `--within`, a later test times out), that failure is stored
against that test. [r73]

4.22 Reads in a shared file run stay shared. The tests of one file that ran together share what that run was seen to
read, so an edit to a file one of them read can rerun its siblings in the same file. This is accepted. [r80]

## 5. The procedure

5.1 One procedure runs at every level:

1. If this node's receipt matches the current hashes, trust it. Look no deeper.
2. If not, go down one level and do the same for each child.
3. If a child fails, this node is blocked. Report it and stop.
4. When every child holds, run this node's own tests that the change reaches, and write the receipt.

[design]

5.2 Jin run at a level covers that level and everything below it, inside the zones the change touches, or the one
zone named by `--zone`. The current folder never chooses a zone. It never looks above. [design, r66]

5.3 When a change reaches the zone's public interface, Jin says so and stops there. The level above acts on it.
This is information and never changes the exit code. [design, r66]

5.4 Jin never reruns a test whose stored result holds, pass or fail, and has no option that forces it. [design,
r66]

5.5 A full run is this procedure started at the repository node over every zone, asked for by a person with
`cjin prove --level <word> --full --because "<reason>"`. In a full run a test with no stored result does run. No rule
and nothing in Jin starts one. [design, r28]

5.6 `--full --zone <name>` is allowed: a person may ask for everything in one zone. [r37]

5.7 A full run trusts only a complete receipt (rule 4.6). [r34]

5.8 A level with no tests holds, and the output says so. [r34]

5.9 A selected test for which the runner gives no result is an error, never a pass. [r34]

5.10 A test file run that gives no clear result is retried one test at a time. That runs the same tests, not more.
[r14]

## 6. Selection and scope

6.1 Scope comes first. A run at level L considers only the tests that belong to a zone the change touches, at levels
up to L, and the repository node's tests when L is above the zones. Whatever Ting reaches outside that is ignored:
not run, not refused, not read. Declaration checks, receipt reads and outside-file hashes happen only inside the
scope. [r30]

6.2 Only zones the change touches are visited. A zone with no changed file is not looked at, receipt or not. [r22]

6.3 The changed files of a zone are, against its receipt, the files whose hash differs from the hash the receipt
stored for them. With no receipt, they are the files that differ from `--base`. [r20]

6.4 The tests to run in a node at a level are: the tests of that node and level that Ting reaches from the changed
files; those whose earlier recorded reads include a changed file; and the test files that are themselves new or
changed. A test file whose only change is its declaration line is not new or changed (rule 3.12). Nothing else runs.
[r20, r75]

6.5 Every test of a test file Ting reaches is selected. A test selected only by its recorded reads is run by its own
id, and the other tests of its file are left alone. [r33]

6.6 When Ting reaches a test file only through edges it marks uncertain, a test of that file whose stored result is
a pass, and whose recorded reads do not include the changed file, is not selected. A test with no recorded reads is
selected. A reach Ting is sure of always selects. [r39, r43]

6.7 No result is not a reason to run. A test with no stored result that the change does not reach is left alone:
the code shipped under the earlier tests, and that state is trusted. The full run is the one exception (rule 5.5).
[r21, r28]

## 7. What Jin asks Ting

7.1 Jin sits above Ting. It asks Ting what a change reaches (blast radius), which files are tests and at what level,
and whether code reaches another zone through its interface or around it. Jin parses no source code and builds no
graph of its own. [design]

7.2 Declarations are read through Ting 1.0.1 or later. [r17]

7.3 Where code goes through the interface, the level above trusts the zone's receipt and reruns only when the
interface changes. Where code goes around the interface, the receipt is not trusted for that connection: the test
above reruns, and Jin says why each time. [design]

7.4 What a test was seen to read on earlier runs adds to Ting's answer (a data file, for example). It never replaces
it, and it is never the boundary of what a folder is responsible for. [design]

7.5 When the test tool's listing gives no file for a test, Jin asks Ting where that test is declared. A runner never
reads source code to find it. A listed test Ting cannot place does not stop the listing. It belongs to its test
target as a whole: it is selected when any file the target is built from changes. Its level is the level every
declared test file of that target shares. When they differ, that one test is left out and named, and the receipt is
partial (rule 4.6). Jin says once per run how many tests Ting could not place, and that the cause is Ting's index,
not the repository. [r58, r81]

7.6 When the build tells which one file such a test is built from, the test belongs to that file: it takes that
file's node and its declared level, and is listed, selected and run as a test of that file. For a Swift test that file
is the one source of its target in which Ting has the test's name declared, or the target's only source. [r89]

7.7 When Ting cannot answer (no index, no declarations, an old Ting), Jin refuses and names the cause and the command
that fixes it. The exceptions are rule 4.12 and a test Ting cannot place (rule 7.5). [r15, r81]

7.8 When Ting says its index is incomplete, stale for a file it could not catch up, cut short or not run, Jin refuses
and prints Ting's own reason and the command that fixes it. `prove` and `--plan` ask Ting whether its index is
current before they read the repository. Any other completeness note from Ting is printed as Ting
gave it, and the run goes on. A test Ting marks uncertain runs unless rule 6.6 spares it. [r27, r39, r43, r66]

7.9 Jin sends Ting's questions in batches, many files or names to a call, never one call per file and never one
call whose size grows with the repository (rule 10.9). [r70, r86]

## 8. Outside the repository

8.1 A file outside the repository makes a result stale only when `jin.toml` declares it under `outside`. Tools,
packages, compilers and other repositories' source never do: their own tests answer for them. [r10]

8.2 A declared `outside` file is compared by its bytes. A declaration wins over every exclusion, lock and toolchain
files included: the repository asked for it. [r25]

8.3 A changed declared `outside` file makes the receipt that carries it stale, even when the zone's code hash
matches. [r23]

## 9. The verbs

Jin has seven verbs: `prove`, `proven`, `init`, `new-test`, `tests-for`, `forget` and `show`. Each answers `--help`
with its usage and options. `cjin --help` lists every verb and every option, and `cjin --version` prints the version.
[help, r66, r67]

### Exit codes

The design gives exits 3 and 5; exits 0, 1 and 4 are as `cjin --help` gives them. [r18, r49, help]

| Exit | Meaning |
| --- | --- |
| `0` | Every node asked for holds, or the verb did what it was asked. |
| `1` | A test failed, ended in error or is disputed, or (for `proven`) a node does not hold. |
| `3` | Refused. The output names the cause and the fix. |
| `4` | Jin could not run or could not read what it needs, or `prove --within` could make no progress (rule 10.5). |
| `5` | `prove --within` stopped before the work was done. Repeat the same command. |

9.1 A failure or a refusal outranks exit 5. [r49]

### `prove`

```text
cjin prove --level <word> [--zone <name>] [--base <rev>] [--plan] [--within <time>] [--jobs <n>] [--json]
cjin prove --level <word> --full --because "<reason>" [--zone <name>] [--within <time>] [--jobs <n>] [--json]
```

9.2 `prove` runs the procedure (section 5) for the change, at the level given and every level before it.

| Option | What it does |
| --- | --- |
| `--level <word>` | The level to prove up to, one of `levels`. Required. |
| `--zone <name>` | One zone of `jin.toml`. |
| `--base <rev>` | What the change is taken against where a zone has no receipt (rule 6.3). The default is the merge-base with the upstream branch, or `HEAD` when there is no upstream. |
| `--plan` | Say what would run and why. Run nothing. |
| `--full --because "<reason>"` | The full run (rule 5.5). Each needs the other. |
| `--within <time>` | The caller's bound on this call, such as `150s`, `10m` or `1h30m` (rule 10.3). |
| `--jobs <n>` | How many test files run at once (rule 10.7). |
| `--json` | The report as JSON. |

`--level`, `--zone`, `--base`, `--plan` and `--full --because` come from rulings 1, 20, 28, 37 and 38, and the
default of `--base` from ruling 66; `--within` and `--jobs` from rulings 49 and 50; `--json` from `cjin --help`.
[help]

9.3 Before it runs, `prove` says the size: how many tests, the estimated time from stored durations, and the changed
files that selected the most tests, largest first. [r48]

9.4 `--plan` says the same from what is known without building. A count not yet known is printed as "not yet known",
never as 0. [r48, r68]

9.5 `--plan` writes and creates nothing: no database, no folder, no tool link, no build. [r38]

9.6 A run answered by a receipt says so in its last line: the tests the receipt holds are counted as answered. [r85]

### `proven`

```text
cjin proven --level <word> [--zone <name>] [--json]
```

9.7 `proven` is read-only. It answers for a node at a level with step 1 of the procedure, and runs nothing. It exits
0 when every node asked for holds by a receipt that matches its code, and 1 when one does not. [r11]

9.8 `proven` writes and creates nothing: no database, no folder, no tool link, no build. [r38]

### `init`

```text
cjin init [--undeclared]
```

9.9 `init` drafts the zone map and tells the reader how to finish it. With no `jin.toml`, it creates one holding
the `levels` line and the `[[runner]]` tables it can detect at the repository root: a Cargo workspace or package
(`Cargo.toml`), a Python project (`pyproject.toml`, `setup.py`, `setup.cfg`, `pytest.ini` or `tox.ini`) and a Swift
package (`Package.swift`), one table for each it finds. It never changes runner tables that exist. With no `levels`,
it writes `levels = ["zut", "zit", "rit"]`. With no zones, it writes one zone per build unit (a Cargo package, a
top-level Python package, a library target of a Swift package; a Swift test target is not a zone). It never changes a
map that exists. [r46, r63, r65, r71, answer, config]

9.10 Every run of `init` prints, in this order: the map; for each pair of zones, how much one reaches into the other
and through which files, worst first, saying exactly what was measured; then plain steps. The steps say what to do
about each pair, how a merge or a split is written in `jin.toml`, what to leave alone, and the command that checks
the result. A reader who has never seen Jin must be able to act from the output alone. The same input gives the
same output. The example of a split never separates code from the tests placed with it: fixtures, helpers and
test-only build units under a folder of tests stay with those tests. [r46, r90]

9.11 `init` advises a merge only when two zones use each other in both directions: they cannot be tested apart. Each
advised merge states the size of the zone it would make. A merge that would put more than a third of the
repository's files in one zone carries a warning in the same line. Use in one direction is ordinary layering. For
it, `init` names the test files that make that use and gives the two fixes: declare the test at a higher level, or
test through a stand-in. [r62]

9.12 `init` lists the test files that carry no declaration, each with the exact line it needs. With `--undeclared`
it prints them in a form a script can apply: `<path>\t<line>`, one per file. `init` changes no test file. [r55]

9.13 The list holds only files in which a runner lists tests (rule 3.3): never a helper, a fixture, a `conftest.py`
or a file whose comment form Jin does not know. When a runner's listing is incomplete, `init` refuses and names the
listing. It never guesses from file names. [r64]

9.14 The level `init` proposes for a test file comes from what the test was measured to use. One source file of its
own zone gives the lowest level; several source files of its own zone, the zone level; another zone, a level above
the zones. [r63]

9.15 Many layouts keep tests in a folder of their own (`tests/` next to `src/`). When `init` drafts a map, it puts
each such test file in the zone of the one build unit it was measured to use, by adding its path to that zone. A test
file that uses several units is left outside the zones and proposed at a level above them. Against a map that
exists, `init` prints the paths to add, one per line, and changes nothing. [r56, r65]

9.16 `init` writes a folder, not its files. When every file of a folder goes to the same zone, the path added is the
folder: the widest such folder that holds no zone's path. [r90]

9.17 A test root that `init` accepts is one that `prove` accepts. [r67]

9.18 `init` is bounded by the size of the repository, not multiplied by it. It asks Ting in batches, many files in
one call, never one call per test file. It says at the start how many files it will measure and prints a line of
progress at least every 30 seconds. On a repository of several thousand test files it finishes in minutes.
`init --undeclared` builds nothing it does not need in order to list tests. [r70]

9.19 A refused `init` writes nothing: no zones, no runner tables, no `levels` line. [r76]

9.20 `init --undeclared` says where the line goes: on the first lines of the file, before any code (rule 3.1). [r84]

9.21 For a test Ting cannot place, `init --undeclared` gives the line for the file the test tool builds it from,
when that file is known from the build (rule 7.6). Otherwise it says plainly that the test will be left out until
Ting's index places it, and names the Ting command that shows the gap (`ccting grep`). [r89]

### `new-test`

```text
cjin new-test <path> --level <word> [--print]
```

9.22 `new-test` creates a new test file that holds the declaration line in the language's comment form, on its first
line. It says that the line must stay before any code (rule 3.1), and prints what remains to do and the `prove`
command to run after. [r44, r84]

9.23 `new-test` refuses when the file exists, when the level is not in `levels`, or when the level needs a zone and
the path is in none. A test of a level above the zones may live outside every zone. [r44]

9.24 `--print` shows the line and the placement check, and creates nothing. [r44]

9.25 Jin creates a new test file and never changes an existing one. [r44]

### `tests-for`

```text
cjin tests-for <file>... [--level <word>] [--json]
```

9.26 `tests-for` prints, for each file named, the tests whose stored results were recorded on its current content,
with each test's newest outcome. It is for other tools. It runs nothing and writes nothing. `--level <word>` keeps
only the tests of that level and every level before it, by the level each test file declares; a test written in
product code is of the lowest level. [r66, help]

### `forget`

```text
cjin forget <test> --because "<reason>"
```

9.27 `forget` clears only an error or a dispute, so the next `prove` decides afresh. It never reopens a pass or a
plain failure. [r12]

### `show`

```text
cjin show
```

9.28 `show` prints the findings Jin has stored. It takes no options. [help, answer]

## 10. Bounds and jobs

10.1 Jin has no batch caps: no limit on the number of tests in a run, no fitting to an estimated time, no built-in
wall deadline. `prove` runs every selected test to the end. [r47, Bob]

10.2 The caller bounds a call. Without `--within`, nothing stops the run. [r49]

10.3 `--within <time>` counts everything from the start of the call. After the bound has passed, Jin launches no
test run, and listing, Ting calls and builds are stopped. A test run is given its own limit (rule 10.6) or the time
the bound leaves, whichever is less, so the bound is overrun only by the time it takes to end what is running. A test
the bound stopped is not an error: it is left to run, and the next call runs it again. When work is left, `prove`
exits 5 with the same command to repeat. `--within` is allowed with `--full`. [r49, r61, r88]

10.4 A test file whose stored durations add up to more than the time left is held back, and the call exits 5. The
first launch of the call is the exception: it is launched, so that every call makes progress. Jin does not assume
30 seconds for a test with no stored duration. Under a bound, such a test runs alone, and a file run the bound would
stop before its own limit runs its tests one at a time, so that each test ends, or meets its own limit and is stored
as its error, before the bound can stop it. A Swift file run stays together: when no test of it ends within one
test's limit, Jin stops it, keeps the tests that finished, and runs the rest one at a time. [r61, r72, r88]

10.5 A call under `--within` either makes progress or says truthfully why not. Tests that finished are saved before
the call ends. When the bound passed before the first test could be launched, or the bound stopped every run the call
started before any test ended, `prove` says so, names how many runs started, and exits 4 instead of asking to be
repeated. It never says nothing was launched when something was. [r49, r88]

10.6 One test has a limit of 30 seconds; a file run of several tests has that limit for each. A test that passes its
own limit is stored as its error, with feedback that it is slow, so the next call does not launch it again. A build
has a limit of 6 minutes, or the time the bound leaves when that is less. [r52, r61, r88, answer]

10.7 `--jobs <n>` sets how many test files run at once in one call. The default is 1. [r50]

10.8 Jin does not look at the machine's memory or load, and does not wait for other `cjin` processes. How many run at
once on a machine is the caller's to limit. [r50]

10.9 No size of repository breaks Jin. No query, command line or message grows with the number of paths, tests or
zones in a way that can fail. Every list handed to the database or to another program is sent in bounded batches or
as a table; one test run is given at most 100 tests. [r86]

10.10 A stopped test leaves nothing running. When Jin stops a test, for its own limit or for `--within`, every
process that test started is ended before Jin exits, whatever tool started it and whatever process group it put
itself in. [r87]

## 11. Runners and languages

11.1 A runner lists the tests of its tool and runs the ones Jin selects. Jin runs Cargo, pytest and Swift. The
rebuilt Jin is never narrower than Jin 1. [design, r54]

11.2 Other languages are added one at a time, each as a complete runner that passes the runner contract suite and a
fixture repository in its language. [r54]

11.3 Only the packages of the selected tests are built. Nothing builds the whole workspace. [r42]

11.4 Only documented options of a test tool are used. Where a tool cannot build less than all its test targets by a
documented option, Jin lets it build what it needs and says so once, as a cost. [r60]

11.5 Jin never switches off another tool's protection in order to trace. Where a test tool cannot be traced as it
normally runs (SwiftPM starts its own sandbox), Jin runs it untraced, as the tool is normally run. It says once per
run that reads made while those tests ran were not observed. What such a test covers comes from what it is built
from and from Ting. [r59]

11.6 Tests that cannot be listed are unknown, never absent. When a root's tests cannot be listed (its build fails,
the tool is missing), `prove`, `proven` and `--plan` refuse for that root and say why. They never print "no test"
for it. [r78]

11.7 A Swift runner root is one Swift package. `init`, listing, building and `prove` all use the `Package.swift` at
the runner's root. A nested `Package.swift` is a package of its own only when `jin.toml` lists its folder as a root.
[r82]

## 12. The store

12.1 Jin keeps its results and receipts in its database: one database per repository per machine, under
`~/.local/state/ccjin/` (`%LOCALAPPDATA%\ccjin\` on Windows). [design, answer]

12.2 Results are saved as each test file's run finishes, not at the end. A killed or stopped run keeps what it
finished, and a long run holds little in memory. A test that finished in a run the bound stopped is saved too.
[r51, r88]

12.3 Opening an older database drops its receipts and keeps its results. Receipts are rebuilt as work happens.
[r41]

12.4 The store keeps what a test is built from apart from what it was seen to read (rule 4.13). [r69]

## 13. Refusals and feedback

13.1 Every refusal names the cause and the command or line that fixes it, and the verb exits 3. [design, r15, r18,
r67]

13.2 Feedback is a fact printed with the result. It never changes the exit code. [r19]

13.3 Output says only what is known, and only about this run. A count not yet known is printed as "not yet known",
never as 0. Feedback about costly tests (slow, reading another zone, written inside a product file) names only tests
selected in this run. [r68]

The refusals, by the rule that makes them:

| Refusal | Rule |
| --- | --- |
| A `jin.toml` that lists no `levels`, at any verb but `init` | 2.6 |
| A `jin.toml` in Jin 1's form | 2.9 |
| An undeclared test file the change reaches, or one that is new or edited | 3.5 |
| A declared level that is not in `levels` | 3.6 |
| A new or changed declared test file in which the runner lists no test | 3.7 |
| A test that declares a zone level and lies in no zone | 3.10 |
| `prove`, `proven` or `--plan` on a root whose tests cannot be listed | 11.6 |
| Ting cannot answer, or says its answer is incomplete, stale, cut short or not run | 7.7, 7.8 |
| `init` when a runner's listing is incomplete | 9.13 |
| `new-test` on an existing file, an unlisted level, or a zone level outside every zone | 9.23 |
| `forget` on a pass or a plain failure | 9.27 |

The feedback, by the rule that makes it:

| Feedback | Rule |
| --- | --- |
| The count of undeclared test files the change does not reach | 3.5 |
| A test written inside a product file: its cost and its fix | 3.8 |
| The count of files in no zone | 2.4 |
| `<test> is declared zut but reads <path> in zone <zone>` | 4.10 |
| `Ting cannot yet say whether <test> reaches <zone> through its interface` | 4.12 |
| A change that reaches a zone's public interface | 5.3 |
| A level with no tests holds | 5.8 |
| A partial receipt: how many undeclared tests were left out | 4.6 |
| How many tests Ting could not place, and that the cause is Ting's index; each one left out, by name | 7.5 |
| Why a test above a zone reruns where code goes around the interface | 7.3 |
| A completeness note from Ting, as Ting gave it | 7.8 |
| The size of the run before it starts | 9.3 |
| A slow test | 10.6 |
| Why a call under `--within` made no progress | 10.5 |
| A tool that builds all its test targets | 11.4 |
| Reads not observed for tests run untraced | 11.5 |

## 14. What was removed from earlier versions

14.1 From Jin 2.0 the rebuilt Jin keeps the body: the small crates and their contracts, the database store, one
identity per test, result ids, disputes and `forget`, the runners, and never falling back to running more. From
Jin 1 it keeps levels, and reading a left-out file from the git index. [design]

14.2 Removed from Jin 2.0: the recording run and the refusal to work without one; selection by read set alone; the
Python environment fingerprint; tool-changed batches; lock-file and toolchain rows; whole-repository planning that
loads all history; the prove over a whole publication tip; and Jin's own import-depth graph. [design]

14.3 Removed for good: receipt files in the tree, the `.jin/` folder, hand-written covers, and any text naming the
version-control tool earlier versions were built around. [design]

14.4 Removed by the rulings: the `level` setting on a test root in `jin.toml` (the declaration replaces it); the
batch limits of 60 tests and 6 minutes; the refusal of a test written inside a product file; and the refusal of a
listed test Ting cannot place. [r17, r47, r19, r81]
