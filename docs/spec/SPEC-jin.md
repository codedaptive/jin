# SPEC: Jin

This is the one specification of Jin, the command `cjin`. It describes the finished product. It is folded from the
design page of 2026-12-15 (Bob) and the fourteen pages of rulings (1 to 93) made on 2026-12-15 and 2026-12-16. It
replaces the specifications of Jin 1 (`ccjin`) and Jin 2.0. It is the only authority: the rulings pages are folded in
whole and are kept only in git's history.

Each rule is numbered and appears once. The tag after a rule names where it comes from: `[design]` is the design
page, `[r20]` is ruling 20, `[help]` marks a spelling taken from `cjin --help` where the design gives none,
`[config]` marks a `jin.toml` spelling taken from what the program reads, `[answer]` marks a point the designer
settled where the rulings were silent, and `[creator]` marks a point Jin's creator settled after the rulings. Bob's own decisions are the design page and the rulings marked `Bob`; the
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

1.6 Jin never falls back to running more on its own. Where a rule names a slower path, Jin takes it and says so.
Only a failing test or a failing build stops work (exit 1). Anything else Jin cannot go around is a tool fault (exit
4): it names the reason and the slower path the caller can take instead, and never says the code is wrong (rule
13.1). [design, Bob]

### What makes a good test

A well-designed test has three properties:

- **Fast:** It performs only the work necessary to establish its result.
- **Deterministic:** Given the same inputs, it produces the same result.
- **Traceable:** Its dependencies are explicit and readily identifiable, making it inexpensive to determine whether a
  change requires it to run.

**The cost of avoiding a test should be less than the cost of running it.**

Where determining whether a test needs to run would cost more than running the average test, Jin flags the test for
design review. Jin runs the test rather than attempting to devise an elaborate method to determine whether a receipt
can be reused.

Jin reports the reason to the agent. Where the inefficiency originates in Jin itself, Jin identifies it as a tool
defect rather than a test design defect.

[Bob, 2026-12-19: a design principle, not a runtime timing gate]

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
leave their zone. Using a shared zone is not leaving one (rule 2.10). [design, creator]

2.6 `jin.toml` lists the level words in order, lowest first:

```toml
levels = ["zut", "zit", "rit"]
```

A level covers itself and every level before it in the list. Ting stores a level as a word and knows no order.
A `jin.toml` that lists no `levels` is read with the levels above, `zut`, `zit` and `rit`. Every verb but `init`
warns of it once and prints the line above to add; it never refuses. `init` writes that line when `levels` is
missing (rule 9.9). [r1, r63, Bob]

2.7 A test belongs to the zone its file sits in, at the level it declares. A test of a level above the zones belongs
to the repository node, and may live outside every zone. [r4, r44]

2.8 Jin's settings file sits at the repository's top folder, in one of two places: `.code-chi/jin.toml`, the Code
Chi place, or `jin.toml`, the place from before 2.1. Where this spec says `jin.toml`, it means that file, in whichever
place it is.
- **Only at the top.** Jin looks only at those two paths under the top folder. A `jin.toml` or `.code-chi/jin.toml`
  in any folder below the top, or in a folder above it, is no settings file: it is a file of the repository like any
  other. Jin never searches for one.
- **One file.** When both places hold a file, the call ends as `bad-config`, naming both, and Jin picks neither. The
  slower path is to keep one. When neither holds a file, the call is one without a `jin.toml`, as before.
- **Paths are the top folder's.** Every path the file names (zone paths, runner roots, `per_case` files) is relative
  to the repository's top folder in either place, never to the folder that holds the file. A file moved from one
  place to the other means the same.
- **The settings digest** (rule 4.8) covers the settings, never the place. A file moved from one place to the other,
  with the same settings, leaves every receipt answering.
- **Jin never changes it by reading it.** Reading never moves, copies, rewrites, reformats or creates the file. Only
  `init` writes it (rule 9.9), and only by adding what is missing. Moving it to the Code Chi place is the
  repository's own explicit step, such as `git mv jin.toml .code-chi/jin.toml`. Jin never does it, and never
  overwrites a settings file that is there.
- **The Code Chi place is ccutillib's.** Jin finds `.code-chi/jin.toml`, and reads it as a TOML table, only through
  ccutillib's config-file interface. That interface names that one path and never searches. Jin has no locator or
  reader of its own for that path's settings: only `init`'s edit reads its text, to edit it (rule 9.9). The path is
  absent only where rule 4.25 calls a path absent: not found, or under
  a path that is not a folder, as where `.code-chi` is a file. That holds whether the interface says so as a missing
  file or as the error for it, such as a "not a directory" error. Any other error the interface gives in reading is
  never taken as the file being absent. A file the interface cannot read, or cannot decode as TOML, is `bad-config`, and its line names the file and the
  error the interface gave. The legacy `jin.toml`, and a file `CJIN_CONFIG` names, are not Code Chi paths, so Jin
  reads them with its own reader, as before 2.1. Whichever reader gave it, Jin checks what a settings file holds by
  one check, from its TOML table: the key table above and `old-config`. The check for both places is Jin's too. Jin
  never writes through that interface (rule 9.9).
- **`CJIN_CONFIG`,** when set and not empty, names the one settings file Jin reads in place of both places, for
  tests and tools. A relative value is taken from the folder the call runs in. Jin then looks at neither place and
  makes no check for both. Every other rule here holds for that file: paths in it stay relative to the repository's
  top folder, and reading it never changes it. `init` adds to it, or creates it, where it names, in a folder that is
  there: it makes no folder for it. Any other verb whose named file is missing ends as `bad-config`, naming the
  file as missing, since the caller asked for that file and no default stands in for it. Every line that names the
  file names it as the variable gave it.
- **Its defaults and checks are Jin's own,** in either place: this table, `bad-config` and `old-config` (rule 2.9).
  The line naming what to fix names the file by its path under the top folder, such as
  `.code-chi/jin.toml: [limits] test: "5 min" is not a time such as "5m"`. A path in either place that Jin cannot read
  as rule 4.25 says is `bad-config`. An absent one is not there, including where `.code-chi` is not a folder.
- **Only Jin's file.** Jin reads no other file under `.code-chi/` and changes none. Other tools' settings there,
  `Cargo.toml`, third-party manifests and a team's manifests are never Jin's settings.

It holds:

| Key | What it holds |
| --- | --- |
| `levels` | The level words, lowest first (rule 2.6). |
| `[[zone]]` | One table per zone: `name`, one word, and `paths`, the folders or files it holds, relative to the root. A path belongs to one zone. Optional `shared = true` declares a shared zone (rule 2.10); the default is `false`. |
| `outside` | Files and folders outside the repository whose bytes count (section 8). |
| `caller_env` | Optional. The names of the caller's environment variables whose values count, such as `["TAO_TEST_ADVISORY_DB"]` (rule 8.6). |
| `[[runner]]` | One table per test tool: `name`, one word with no `:` in it, since a test's id names its runner as the text before its first `:` (rule 15.6), and no other runner's; `kind`, one of `cargo`, `pytest` and `swift`; `roots`, the folders the runner lists tests in. |
| `[limits]` | Optional. `build`, the deadline for one build or one listing, such as `"20m"`; the default is 6 minutes (rule 10.6). `test`, the limit for one test, such as `"5m"`; the default is 30 seconds (rule 10.6). Each is a time written as `--within` writes one (`"150s"`, `"10m"`, `"1h30m"`), above zero. Each team sets its own deadlines: a repository with long builds or slow tests sets a longer one. |
| `watch` | Optional, a value or a table (rule 12.2). Missing or `false`, the default, Jin watches nothing while a run runs and judges each run by the look at its end alone. `true` keeps the system's reports of changes and the mark that closes them during each run, an experimental mode. A `[watch]` table sets `mode` (`"off"`, `"files"` or `"directories"`, default `"off"`), `scope` (`"prove"` or `"all"`, default `"prove"`) and `settle_ms` (a whole number of milliseconds, 0 or more, default 1000). A `[watch.prove]` table under it may set `mode` and `settle_ms` for `prove` alone, and nothing else. Any other value, key, mode or scope, or a `settle_ms` that is negative or not a whole number, is `bad-config`; Jin never falls back from a watch asked for to none. |
| `[feedback]` | Optional. `per_case`, the test files whose tests each run in a process of their own (rule 10.4); `recommendations`, whether feedback carries Jin's recommendation (default `true`); `programs` and `interfaces`, globs over Cargo package names and Swift target names: the programs whose tests are end-to-end, and the interface packages or targets (rule 13.4). In these globs `*` matches any run of characters and `?` one character, over the whole package or target name, case as written. |

A `jin.toml` Jin cannot accept is the tool fault `bad-config` (rule 13.1), exit 4, for every verb that reads it. That
covers text that is not TOML (bytes that are not UTF-8 included, since TOML is UTF-8), a table or key this table does
not name (inside `[limits]` included), and a value of the wrong form (a `[limits]` time Jin cannot read, or one of
zero). It also covers a `jin.toml` Jin cannot read: a folder, a FIFO, a socket or a device at that path, or a file
whose bytes Jin may not read. Its one line names the file as unreadable. Jin never puts a default in place of a value
it cannot read. The output says which line to fix in one line: the file, the table and key, and what is wrong, such as
`jin.toml: [limits] test: "5 min" is not a time such as "5m"`. Its slower path is that line fixed, then the same
command. A Jin 1 `jin.toml` is not this case: it is `old-config` (rule 2.9).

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

2.9 A `jin.toml` in Jin 1's form (with `[[check]]` tables) names no zones and no runners, so nothing can run from
it. It is the tool fault `old-config` (rule 13.1), and its slower path is the steps to move it to this form, which
Jin prints. [r67, Bob]

2.10 A zone may be declared shared, with `shared = true` in its table. A shared zone holds what other zones are
written against: data types, interfaces and stand-ins. An implementation is never put in a shared zone. Jin reads no
source code (rule 7.1), so it takes the declaration as written.

- **Using it is not leaving a zone.** A test that uses a shared zone's code stays in its own zone, at its own level.
  The use never moves it above the zones. It does not count when `init` proposes the test's level or places its file
  (rules 9.14 and 9.15), except for a test file that uses no zone but shared ones: that file is placed by them as any
  test file is. A shared zone's file that a test reaches or reads is never reported as a read of another zone (rule
  4.10). `init` never advises a merge with a shared zone, and never names a test file for using one (rule 9.11).
- **Its files count as every zone's own.** A test's result covers the shared zones' files it reaches or was seen to
  read, as it covers its own zone's (rules 4.10 and 4.11). Every zone's receipt stores and compares the hashes of the
  shared zones' files with its own (rules 4.5, 4.8 and 6.3). A test still belongs to the zone its file sits in (rule
  2.7).
- **A change in it reaches its users' tests through Ting.** A zone holding a test that Ting reaches from a changed
  file of a shared zone is touched by the change (rule 6.2), and that test is selected as rule 6.4 selects any test
  Ting reaches. `--zone` naming a shared zone visits those zones too. This is the one way a change in one zone reaches
  the tests of another at a zone level (rules 5.2 and 5.3). When no Ting is installed, a change in a shared zone
  visits every zone (rule 7.8).

[creator, answer]

## 3. Declarations

3.1 A test file declares its level in the file, with the line `codechi:test <level>` written in the language's
comment form. In Rust that is `// codechi:test zut`; in Python, `# codechi:test zut`. Jin reads the line through the
declaration library Ting owns (rule 7.1). The line goes on the first lines of the file, before any code; an attribute
such as `#![cfg(unix)]` is code. [design, r17, r44, r84, Bob]

3.2 A test's level comes only from its declaration. `jin.toml` holds no level setting for a test or a folder; it
holds the ordered `levels` list and the zones. [r17]

3.3 A file is a test file when the runner lists tests in it. Ting's guess from a file's path never makes one, and no
product file is renamed to satisfy a tool. [r31]

3.4 A test file is undeclared when the runner lists tests in it, it is not a product file (rule 3.8), and it carries
no declaration. What the runner's listing places in a file decides which it is, test by test:

- **A test written inside product code** leaves its file a product file that holds tests (rule 3.8). Under Cargo,
  that is a doc test, or a unit test of a library or binary whose file is not a test module of its own (rule 3.11).
- **Any other test** makes its file a test file: under Cargo, a unit test in a test module of its own, or a test of
  any other target, such as one under `tests/`; and every test pytest or Swift lists.
- **A file the listing places tests of both kinds in** is a test file.
- **A file the listing places no test in** is not a test file (rule 3.3).

`prove`, `init` (rule 9.13) and `tests-for` answer from the same listing by this one rule, so they never disagree
about which files are undeclared test files. [r31, answer]

3.5 An undeclared test file runs at every level, and Jin warns of it. It is never refused. Its tests are tests of
the lowest level its place allows on each tier of the tree:

- **In a zone:** of that zone at the lowest level, and of the repository node at the lowest level above the zones.
- **In no zone:** of the repository node at the lowest level above the zones (rule 2.4).

A level covers every level before it (rule 2.6). So a proof at any level that visits the file's zone or the
repository node selects its tests by section 6, as it selects any test there, and a stored result that holds answers
for them wherever they belong (rule 5.4). A result of such a test covers what a result at each of those levels covers
(rules 4.10 to 4.12), so it goes stale at whichever is soonest, and a read of another zone is never reported for it
(rule 4.10). When `levels` has no level above the zones, an undeclared test file in no zone has no level to run at:
it is named and left out. No receipt holds its tests, since the repository node has no level to hold them at and the
file is in no zone; each zone's receipt stands as its own tests make it. The output counts them as left out (rule
4.6).

Each run that selects such a file names it once, with the exact line to add. When the file holds `codechi:test` text
that was not read as a declaration, it says on which line that text is and that it must come before any code (rule
3.1). A test file Jin cannot read, its bytes or its name (rules 4.25 and 8.4), runs as an undeclared one, but is
named as unreadable, never given the line to add: Jin cannot tell whether it declares a level. Undeclared test files the change does not reach are counted in one line. All of this is feedback and never
changes the exit code (rule 13.2). Only files inside the scope (rule 6.1) are checked. [design, r18, r30, r84, Bob]

A listing Jin makes only to name test files that have no level to run at, which no proof at the asked level needs,
is part of that feedback. Whatever ends it (its limit, a missing tool or any other fault) is one finding that names
the root and why. It is never a tool fault and never the call's ending; the files it would have named are not named.
Rule 3.10's `left-out` is not such a fault: it comes from the file's declaration and still ends the call. A fault in
the tracer met in such a listing is not what ended it: it is named on its own line, with the reason the tracer gave,
as rule 11.5 names it for any program, beside the root's one finding. [answer]

3.6 A declared level that is not in `levels` is read as no declaration: the file runs at every level, as rule 3.5
says. Each run that selects it names the file, the word it declares and the listed words. It is never refused. [r36,
Bob]

3.7 A declared test file with no tests is a mistake. When a new or changed declared test file is in scope, its
listing succeeded, and the runner lists no test in it, `prove` warns and never refuses. It names the file and the usual
causes and their fixes: wire it into the build, make the collector match it, stop ignoring its tests, or remove the
declaration line if the file is a helper. This is not the same as a level that has no tests, which holds (rule 5.8).
A declared file that may hold a test Jin cannot place, one the runner lists under the file's test target, is never
refused as holding no tests (rule 7.5). Only the Swift runner tells such a file from the build (rule 7.6). [r45, r67,
r89]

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

3.10 A test that declares a zone level and lies in no zone runs as an undeclared test file in no zone does (rule
3.5), and Jin warns of it. It is never refused. Each run that selects it names the file and the two fixes: add its
path to a zone, or declare a higher level. When the change adds or changes such a file and the level asked cannot
run it, the call names it with the two fixes and never exits 0: it ends as the tool fault `left-out` (exit 4), as
rule 4.9 does. The test is not refused: it runs at the repository node as above. [r56, Bob, answer]

3.11 A test module in a file of its own is a test file, whatever the file is named; the runner knows it by what its
build compiled. A Rust `tests.rs` or `*_tests.rs` that product code mounts
with `mod` or `#[path]` holds only tests: it needs the declaration like any test file. Without one it runs at every
level, and `prove` names it with the exact line to add (rule 3.5). [r77, Bob]

3.12 Adding the declaration line is not a change to a test. A test file whose only difference from the base is its
`codechi:test` line is not a new or changed test file for selection (rule 6.4), so committing declarations selects
nothing. The check costs nothing when nothing changed: only test files that differ from the base are read, in one
batch. [r75, r83]

The line is no part of the code a result covers (rule 4.10), so a change only to it, added, changed or removed, never
makes a stored result of the file's tests stale. Where the file already belonged, that result holds as it did and
its receipt carries it (rule 4.7).

Removing the line is a change at each level the file newly belongs to, and none where it already did. At a new level
the test is picked, and a stored result that holds answers (rules 3.5 and 5.4), judged against the wider cover of its
new levels; where the store cannot judge that cover, the result does not hold. The store can judge it only for a
result made at that level, since each level covers something the others do not (rules 4.10 to 4.12): a ZUT's result
says nothing of another zone's interface, and one above the zones says nothing of its own zone's other files. So at a
level the file newly belongs to, a stored result holds only if it was made at that level, and the level it was made
at is the one its file declared at the result's code. Any other result does not hold there, and the test runs there
once. A kept placement answers from a listing
that is stale only in a test file's declaration line (added, changed or removed); the file's level is read from the
file now, and selection follows this rule. [answer]

## 4. Results, receipts and what makes them stale

4.1 A result is what one run of one test gave on the code it ran on: a pass, a failure or an error. Results of the
same code that disagree are a dispute. Each test has one identity, and each result has an id. [design]

Results of one code stored at the same time are all the newest. Where exactly one must be shown, such as the result
`tests-for` gives (rule 9.26), it is the one whose id sorts first as text, the same on every call. Which one is shown
never decides the answer: results of one code that disagree are a dispute whatever their times. [answer]

4.2 A receipt says: these tests of this node, at this level, passed on this code. It holds the hash of the code it
covers and the receipts below it that it relied on. [design]

4.3 A receipt is only ever a pass. An error, a dispute or a blocked child writes no receipt. [r24]

4.4 Receipts live in Jin's database, never in the tree. [design]

4.5 A receipt stores the hash of each file of its node, so the next run can name what changed without a base. It
also stores the hashes of the declared `outside` files its tests carry (rule 8.3). [r23]

4.6 A receipt says what it stands for: every test of its node at that level (complete), or only the tests that have
results (partial). A complete receipt means every listed test of the node at that level holds. An undeclared test
that has no level to run at (rule 3.5) belongs to no node at any level, so no receipt holds it, complete or partial;
the output says how many such tests were left out, and the exit code does not change. A test whose inputs a sparse
folder does not hold leaves its node with no receipt at all (rule 4.9). [r34, r74, r81, creator, Bob]

4.7 Tests the change does not reach keep their stored results. A node's receipt is written when every one of its
tests at that level that has a result holds, whether it ran now or earlier. The receipt is complete when every listed
test has a result and holds, and partial otherwise (rule 4.6). Whether a receipt is complete is judged when it is
written, from its tests alone: no run with `--full` is needed, and an earlier partial receipt does not keep it
partial. [r9, r34, r66, r74, answer]

4.8 A zone's receipt holds the hash of the zone's code, with the shared zones' code (rule 2.10), as git sees it
(index entries, with worktree edits), and the fact that every test of the zone at that level and below holds. When
that hash matches, nothing inside the zone is looked at, except a test a sparse folder left out (rule 4.9) and, with
`--include-ignored`, an ignored test with no stored pass that answers (rule 6.9).

- **A partial receipt.** When the hash matches and the receipt is partial, a test or test file the receipt does not
  hold is picked and runs where rule 6.4 would pick it were there no receipt for its node, its changed files taken
  against `--base` (rule 6.3): a partial receipt never hides what a call without it would pick. The tests it holds
  answer from their stored results. A test left
  out for a cause that still holds is left out again and named: a test a sparse folder leaves out as rule 4.9 says
  (no receipt for its node, the tool fault `left-out`), and an undeclared test with no level to run at as rule 3.5
  says (no receipt holds it, counted as left out).
- **The settings digest.** A receipt also keeps a digest of the `jin.toml` settings that decide what is listed or how
  a test runs: `levels`, the zones, each runner's kind and roots, `outside`, `caller_env` and `[feedback] per_case`;
  never `[limits]`, the other feedback keys, formatting or comments. A receipt whose digest differs from the settings
  now, or that has none, does not answer: the node is listed again and every listed test with no holding result is
  picked; results that hold still answer (rule 4.7). Only a call that listed and picked under the settings it read
  saves a receipt, with their digest. A receipt saved again without a digest keeps none; a refused save changes
  nothing.
- **A receipt that rests on a result no longer stored** does not answer: its zone is visited as one with no receipt
  (rules 6.3 and 9.27).
- **The commits it was written at.** A receipt records each commit it was written at; a save adds a commit and never
  replaces one. A receipt written before Jin recorded commits has none, and is never the receipt rule 6.3 compares
  against.

[r7, creator, answer]

4.9 A file left out of a sparse checkout is its git index entry, unchanged. It is never missing.

A read of a path, in this rule, is any of three: opening a file, looking whether a path is there and what it is (a
stat), and listing a folder. Each counts whether it succeeded or failed, and on any left-out path, whatever the call
expected to find there: trying to list a left-out file is a read of that file. In the sparse folder a read of a
left-out path fails, since nothing is on disk there, and it is still a read of that path. A left-out path is a
left-out file, or a left-out folder: a folder that holds files git tracks, every one of them left out. A path git
does not track is never left out, and neither is a folder that holds no file git tracks. So a read under the build
folder of a path that is not on disk and that git does not track stays no input (rule 11.8).

- **Ting calling a left-out file stale changes nothing.** When Ting names such a file as stale or pending, that never
  makes Ting not ready for the run (rule 7.7), and Jin never asks Ting to catch up for it. A count of pending files
  that does not name them still counts, because Jin cannot tell whether the folder holds them. This holds for every
  Ting answer that names stale or unindexed files (its status and its test listing): Jin, not Ting, judges which of
  them the folder leaves out.
- **A picked test whose inputs the folder does not hold is left out, and never proven by this call.** A test Jin
  would launch is left out when the folder does not hold its known inputs: its root or its own file is left out, or
  its stored result recorded a read of a left-out path. It is not run. `prove` and `--plan` name each such test once,
  in the text report and in `--json` alike, and say that this folder does not hold its inputs. It is not an error
  (rule 5.9), because it was never launched. Its node gets no receipt, and the call never exits 0: unless a stop
  outranks it (rule 9.1), it is the tool fault `left-out` (exit 4), naming each root or path the folder lacks, with
  the line `tool fault: left-out; slower path: prove in a folder that holds it: <names>` (the names at the end, so
  its reason has no spaces). That line is the call's last only when `left-out` is the first fault the call met; else
  it is named with the other faults, first met first, and the call ends on the first (rule 9.1). The tests whose inputs the folder holds still run. A full run (rule
  5.5) does the same. Such a test is never dropped as gone (rule 6.8): a folder that does not hold its file says
  nothing about whether the test is still there. A Cargo workspace is left out when the folder leaves out any of its
  member manifests: it is named once, with the missing member's path, and its picked tests are left out as above. It
  is not a runner fault.
- **A stored failure that holds still answers.** A picked test whose stored failure, error or dispute holds now
  answers from it before any launch (rule 4.18), whether or not the folder holds its inputs: its own file left out
  is its index entry, unchanged, so the failure holds. The call exits 1 and no receipt is written for its node (rule
  6.7). One that does not hold now is left out as above, and its line adds its last result, as
  `; last result: fail`. Its node gets no receipt (rule 6.7), and the call ends as above: exit 1 if another test
  fails, else the tool fault `left-out`.
- **A run that read a path the folder does not hold gives no result.** When Jin saw a run read a path the folder
  leaves out, the run says nothing about this code. No result from it is stored for any test it ran, failure or pass,
  so no failure stands against this code (rule 4.18). Each of those tests is left out in the same way: named, with the
  path it read, and counted as a test with no result. A folder that holds the path runs it fresh. A run Jin does not
  trace (rule 11.5) is not covered: Jin sees none of its reads. What Jin learned from such a run about what its tests
  are built from, such as a program a test started that the repository builds, is not a result and is kept. It only
  adds inputs, and more inputs can only make a result stale sooner (rule 11.8).
- **A receipt a full checkout wrote still answers.** A receipt written for the same code in a folder that held every
  input answers in the sparse folder (rule 4.8): nothing was left out of that proof.

[design, answer, creator, Bob]

4.10 A ZUT's result covers the test's own file, the files of its own zone that Ting says it reaches, and the files
of its own zone it was seen to read. A file it reaches or reads outside its zone is not covered and never makes it
stale. Jin reports it: `<test> is declared zut but reads <path> in zone <zone>`. A shared zone's files are covered as
its own zone's are, and never reported (rule 2.10). [r5, creator]

4.11 A ZIT's result covers the same, across its whole zone. [r6]

4.12 A test above the zones covers its own file and, for each zone it reaches, that zone's interface when Ting says
the reach goes through the interface. Until Ting can answer that, it covers the zone's whole code hash, and Jin says
so each time: `Ting cannot yet say whether <test> reaches <zone> through its interface`. [r8]

4.13 What a test is built from is not a read outside its zone. The sources of a unit that the test's own unit
declares as a dependency are compiled into it through that unit's interface. Only a file a test opens while it runs
can be reported as a read of another zone. What a test is built from and what it was seen to read are kept apart,
in the store and in every rule: build inputs decide what a result covers, and observed reads only add files the
test opened while it ran. What a test is built from is what the compiler read, and nothing else in the package: a
README or an unrelated file never makes a result stale. Under Cargo that includes what the build's own steps read in
the build folder, as rule 11.8 attributes it. [r57, r69, r79, creator]

Under Cargo a unit is also built from the `Cargo.toml` of each folder from its package up to the repository's top,
and every Cargo configuration file Cargo reads for the build (`.cargo/config.toml` and `.cargo/config` in the folder
Cargo is started in and in every folder above it, and in Cargo's home), where git tracks them: they decide how the
compiler is called. A manifest above the workspace top counts as well, up to the repository's top. `Cargo.lock` stays
a pinned version (rule 11.8). A Cargo file above the repository's top is an input only when it is declared `outside`
(rule 8.3); then it is recorded as any file of the chain is.

- **A result older than a kind of input.** A pass recorded before its runner recorded a kind of input is missing
  (rule 12.3): its test runs fresh. A failure, error or dispute recorded before then stays, and counts as having read
  every input of that kind, so a change to any of them reaches it. Under Cargo, a result that lacks the row of a
  `Cargo.toml` in its chain, or of a declared file of its chain, is such a result. A file of the chain is compared
  with the state the receipt records for it; where no receipt records it, its state when the result was recorded is
  not known, so it counts as changed (below), and the base is never taken in its place. A test that belongs to more
  than one node or level is compared at the receipt of each: the file counts as changed when any of them finds it
  changed or records nothing for it. A partial receipt written while the test had no result, as after a skip, never
  stood on it, so a later failure does not remove it (rule 4.19), and its record of the file is compared as any is.
- **An unknown counts as in.** A stored result Jin cannot place in or out of that chain counts as in it; a test with
  no stored result is not such a result (rule 6.7). Its pick reason is `Jin cannot tell whether its stored result read
  <file>, which changed`. [answer]

Where Jin does not know what the compiler read for a package a test is built from (no compiler trace for it and no
dependency file), every file under that package's folder stands in for what it read, in the repository or under a
declared `outside` folder alike. Only three things are passed over: its build output (`target`), git's own folder
(`.git`), and a package nested in its folder, which is a package of its own. Its `tests`, `benches` and `examples`
folders are not passed over: a package's build can read a file there, and an unknown read never counts as none.
The listing of each folder under it stands in too, since listing a folder is a read (rule 4.9): a file added under
the package's folder, or one gone from it, picks the test even when no file it held before changed, at any depth,
the package's own top folder included, outside the three things passed over. [answer]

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

4.23 A test the tool reports as skipped did not run, whatever made it skip: a skip mark, a condition, or the test
skipping itself, as a pytest test does when an input it needs is absent. A skip is not a result (rule 4.1): never a
pass, never a failure and never an error.

- **It is counted.** Each call says once how many of the tests it ran were skipped, and names them. A skip from a
  run that read a path the folder leaves out is not: that run says nothing about this code (rule 4.9), so its skip
  is not stored and replaces no pass, and the test is left out and named once with the path it read, as a test with
  no result.
- **It is a test with no result.** Its node's receipt is partial (rule 4.6). Where it has no other stored result, it
  is picked again only where a change reaches it (rule 6.7).
- **An earlier Jin's error for a skip no longer answers.** A stored error saved only because the test was skipped
  (`the runner did not run exactly one test: 1 skipped`) is not a result. The test is treated as never having run,
  and no `forget` is needed. Rule 4.18 does not apply to it. Under Cargo, a test marked `#[ignore]` that an earlier
  Jin ran without asking for ignored tests was reported ignored, so it was skipped. That covers an error stored from a
  run of that one test whose summary reads `0 passed; 0 failed; 1 ignored`, since that run could hold no other test.
  It also covers a file run's error whose own line for that test reads `ignored`. Under Swift, an earlier Jin stored
  a skipped test as an error saying `the test was skipped when run, so it proves nothing`, and that error is covered
  too. An error from a run whose output
  does not show the test itself was skipped stays an error. An error saved now is judged once, from the whole
  output, before any cut (rule 12.5): such an error is kept with the outcome skipped. A row an earlier Jin stored is
  judged from its kept output each time it is read, by the test's own name where a form names the test; an output
  that carries the cut marker stays an error (rule 12.5), since what showed the skip may be in the part cut. The row
  is never rewritten, and no call waits for a store to be brought up to date.
- **Each form counts only under its runner's kind.** Where this rule says Under Cargo or Under Swift, and for
  pytest's own summary forms, it means a runner whose kind (rule 2.8) is `cargo`, `swift` or `pytest`, never its
  name. The line `the runner did not run exactly one test: 1 skipped` is Jin's own, no runner's form, and counts under
  any kind. A stored error whose runner `jin.toml` no longer declares gets no runner's form, so only that line covers
  it (rule 15.6).
- **A skip replaces only the passes stored for the code it ran on.** A failure, error or dispute stored for that code
  stays. A run on other code never changes what is kept for this one.
  - **A skip stored at the same time as a pass on that code is newer, and replaces it.** Jin cannot tell which ran
    last, and it never claims a pass it cannot place before the skip. [answer]
  - **Skips stored at the same time are all the newest.** None outranks another, so no answer depends on the order
    the store happens to keep them in (rule 12.3). Where exactly one must be shown, such as the result `tests-for`
    gives (rule 9.26), it is the one whose id sorts first as text, the same on every call. [answer]
- **A test marked as expected to fail ran, so it is no skip.** It is judged as the tool judges it. Under pytest, an
  expected failure that fails (`xfail`) passes, and one that passes (`xpass`) passes unless the tool's strict mode
  makes it a failure, as pytest then reports it. A test marked expected to fail and not to run (pytest's
  `run=False`) did not run, so it is a skip.
  - **Under pytest, which phase reported the expected failure decides, never its message text.**
    - **Setup.** An expected failure reported in setup means the test's body never ran, so it is a skip. That is how
      pytest reports `run=False`, and a `pytest.xfail` called in a fixture's setup.
    - **Call.** One reported in the call phase is the test's expected failure.
    - **Teardown.** An error in teardown that pytest reports as expected under the mark is part of that same expected
      failure.
  - **Phases that agree give one verdict.** The test is counted once, never once per phase. A call reported as an
    expected failure plus a teardown pytest also reports so is one expected failure, which passes. It is not a run
    without a single verdict, and not an error.

[creator]

4.24 Beside each result Jin keeps one reason, where known. The reasons are `reported`, `exit <code>`,
`signal <name>`, `limit` and `unclear`.

- `reported` means the tool gave the test's result. `limit` means the test exceeded its own limit (rule 10.6).
  `unclear` means the tool gave no clear answer.
- An exit code or signal of a file run is kept only against tests that run left without a clear answer. It is never
  given to a test whose result the tool had already reported. A retry that gives a result supplies its own reason.
- The text report and `--json` give the same reason when a stored result answers as when it was made. In `--json`
  the field is `reason`. Where the reason was never recorded, its value is `null`.
- A skipped test has no result (rule 4.23): its reason is `null` in `--json` and the text gives it none. In the text
  a test that ran reads `ran <outcome> <seconds>s <test>`, with `unmeasured` in place of `<seconds>s` when its own
  time was not measured (rule 10.6), then `(<reason>)` when one was recorded; the run's why, for
  any outcome that has one, follows under it, one line per entry, each indented four spaces, bounded as the row's
  `why` in `--json` is (rule 9.6), before the output.

The reason changes no outcome. A stored reason Jin cannot read makes its record one Jin cannot read, so the record
is missing (rule 12.3), never shown as having no reason (`null`). A stored value that is none of the five reasons,
such as `signal` with no name, is one Jin cannot read. That is the only way a reason touches a result.
[Bob, answer]

4.25 A path Jin may not read is unreadable, never absent. A file whose bytes Jin may not read, or a path in a folder
Jin may not search, has a state of its own: unreadable. A permission problem is never a removal, and Jin never reports
it as one. A path that is a FIFO, a socket or a device is unreadable too, wherever Jin meets it (tracked, declared
`outside`, or reached through a link), and also where Jin only looks whether a path is there: Jin learns what kind
of path it is in a way that never waits, even when the path turns into such a kind while Jin looks, and never reads
one, since reading one can wait forever. A path that turns into such a kind, or out of it, has changed. Where Jin only
looks whether a path is there, the path is judged by its kind alone: a regular file whose bytes Jin may not read is
still a file there, since such a look reads no bytes. To a look, a special kind is unreadable, and so is a path whose
kind Jin cannot learn for any reason but the ones below that make it absent: a path in a folder Jin may not search, a
link loop, or any other error. A folder is a folder to a look and unreadable to a read, since it has no bytes. A read
that takes a folder's names, as listing it does, judges the folder by its names instead: it has changed when its
names differ, and a folder whose names Jin cannot read is unreadable to it. A look judges a folder by its kind alone,
whether or not its names can be read. So does an open of a folder that takes neither bytes nor names, as a process
opens a folder to work in it or to learn its state: it read nothing a folder holds but its kind, and only a listing
takes its names. A Windows device name a process opens (`NUL`, `CON`, `PRN`, `AUX`, `COM1` to
`COM9`, `LPT1` to `LPT9`, `CONIN$`, `CONOUT$`) names no path of the tree, whatever folder it is written under: the
system answers it from its own device names, as it answers `/dev/null` on Unix, so it is no read at all, never an
unreadable one. A path of the tree that is a device is unreadable, as above.

A path is absent only when the system says nothing can be there: the path is not found, a path above it is not a
folder, or the system refuses the name itself as one no path can have, such as Windows' invalid name (error 123),
told by the system's own error code. Every other error Jin meets reading a path makes it unreadable: a link loop, a
name too long for the system, which a path may have where the system allows longer names, an input or output error,
and any error not named here.

A link git tracks is its target text, as git keeps it (rule 4.8), whether or not anything is where it points: a link
that reaches nothing is neither absent nor unreadable, and never stops the call. What a test reads through it is a
read of its own, absent where nothing is there. A declared `outside` link is compared by what it reaches instead (rule
8.2).

A worktree whose top folder Jin cannot resolve to its real path is one Jin cannot read. Jin could not tell which
reads are the worktree's, and a read it cannot place would be dropped without a word. The call stops with the tool
fault `worktree-unresolved` (rule 13.1). A verb meets this only at first need, where it sets up the rows source and
before any test launches (rule 15.2), so a verb that never matches reads never meets it.

- **It is never the same between calls.** Jin cannot show that what it cannot read is unchanged, so an unreadable
  state never compares the same, not even to an earlier unreadable state. A result, a receipt or a listing that
  depends on such a path does not hold at the next call. Its tests run fresh where they are picked (rule 12.3), and a
  test whose failure, error or dispute depends on it is picked (rule 6.7).
- **While a run runs, it is no change.** A path that stays unreadable from the start of a run to its end is not a file
  that changed while the run ran (rule 12.2), so the run is kept: a failure stands (rule 4.21), and a pass is saved but
  holds at no later call, as above. A path that becomes readable or unreadable during the run has changed.
- **It is never a fault, and is said once.** Each call names each unreadable path it meets once, with the tests that
  depend on it, as below, and such a path never makes a call exit 1 or 4. The `jin.toml` every verb reads is not such
  a path: one Jin cannot read is the tool fault `bad-config` (rule 2.8).

How Jin names an unreadable path:

- **The paths a call meets.** A call meets a path when it reads the path, or asks what it is, for its own work, and
  finds it unreadable. It names no path it never reads: `init` reads only test files (rule 3.4), so it names no
  product file, while `tests-for`, asked about that file, names it. A test file is met in one of two ways: Jin's own
  read of it (rule 3.5), or a runner that could not collect it when Jin's look then finds it unreadable (rule 11.6).
  One root can hold such files beside files the runner could not collect that Jin can read: only the unreadable ones
  are named here, and the readable ones are named as rule 11.6 says.
- **One line per path, in one of three kinds.** A test file only Jin's own read met says Jin cannot tell whether it
  declares a level, and that its tests run as undeclared tests (rule 3.5). A test file the runner could not collect
  says its tests are unknown and none of them run. A product file says Jin cannot tell whether it changed. A test file
  met both ways is named once, on the second kind's line. Every line ends the same way:
  `; no test Jin knows depends on it.` when no test does, else `; the tests that depend on it: <tests>.`, the tests
  sorted and joined by `, `.
- **The tests that depend on it.** For a test file, the tests it holds, through a file or a folder placement, and,
  where the call has the store open, the tests recorded as reading it. For a product file, the tests recorded as
  reading it. Two verbs that name the same path name the same tests.
- **Where it is named.** On the line of the node that holds the path: its zone, else the repository node; a declared
  `outside` path on the repository node. A path whose node prints no line in the call is named among the call's own
  lines, never dropped. [answer]

## 5. The procedure

5.1 One procedure runs at every level:

1. If this node's receipt matches the current hashes, trust it. Look no deeper.
2. If not, go down one level and do the same for each child.
3. If a child fails, this node is blocked. Report it and stop.
4. When every child holds, run this node's own tests that the change reaches, and write the receipt.

[design]

5.2 Jin run at a level covers that level and everything below it, inside the zones the change touches (rule 6.2),
or the one zone named by `--zone` (with, for a shared zone, the zones its change touches, rule 2.10). The current
folder never chooses a zone. It never looks above. [design, r66, creator]

So a `--zone` call at a level that the repository node holds tests at, above the zones, does not reach those tests.
It says so once: how many tests at the level asked sit above the zone, and that the same command without `--zone`
reaches them. They are outside the call's scope, not left out: the receipt for the zone is whole (rule 4.6), and the
exit code does not change. [answer]

5.3 When a change reaches the zone's public interface, Jin says so and stops there. The level above acts on it.
This is information and never changes the exit code. A change in a shared zone also reaches the tests of the zones
that use it (rule 2.10). A wide run cannot tell where a change reaches, so it says nothing of the kind (rule 7.8).
[design, r66, creator, Bob]

5.4 Jin never reruns a test whose stored result holds, pass or fail, and has no option that forces it. [design,
r66]

5.5 A full run is this procedure started at the repository node over every zone, asked for by a person with
`cjin prove --level <word> --full --because "<reason>"`. In a full run a test with no stored result does run. No rule
and nothing in Jin starts one. A wide run (rule 7.8) is not a full run: it stays inside the zones the change touches,
and a stored result that holds on its wider cover is never run again (rule 5.4).

A full run is said as a full run with its `--because` reason. The size line (rule 9.3) says it. A full run that ends
before its size line was said, on whatever ending, a tool fault included, says it once as a finding, `full run:
<because>`, in the text and in `--json` alike (rule 13.2). A Ting that was not ready is said once as feedback
(rule 13.2) and changes nothing. A store that cannot be used is not feedback: a full run whose results cannot be kept
is not proven, and ends as rule 7.8 says for any proof. A store that cannot be used before the first launch launches
nothing (`store not ready, nothing run`). One that fails later launches no further test, and the call ends as
`store-not-ready` unless a failure already found exits 1; which line names it, `nothing run` or `results not kept`,
turns on what finished that a save would keep (rule 7.8). [design, r28, answer, Bob]

5.6 `--full --zone <name>` is allowed: a person may ask for everything in one zone. [r37]

5.7 A full run trusts only a complete receipt (rule 4.6). [r34]

5.8 A level with no tests holds, and the output says so. It never holds while a changed file in it (rule 6.3) is
covered by no runner: that file is named, and the call is a tool fault (rule 11.9). [r34, creator, Bob]

5.9 A selected test for which the runner gives no result is an error, never a pass. [r34]

5.10 A test file run that gives no clear result is retried one test at a time. That runs the same tests, not more.

A test run alone by its name is judged by the run Jin started: its exit code, and its own report of the test it was
asked for. A test may start its own test program again, for a helper, and that run's lines then appear inside its
output, naming other tests and giving their results. Those lines are the test's own output. They never make its result
an error, and they never count as tests this run was given. Only a run that reports nothing of the test it was asked
for gives no result for it (rule 5.9).

- **Lines that cannot be told apart from a helper's.** A run whose lines carry a status of the other kind beside the
  one a test's line joined, or whose counts do not match the `running N tests` it announced, gives no clear result.
  In a file run its tests are retried one at a time. Run alone, the test is judged by its exit code and its run's own
  summary, and is an error only when those disagree or the summary is missing (rule 5.9).
- **Under Cargo's test harness,** a test failed only when the run exits 101 and its summary says so. Any other
  non-zero exit, or exit 101 with a summary that says no test failed, is no clear result. Each runner keeps its own
  failure code. A target with `harness = false` is listed with `--list --format terse`: output that is not a terse
  list is uncollected and its tests never run (rule 11.6), and a terse list is judged as the harness is, never a pass
  without its own exit 0.
- **Under pytest,** a pass the plugin reports stands only when the process's exit agrees, or is explained by other
  tests' reports in the same process. An exit that is not 0 and that nothing explains, or a signal Jin did not send,
  makes every pass of that process no clear result, with the cause in each row's why; those tests are retried alone,
  and a clean pass run alone stands with its own reason. A signal Jin sent is Jin's own stop (rule 10.10): whole
  reports before it stand.
- **A run Jin stopped at a limit.** A failure the run had already reported clearly for a test is that test's result.
  Clearly means its own test line, with no status of the other kind in that test's region: from its test line to the
  next test line, a bare `ok` included. The tests it had not finished are judged as rule 10.6 says, and a report that
  is not clear is retried alone.

[r14, creator, answer]

## 6. Selection and scope

6.1 Scope comes first. A run at level L considers only the tests that belong to a zone the change touches, at levels
up to L, and the repository node's tests when L is above the zones. Whatever Ting reaches outside that is ignored:
not run, not refused, not read. Declaration checks, receipt reads and outside-file hashes happen only inside the
scope. Outside the scope Jin still reads the declaration of each changed test file that lies in no zone, so rule 3.10
can name one the asked level cannot run. With the repository node in scope, the declaration of every test file the
runners list is inside the scope, in a zone the change does not touch as well, even when that zone's receipt answers
(rule 4.8): a file that declares no level, or a level above the zones, holds tests of the repository node (rule 3.5),
and only its declaration tells. So section 6 picks there what it picks for the repository node: what Ting reaches,
and a stored failure, error or dispute (rule 6.7). It reads nothing else there. [r30, answer]

6.2 Only zones the change touches are visited: each zone holding a changed file, each zone holding a test whose
declared `outside` file (rule 8.3) or named `caller_env` value (rule 8.6) changed, and each zone holding a test that
Ting reaches from a changed file of a shared zone (rule 2.10). Each zone visited for an `outside` file or a variable
alone is named first in the report, with the file or the variable's name, never its value. A zone holding a file that
differs from `--base` is visited too; where its receipt matches its code, the receipt answers it (rule 4.8), nothing
inside it is read and nothing runs. A zone the change does not touch is not looked at, receipt or not. When no Ting
is installed, rule 7.8 says which zones the change touches. [r22, creator, Bob, answer]

6.3 The changed files of a zone are, against its receipt, the files whose hash differs from the hash the receipt
stored for them, and every file the receipt stores no hash for. Its receipt is the newest receipt of that zone
written at `HEAD` or at a commit `HEAD` descends from; a receipt that records no commit is never it. With no such
receipt, they are the files that differ from `--base`. A receipt whose code is this folder's code still answers (rule
4.8). [r20, answer]

6.4 The tests to run in a node at a level are: the tests of that node and level that Ting reaches from the changed
files; those whose earlier recorded reads include a changed file; the test files that are themselves new or
changed; and those whose recorded build inputs include a changed declared `outside` file (rule 8.5), or a file that
is gone, which Ting cannot reach. A test file whose only change is its declaration line is not new or changed (rule
3.12). A product file that holds tests (rule 3.8) is a test file for the third pick: a changed one is picked unless a
listing that answers for this code, a kept one that still matches (rule 11.6), places no test in it, and on a first
run it is picked. Nothing else runs.
When no Ting is installed, rule 7.8 says which tests run in its place.

A test's recorded reads are the files it was seen to open while it ran (rule 4.13), less its own file, even where its
run was seen to open that file. Its result covers its own file anyway (rule 4.10), and a change to that file selects
the test as the third pick above does. So a test whose only recorded read is its own file has no recorded reads
(rules 6.6 and 6.9).

[r20, r75, Bob, answer]

6.5 Every test of a test file Ting reaches is selected. A test selected only by its recorded reads is run by its own
id, and the other tests of its file are left alone. [r33]

6.6 When Ting reaches a test file only through edges it marks uncertain, a test of that file whose stored result is
a pass, and whose recorded reads do not include the changed file, is not selected. A test with no recorded reads is
selected. A reach Ting is sure of always selects. [r39, r43]

6.7 No result is not a reason to run. A test with no stored result that the change does not reach is left alone:
the code shipped under the earlier tests, and that state is trusted. The full run is the one exception (rule 5.5).
[r21, r28]

This spares only a test with no stored result Jin knows of. It never spares a test whose newest stored result is,
or may be, a failure, error or dispute that Jin cannot show answers now:

- a newest record Jin cannot read or use (rule 12.3);
- a newest failure, error or dispute that does not hold now, whatever stopped it holding: its code changed, a path
  it depends on is unreadable (rule 4.25), or the check of stored results reached its deadline before it (rule
  10.13). A new compiler or test tool never stops it holding (rule 4.16): it answers as it stands.

A test whose newest result `forget` cleared is run by the next `prove` at its level that includes it, whether or not a
receipt lists it (rule 9.27).

Such a test is picked wherever its node is in scope (rule 6.1), whether or not the change reaches it, and its run
replaces what was stored. Until it has a result Jin can read and that holds, no receipt is written for its node (rule
4.7). So a failure stops answering only when a run of its test replaces it, or `forget` clears it (rule 9.27). Its
node is the one whose files the listing that answers for this code places it in now, never the one its stored result
was recorded under: a test that listing places only in files another node owns at the asked level is not picked
here, and this node's receipt does not wait on it. A test in an undeclared test file belongs to the nodes and levels
rule 3.5 gives that file, and to no other zone. A test no such listing places stays with the node its stored result
names. [answer]

6.8 A test picked by its own id (rules 6.5 and 6.6) may be gone: no listing names it now, though its file is there,
changed or not. Its id was made when the tests were collected (a generated parameter), or the test was removed. A run
of its file in which the tool collects no test for it, with nothing skipped (pytest's `no tests ran`), says the same
as a listing that does not name it. Such an id is dropped from the picks, nothing is stored for it, and it is never
carried into a new receipt: a receipt says which tests passed on this code (rule 4.2), and this code has no such
test. In its place Jin picks the tests of its file that the listing names
now and that have no stored result of any kind: they are what stands for it. A test with a stored result, even one
that no longer answers, is not picked in its place. When there are none, nothing runs in its place. For a test Jin
could not place, its file is its test target (rule 7.5). This is never a refusal and never asks for a full run. The
output names each id dropped and the tests picked in its place. A test picked for its stored failure, error or
dispute is judged by that result instead (rule 4.18). [answer]

A picked id whose test file is not in this folder is not such a gone test, and no stored result judges it. Its file
may never have been here (another folder that shares the store recorded it), or it may have been deleted here. Either
way the folder holds no code for that test, and a stored failure, error or dispute answers only for the same code
(rule 4.18). The id is dropped, nothing is stored for it, nothing is picked in its place, and the output names it
once with its missing file. Deleting a test removes it. Such an id is looked for only where the change names its
file gone: a changed file of a node in scope (rule 6.3). A file deleted before what now answers for its node is no
changed file, so a stored result of its tests is not looked at and not named. A test whose own file is still there
but whose source is gone is different: its build fails, and rule 11.6 names it. [answer]

A run that cannot find its own test file, though the file was picked, is neither: Jin drops such an id before any
run, so the file went during the call or the run was pointed wrong. Its tests stay pending, nothing is stored, and the
call ends as the tool fault `test-file-missing` (exit 4) naming the file, unless a found failure exits 1 first.
[answer]

6.9 A test that its tool lists but runs only when asked is ignored: under Cargo, a test marked `#[ignore]`. The other
runners list no such tests.

- **Unasked, it never runs.** A run without `--include-ignored` never picks, runs or waits for an ignored test. It
  says once how many there are, and names the option that runs them. A receipt never counts one: a node's receipt is
  complete without its ignored tests (rule 4.6), and no receipt stands on one (rule 4.19).
- **Asked for, it is picked like any test.** With `prove --include-ignored`, the ignored tests inside the scope (rule
  6.1) are picked by the rules of this section, at the level their file declares (rule 3.2). An ignored test with no
  stored result is picked as well: no earlier run vouches for the code under it, so rule 6.7 does not spare it. One
  ignored test is run on demand with `--include-ignored` and `--zone` naming its zone, at its level. It runs when it
  has no stored result, or when the change reaches it. `--plan --include-ignored` says the same.
- **A receipt does not spare it either.** No receipt counts an ignored test, so a receipt that matches says nothing
  about one. With the option, a receipt answers for its node (rule 5.1, step 1) only when every ignored test in scope
  that the node covers has a stored pass that still answers. Otherwise the node is looked into. An ignored test with no
  result that answers is picked. One whose stored error or dispute answers is judged by it (rule 4.18). The node's
  other tests are picked as rule 6.4 says, which is none when the receipt matches.
- **Its result.** It is stored as any test's is, and answers later runs that include ignored tests. A pass holds until
  the change reaches the test (rule 5.4). A failure is stored as its error, with the test's output. An ignored test
  usually reaches something outside the code, such as a live service, and Jin cannot tell a failure there from a
  failure of the code. So a run that cannot reach its live service records an error: never a pass, and never a
  failure of the code. Once the service is back, `forget` clears the error (rule 9.27), and the next run that
  includes ignored tests runs the test again. The exit is that of any error, and the time limit of rule 10.6 applies
  as to any test.
- **A change seen without the option still counts.** When a run without the option sees a change that would pick an
  ignored test in a run with it, the test is not run, and its stored result no longer answers from then on: Jin
  clears every result stored for the test, under every key and whatever its outcome, a pass included, and every
  record of the test it cannot read (rule 12.3), since no result of the test is left for one to make missing. This is not
  `forget` (rule 9.27): it judges no answer and does not ask which keys hold. Clearing a result that would not have
  answered costs only a rerun. That is
  every pick of rules 6.4 to 6.6. A reach Ting is sure of always counts, as do recorded reads that include a changed
  file and a changed test file. A reach only through edges Ting marks uncertain counts unless rule 6.6 spares the
  test: a stored pass that has recorded reads, none of them the changed file, keeps answering, as it would for any
  test.
  Otherwise a receipt written on the changed code would match, and the next run with the option would trust a result
  recorded before the change. `--plan` marks nothing (rule 9.5).

[answer]

## 7. What Jin asks Ting

7.1 Jin sits above Ting. It asks Ting what a change reaches (blast radius), and whether code reaches another zone
through its interface or around it. Ting's answers only make a run smaller. When Ting is not ready, a proof waits for
it, then stops (rules 7.7 and 7.8). Jin reads a test file's `codechi:test` line, and finds where a listed test is
declared, through the declaration library: a small library that Ting owns and Jin links, shared by both for that
reading. Ting ships no such library yet, so the `codechi:test` line is read by Jin's own one reader until it does, and
where a listed test is declared is asked of Ting; nothing else in Jin reads that line. Beyond that line and those names, Jin parses no source code, and it builds and
keeps no graph or index of its own. [design, Bob, creator, answer]

7.2 Declarations are read through the declaration library (rule 7.1), never through Ting's index, so Ting's state
never changes which files declare which level. This rule is about the level a file declares, its `codechi:test`
line. Where a listed test is declared (rule 7.5) is asked of Ting until the declaration library ships, and a placement
answer Ting cuts short is handled as rule 7.7 says. [r17, Bob, answer]

7.3 Where code goes through the interface, the level above trusts the zone's receipt and reruns only when the
interface changes. Where code goes around the interface, the receipt is not trusted for that connection: the test
above reruns, and Jin says why each time. When no Ting is installed, nothing says which way code goes, so no zone's
receipt answers for the test above: it is judged as where code goes around, without a line for each connection (rule
7.8). [design, Bob, creator]

7.4 What a test was seen to read on earlier runs adds to Ting's answer (a data file, for example). It never replaces
it, and it is never the boundary of what a folder is responsible for. [design]

7.5 When the test tool's listing gives no file for a test, Jin asks the declaration library where that test is
declared (rule 7.1). A runner never reads source code to find it. A listed test Jin cannot place does not stop the
listing. It belongs to its test target as a whole: it is selected when any file the target is built from changes. Its
level is the lowest level a declared test file of that target holds, so it runs in every call at that level or above
(rule 6.1) and is never left out: when Jin cannot tell where a test is, it runs the test rather than skip it (section
1, What makes a good test). A target that holds no declared test file gives it the level rule 3.5 gives an undeclared
test file, at every place rule 3.5 gives one, whatever the target's kind: a Cargo library or binary target is no
exception, since a test Jin cannot place is not known to be written inside product code (rule 3.8). So in the one
case 3.5 names (in no zone, with no level above the zones) it has no level to run at and is named and left out, as
there. `prove` says once per run how many tests it could not place, and names them, so that a
test Jin cannot trace to a file is seen and its design reviewed; `init --undeclared` names them by target (rule
9.21). Those are the tests the run listed inside its scope (rule 6.1): a run never lists a root outside it to find
them. A test in no run's scope, as one in no zone when `levels` has no level above the zones, is named by `init
--undeclared`, and by rule 3.10 when its file changes. [answer]

Where a rule speaks of a test's own file (rules 4.10 and 6.4), such a test's own file is every file its target is
built from. Its result covers them, and a change to any of them selects it, as above. A file it was seen to read that
its target is not built from, such as a fixture, stays a recorded read. [r58, r81, Bob, answer]

Under SwiftPM a test target's folder is the path SwiftPM reports for it (`swift package describe`), which is
`Tests/<target>` only by default; Jin never takes a folder for a target by its name, as it never looks for a Cargo
workspace itself (rule 11.7). A file belongs to the target, and folds to it, only when it lies under that folder.
[answer]

7.6 When the build tells which one file such a test is built from, the test belongs to that file: it takes that
file's node and its declared level, and is listed, selected and run as a test of that file. This holds for Swift
only. For a Swift test that file is the one source of its target in which the declaration library finds the test's
name declared, or the target's only source. Under the other runners such a test stays a test of its target as a whole
(rule 7.5). [r89, Bob]

Jin asks the declaration library where the names are declared once per listing, in one batch with the listing's other
questions (rule 7.9), and keeps the answer with the listing as each test's file. Wherever that listing answers, as
rule 11.6 lets it answer (`prove` and `--plan` use a current listing; only `tests-for` keeps a placement past a
change, rule 9.26), the
test is placed from it, `--plan` included; nothing asks again later. A target with only one source needs no answer:
its tests belong to that source, as above, whether the library answered or not. Where a target has more than one
source and the listing has no answer for a test (the library could not answer, or found the name in no source, or more
than one), and where no kept listing answers, the test stays a test of its target as a whole (rule 7.5). That only makes its cover wider: it is never a fault, and it
never stops the listing. [answer]

7.7 `prove`, with or without `--plan`, asks Ting once, at the start, whether its index of this folder is ready
(`ccting status`), waiting at most 10 seconds for the answer. Jin checks Ting's version before it reads any state: a
Ting too old for Jin is Ting not ready at once, whatever state it reports.

- **Catching up.** When Ting says files are pending or stale, that it has changes pending, or that files need
  reindexing, `prove` asks it once to catch up for the checkout it runs in (`ccting sync <checkout>`), then asks again
  until it is ready. Asking again is part of the one wait, by `ccting status` or `ccting checkpoint`, whichever the
  question reads. When Ting says a full reindex is recommended, `prove` asks it to rebuild its index of the checkout
  in full (`ccting index`), and that index takes the place of any further catching up: a sync already started stands,
  so one wait holds at most one sync, then one index. An answer that is also not yet for another reason (below), such
  as a part named in `notReadInTime` or a state value Jin does not know, still gets the catching up it calls for.
  Each part that calls for it is read on its own: files needing reindexing read above zero get the sync though a
  recommended reindex is late, and a recommended reindex read as such gets the index though the file count is late.
  No catching up is asked while Ting shows work in flight (shown as below, under Idle): that answer is not yet, and
  the catching up goes at the first answer that calls for it with nothing shown in flight. Only work Ting shows holds
  it back; a late part or a state value Jin does not know shows nothing, so neither does.
  Still recommended after the index is Ting not ready. Why: that flag
  covers a framework gained or an older extraction, after which Ting can miss edges into files it has not read again,
  so its reach can come back narrower.
- **A later question that needs catching up.** A call holds at most one sync, then one index, as above. A later
  question of the run may use whichever of the two the call has not used yet, then is asked again, inside the same
  one wait. One that says files are stale or pending gets the sync, if the call has made neither a sync nor an index:
  after an index no sync is made, since the index took the place of any further catching up. One that says a full reindex is
  recommended gets the index, if none was made, even after a sync. Otherwise that answer is Ting not ready (below).
- **Not yet.** While Ting is still building or queued, has changes pending or files needing reindexing, says it did
  not read a part in time, or cannot yet tell, `prove` asks again. Each is not yet: never a stop on the first answer,
  and never idle.
- **Ting's layer states.** `built` is ready. `queued` and `running` are not yet. `partial` is not yet while anything
  is in flight, else Ting not ready at once; an answer that names a part in `notReadInTime` cannot say nothing is in
  flight, so `partial` in it is not yet. `failed` is Ting not ready, with Ting's message as the reason. A state
  Jin does not know is not yet, and never ready.
- **Idle.** When Ting says it is idle and its index is still incomplete, the question is answered at once as Ting not
  ready: nothing in flight will change it. Where this call asked Ting to catch up, idle counts only once Ting has shown
  that work in flight, or after 5 seconds. Shown means an answer of Ting's that names the work building, queued or
  running, in a state Jin knows for that part. Pending changes, a recommended reindex, a state value Jin does not know
  (the index's, a layer's or a sync's, such as a sync said to be `building`), a status Jin could not read, read late,
  read in part or read only as plain text, and an answer that Ting did not read in time or cannot yet tell, show
  nothing: each is still not yet.
  The 5 seconds run from the call's latest sync or index ask, never from a wait that began before it.
  The same holds for the index or a layer `failed`, or `partial` with nothing in flight, and for an index Ting says is
  incomplete: an answer that also calls for catching up (above) gets it first, even when its sync's state is one Jin does not know, and the
  state then counts as idle does here.
- **One wait.** All of this is the one Ting wait of rule 7.8: at most 300 seconds, never past `--within`. A wait the
  bound cuts strictly before its own end is a stop at the bound (rule 10.3), not Ting not ready; when the bound and
  the wait end at the same moment, it is Ting not ready. The bound cutting the wait says so in one line before the
  bound line, `the --within bound passed while Jin waited for Ting to be ready for <folder>; the wait was stopped;
  Ting last said <state>.`, where `<state>` is what kept Jin waiting in the last answer it judged not ready for that
  folder, as Ting gave it: each field that held the wait with its value, by its dotted path, such as `index.state
  indexing` or `pendingChanges.modified 12` (one for each count above zero), and a part with no field Jin judges by
  named whole as Ting gave it, such as `completeness {}`; in the order the Not yet bullet above names them (the
  index's and layers' states, its completeness and build included, then changes pending, then files needing
  reindexing and a recommended reindex, then parts not read in time). Within the states the order is: jobs in flight,
  `indexJob`, `rebuildInProgress`, `index.state indexing`, the `layerBuild` and `indexSync` states, then the index's
  state and completeness; a list Ting gives in order, such as its layers, keeps that order. A partial layer in an
  answer that names a part in `notReadInTime` held the wait as much as that part did, and both are named. Each part
  is written on one line: a line break in a value as `\n`, a carriage return as `\r`, a tab as `\t` and a backslash
  as two backslashes, never cut or left out. Never a part Jin does not judge readiness by, such as a queue place; or
  `no state` when Ting gave no answer,
  and the call ends as rule 10.5 says for any bound: with nothing saved, which is the usual case since every
  question the run needs from Ting comes before the first launch (rule 7.8), as the tool fault `no-progress` (exit
  4), never exit 5; only a call that saved something first, such as a root's whole listing, exits 5.
  Jin told to stop during the wait ends it only when told strictly before both the bound and the wait's own end; a
  stop at the same moment as either counts as after it (rule 10.5). So when the stop, the bound and the wait's end
  fall at one moment, the wait answers for itself: Ting not ready, the tool fault met first, which outranks the stop
  (rule 9.1), and the line that says Jin was told to stop is named before the last line. [answer]

Ting is not ready for this run when, after that wait:

- it does not answer within the 10 seconds, or is too old;
- it says its index of this folder is missing, incomplete, stale, still building or queued, or still recommends a
  full reindex. An answer for another folder, such as the nearest folder above this one that Ting has indexed, is no
  index of this folder: it is missing, so Jin asks Ting to catch up for nothing and lists nothing from it. An answer
  that says an index is there but names no folder leaves out a part Jin reads (below). Ting building the index of this
  same folder is still building, which is not yet;
- its answer leaves out a part Jin reads to judge readiness, such as which files need reindexing, or says it did not
  read that part in time, or gives a state or form Jin does not know. A part Jin does not read is never a reason. A
  part Ting gives another documented way, such as its exit code saying the index is fresh, is not left out. Ting
  names what it did not read in time (`notReadInTime`), and leaves out a list that has nothing in it, such as
  `staleFiles` or `uncertainTests`. A list absent from its answer and not named there is empty, never left out. A name
  there names a part when it is the part's own name, its whole dotted path, or a part above it, ending at a whole
  name: `index` names `index.state` and everything under `index`, never `indexSync`; a part named there names only
  itself, never the part above it. A part named through a part above it is named, as below. A part
  that changes which tests are picked, such as `testLevels` or `uncertainTests`, named there makes Ting not ready.
  In the readiness answer (`ccting status`) these differ within the one wait: a part left out and not named in
  `notReadInTime`, or a form Jin does not know, is Ting not ready at once, since asking again will not change it; a
  part named in `notReadInTime`, and a state value Jin does not know (above), are not yet, and make Ting not ready
  only when the wait ends on them. A state that is not text, the index's, a layer's or a sync's (`indexSync`, whose
  queued or running state is not yet), and a queue place that is not a whole number, wherever Ting gives one, are
  forms Jin does not know; a queue place Ting leaves out is no reason, since Jin does not judge readiness by it. A
  part Ting gives as `null` is absent, read as above: a list given as `null` is empty, a layer or sync given as
  `null` is no layer or sync, and a layer or sync given with no state, or with its state `null`, leaves its state
  out. Ting saying the index it answers from belongs to another worktree
  (`worktreeMismatch`) is an answer for another folder (above) only when it gives that part as an object; `null` or
  absent says no such thing;
- it counts files needing reindexing above zero. That is Ting saying its index is stale, whatever else it recommends,
  unless it names each such file and each is one a sparse folder leaves out (below);
- a later question of the run fails, says one of those things (after any catching up the call may still give it, above),
  answers in plain text where Jin asked for JSON, or gets no answer within 60 seconds;
- a later answer Ting cuts short cannot be made whole, except a placement question's (below). Jin asks it again,
  split by folder (each child folder asked on its own), once and one level deep, in Jin's Ting adapter, where Ting
  can ask that question of one folder; a question Ting cannot ask of one folder is not split, and its first cut
  answer is final. What still comes back cut short from that split is
  final, and nothing asks it again, nor splits it further; one still cut short for a single file, or not whole within the later questions'
  60 seconds, makes Ting not ready. The split goes on past a part it cannot split, within the same 60 seconds, so the
  call names each unreadable path once (rule 4.25); a part the window did not reach is not named, and the call says
  its list may be partial. An unreadable part leaves the answer not whole: it is never read as a part with nothing in
  it (rule 4.25), so for a question that picks tests it makes Ting not ready, and for a placement question each name
  it may hold is cut short and unplaced (below). A name Jin cannot read (rule 8.4), and so cannot put to Ting, leaves
  the answer it belongs to not whole in the same way: it is never left out of a question as if it were not there. A path whose name is not valid UTF-8 is named with the invalid bytes
  escaped, as rule 8.4 shows such a name, so two such paths are never shown alike;
- Ting says it has nothing indexed under the folder Jin asked about. That names the folder, and it is never read as a
  folder with no tests. It holds for every later question Jin asks Ting (declared, mentioned, reach, dependents, the
  test listing), not only the first. A folder a sparse checkout leaves out (rule 4.9) is not this: see below.

Then the call stops, `Ting not ready, nothing run` (rule 7.8), the tool fault `ting-not-ready` (exit 4). When the
listing failed first, its own answer decides how the call ends (rule 9.1), and Ting not ready is still named: a
failing test or build exits 1, and the call ends on that stop's line with Ting not ready named before it; otherwise
the listing's fault, met first, ends the call (exit 4), on its line, with the bound named if it passed.
It is never the tool fault `internal`. A proof never waits on Ting past these bounds.

- **No Ting installed.** When `ccting` is not installed at all (Jin finds no program to start), `prove` runs as Jin
  runs without Ting: the wide run of rule 7.8, said as `full set, Ting not installed`, so `ccjin` stays useful alone.
  Every installed Ting that is not ready (too old, no index, stale, slow, failing, or nothing indexed under the folder)
  stops the call as above.
- **A file a sparse folder leaves out** never makes Ting not ready: Ting naming it stale or pending is passed over
  (rule 4.9), and `prove` never asks Ting to catch up for one. Some of Ting's answers leave stale or pending files unnamed, and those do make Ting not ready, because
  Jin cannot tell whether the folder holds them: a count of such files that names none, a count larger than the files
  it names, or a list cut short (`+N more`). This holds for `init` as for `prove`: `init` neither asks Ting to catch up for a left-out
  file nor waits on one. The same holds for a folder the sparse checkout leaves out (rule 4.9): Ting saying it has
  nothing indexed under it is passed over, never Ting not ready and never read as a folder with no tests; its tests
  are left out as rule 4.9 says.
- **A placement question cut short** (where a test is declared, rule 7.5) is the one later answer whose cut never
  makes Ting not ready. Its answer is judged name by name: each name is placed, or cut short and unplaced. Jin asks
  every placement question with `ccting grep`, which takes a folder, so a cut answer is asked again split as above,
  once, in Jin's Ting adapter, a single name as any other. A name in a batch the 60 seconds never reached is cut
  short: it is not asked again. A name whose answer is still cut short is never placed from what came back: its
  tests are tests Jin cannot place, and run as rule 7.5 says. A placement left undone only widens what a change
  reruns, while a cut-short answer to a question that picks tests could narrow it; only the second makes Ting not
  ready.
- **Any other note from Ting** is printed as Ting gave it, and the run goes on. A test Ting marks uncertain runs
  unless rule 6.6 spares it.
- **Other verbs.** `proven`, `tests-for`, `new-test`, `forget` and `show` ask Ting nothing. `init` is not a proof: it
  drafts from what Ting measures (rules 9.10 to 9.15) and has nothing wider to fall back on. It asks Ting whether its
  index is current. When Ting says files are pending, `init` asks it to catch up (`ccting sync`) and asks again, for
  up to 30 seconds; when Ting says a full reindex is recommended, `init` runs a full `ccting index` once, inside the
  same wait, in place of any further sync, so its wait too holds at most one sync, then one index. When Ting is still building, queued or behind after that, or gave no answer within the 30
  seconds, `init` ends as the tool fault `ting-not-ready`, naming the folder and Ting's reason, and writes nothing
  (rule 9.19). When Ting cannot answer at all (not installed, no index, too old), `init` ends as the tool fault
  `no-ting`, naming the cause and the command that makes Ting answer, and writes nothing. Either way the slower path
  is the same command once Ting answers, or a `jin.toml` written by hand (rule 2.8).

[r15, r27, r39, r43, r66, r81, r92, Bob, creator, answer]

7.8 Jin never widens a proof because Ting is not ready or the store cannot be used. When Ting is not ready (rule
7.7), or the store cannot be used (rule 12.3), `prove` never falls back to running every test in scope. It waits, then
stops. The one run wider than Ting's picks is the wide run when no Ting is installed at all, below; it is not a full
run (rule 5.5).

- **It waits once, where waiting can help.** A store that was only too slow to read gets one more window, up to 300
  seconds altogether; one that cannot be opened, was written by a newer Jin, or failed stops at once. For Ting, Jin
  waits up to 300 seconds for Ting to be ready (rule 7.7). Neither wait goes past `--within` (rule 10.3). A call
  that ends for another reason before the store's one more window is spent does not wait for it: a store that was
  only slow then met no `store-not-ready`, and is neither named as a fault nor logged (rule 13.5). The window is
  spent when its own end comes at or before the moment the bound passed or Jin was told to stop, a tie included
  (rule 10.6); only a bound or stop strictly first cuts it. [answer]
- **Then it stops, having run nothing.** If the store or Ting is still not ready, the call launches no test, writes
  no result or receipt, and ends as a tool fault (exit 4): the line `store not ready, nothing run: <reason>` or
  `Ting not ready, nothing run: <reason>` names the cause, before the tool fault's last line (rule 13.1). This holds for every way the store cannot be used, not only a slow one, and
  for a Ting index that is incomplete. Its slower path is the same command once the store or Ting is ready. Jin
  decides this before it launches any test: every question the run needs from Ting is asked before the first launch,
  as the size line already needs (rule 9.3). A store found unusable at once (it cannot be opened, was written by a
  newer Jin, or failed), or a slow store whose one more window was spent, at or after the moment the bound passed or
  Jin was told to stop, is a fault met late (rule 9.1): its `store not ready, nothing run` line and its fault are named
  among the fault lines, and the bound or the signal decides how the call ends (rules 10.5 and 10.10), unless a save
  of what finished then fails (below).
- **What a save would keep.** Which line a store that cannot be used gives turns on whether something finished that
  a save would keep, never on whether a test launched. That is a finished test's result, apart from those Jin keeps
  none of by design (a result that read a file git does not track, rule 11.8, or a learning run's first result, rule 11.5),
  or a receipt the call would write, which may need no launch at all. A call with nothing such says `store not
  ready, nothing run: <reason>`, whether or not a test launched; a call with something such that the store then
  failed, or met not ready, says `store not ready, results not kept: <reason>`. [answer]
- **A store that fails once something finished that a save would keep.** Jin launches no further test; tests
  already running finish and are reported. From then on nothing more is saved and no receipt is written. Results and receipts saved before the store
  failed stay saved (rule 12.2). A receipt rests only on its results (rule 4.7), so a receipt written before a later
  save failed, such as a later write of the call's history, is true and stands, and the report names it. A found
  failure still
  exits 1 first (rule 9.1): the call ends on the line of its first stop, and `store not ready, results not kept:
  <reason>`, a fault it met, is named before that line. A fault the call met before the failed save ends the call, as
  the first fault met does (rules 9.1 and 13.1), and the failed save's line is named before it; the call still exits
  4. Otherwise the call ends as the tool fault `store-not-ready` (exit 4): the line `store not ready, results not
  kept: <reason>` names the cause, and the last line is the tool fault's line (rule 13.1). Any such line in the output
  means the save failed, wherever it stands. A write of the call's fault history that fails is no `results not kept`:
  it is named `store not ready, fault history not kept: <reason>`, a fault met, and the call ends as
  `store-not-ready` (exit 4) only when nothing outranks it (rule 9.1).
  When the bound or a signal ended the call and the save then fails, the call names that first and, unless it met a
  fault before, still ends as `store-not-ready`, with `store not ready, results not kept: <reason>` before the tool
  fault's last line. The line that says the bound or a signal ended the call (rule 10.5's bound line, or rule
  10.10's line that says Jin was told to stop and how many runs it ended) says what finished is saved only when the
  save succeeded; when it failed, it says what finished is not kept. A store the call met not ready at a read saves
  nothing after that read, so that line then says what finished is not kept, though no save failed. Under a `[watch]`
mode other than `"off"`, a call told to stop settles nothing (rule 12.2), so its line says what finished is not
kept, though no save failed. When nothing
  finished that a save would keep (above), that line says neither. Once any save of the call has failed, the line
  says what finished is not kept, whatever a later save did: one loss is never hidden. A line about one
  run the call ended (a test run, a listing, a build, or a call to Ting or git) is not that line: it keeps its own
  words and says neither. Such a call never exits 0: a proof with no receipt is not proven, and a failed save is never
  silent. A save of what finished is a result or a receipt. Writing the history of repeated faults (rule 13.2) after
  the work stopped is bookkeeping, not such a save: a failed write of it is a fault met once the work had stopped,
  named, and the bound or the signal decides how the call ends (rule 9.1). A prune is never a fault (rule 13.1).
- **A store with no results yet is not one that cannot be used.** A first `prove` picks by the change as rule 6.7
  says.
- **Only the full run runs everything.** `prove --full --because <reason>` (rule 5.5) is the one call that runs every
  test in scope, and it says so in its size line.

`--plan` decides the same way from what it knows without building (rule 9.4), says the same and exits 4 where `prove`
would stop.
- It places tests from the listings Jin keeps that answer in this folder (rule 11.6), and asks Ting the same placement
  questions `prove` would ask of them. A kept listing, or what a runner keeps with it such as the set of programs it
  built, that no longer answers because a file it read has changed is one `prove` would make afresh, so `--plan` does
  not place from it.
- Where a root has no kept listing that answers, those questions cannot be asked yet. The plan says that root's tests
  are not yet known, and that `prove` decides once it has listed them whether Ting is ready for them.
- So where `--plan` says it stops or is picked, `prove` agrees.

**The one wide run: no Ting installed.** When no `ccting` is installed (rule 7.7), Jin makes a wide run in place of
Ting's picks. It decides this once, before it launches any test, and the decision holds for the whole run.

- **The zones.** The change touches each zone holding a changed file. When a shared zone holds one, the change
  touches every zone. `--zone` visits the zone named, and every zone when it names a shared one.
- **What a result covers.** A test's result is taken to cover its whole zone with the shared zones; a result of a test
  above the zones covers every zone, as rule 4.12 says where Ting cannot answer. What the test was seen to read adds
  to that (rule 7.4). A stored result holds only when it was recorded on the current content of everything it covers
  this way.
- **What runs.** In each zone the change touches, every test at each level up to the one asked whose stored result
  does not hold; at a level above the zones, every test of the repository node whose stored result does not hold. A
  test with no stored result there runs: without Ting, Jin cannot tell that the change does not reach it (rule 6.7).
  The rules that need Ting's reach (4.17, 6.4 to 6.6) do not apply. Nothing says whether code goes through an
  interface, so no zone's receipt answers for a test above the zones (rule 7.3).
- **In what order.** As every run launches (rule 10.4): the tests of the change in hand first.
- **What it is worth.** A wide run proves what a picked run proves, over more tests. Its exit code, its receipts and
  its report mean the same, and a receipt it writes answers later runs as any receipt does.
- **What it says.** The size line before the run (rule 9.3) and the last line both say
  `full set, Ting not installed`. The size line counts the wide set and names no changed file as selecting tests,
  since none did. `--json` says the same. `--plan` decides the same way and says the same.
- **It is counted.** Jin stores each wide run, and `show` prints how many there have been. A `--plan` stores nothing
  (rule 9.5).

[Bob, creator, answer]

7.9 Jin sends Ting's questions in batches, many files or names to a call, never one call per file and never one
call whose size grows with the repository (rule 10.9). [r70, r86]

## 8. Outside the repository

8.1 A file outside the repository makes a result stale only when `jin.toml` declares it under `outside`. Tools,
packages, compilers and other repositories' source never do: their own tests answer for them. A stored outside path
whose name Jin cannot read (rule 8.4) cannot be told declared or not, so it counts as declared and unreadable: no
result or receipt that rests on it answers, and the test runs again. [r10]

The same holds while a run runs: a change to an undeclared file outside the repository is never a change to the
run's inputs (rule 12.2), whether a test read it, the compiler is it, or it is a utility a test started. [answer]

Inside or outside is judged on a path's plain form. On Windows the system may name a path in its verbatim form
(`\\?\C:\...`, `\\?\UNC\server\share\...`). Jin judges and records it in its plain form (`C:\...`,
`\\server\share\...`), so no read is lost, or taken as outside the repository, because of the form it was named
in. A path with no plain form, such as a volume GUID path, is kept as named (rule 15.8). [answer]

8.2 A declared `outside` file is compared by its bytes. A declaration wins over every exclusion, lock and toolchain
files included: the repository asked for it. So a folder a tool writes under a declared folder, such as a cache, is
part of it, and a run that writes there has changed it (rule 12.2). Jin's own state (rule 12.1) is the one thing never
part of a declared folder, even when it lies under one: Jin's own writes would change it at every call. [r25]

A declared `outside` file that is absent is compared as absent. Its being created is a change, as its being removed
is, both between runs and while a run runs (rule 12.2). [answer]

A declared `outside` file that is a link is compared by the bytes it reaches, so a link pointed at other equal bytes
is no change between runs, and a link that reaches nothing is absent. While a run runs, the look at its end dates the
link itself as well as the file it reaches (rule 12.2), so a link pointed elsewhere and back during the run is a
change. A declared folder that is a link is kept with where it points, as any link under it is (rule 8.4). [answer]

8.3 A changed declared `outside` file makes the receipt that carries it stale, even when the zone's code hash
matches. [r23]

8.4 A declared `outside` folder stands for every file under it, at any depth, each a declared `outside` file. A file
or folder added to it or removed from it is a change, both between runs and while a run runs (rule 12.2): the folder
is kept as the names under it, folders and links included, so an empty folder or a new link to a file already there
is a name added. A link is kept with where it points as well as its name, so a link pointed somewhere else is a
change even when the names under it stay the same: the bytes a test reads through it may now be another file's. Where
it points is a path, written in the one form below; Jin keeps each name and each target with its length in bytes, so
no two lists of names and targets are ever kept alike, whatever bytes they hold. A file
under two declared folders, or declared both on its own and under a folder, counts once: its
bytes are one input, under the name reached through the fewest links, then the one whose written form (below) is
shortest in bytes, then the one whose written form sorts first by its bytes. Jin walks each declared
folder once per call, and again after a build it runs in the call, and every result that carries the folder uses the
latest walk, never one of its own. Whether a name changed while a run ran (rule 12.2) is seen by looking at the
folder again when the run ends and comparing it with that walk, and, with a watch (rule 12.2), also by what the
watch shows of names added to or removed from it during the run, as that rule gives for each mode, even when the
names at the end match the walk. A path under it that Jin may not read
is unreadable (rule 4.25), a declared folder included. So is a path whose name is not valid UTF-8: such names are
rare, and no result that rests on one answers at a later call. So is a stored name holding U+FFFD, the mark an
earlier Jin wrote in place of bytes it could not read: Jin cannot tell what the name was (rule 12.3), so no result
that rests on it answers. A name that truly holds U+FFFD is treated the same; such names are rarer still. Jin writes every path's name one to one with its
bytes: each byte that is not part of a valid UTF-8 sequence as `\x` and two lowercase hex digits (`\xff`), each
backslash in the name as two backslashes, and everything else as it is; the repository's top folder is written `.`.
That one form is what the output shows and
what a result carries, so two names are never shown or kept alike, and it reads back to the exact bytes, which are
what Jin uses to tell two paths apart. Only that exact form reads back: a stored name with any other escape (`\x41`,
`\xFF`, a lone backslash) is unreadable, as is one holding U+FFFD. An exact `\xff` does read back, to a name that is
not valid UTF-8, so the path it names is unreadable too (above). So an escape never reads back as a separator or a dot,
and no stored name turns into another path when it is read. A file under a declared folder is named by its path under that folder, also when it is
reached through a linked subfolder (`ext/linkdir/x`, not where the link points). The names hold every path a reader
can reach, an unreadable one included (rule 4.25), under each link that reaches it, but a folder is read from disk once in a walk. A link that leads back into
a folder above it on its own path is listed by its name, with nothing under it. Every walk Jin makes of a worktree
folder follows these rules, not only the walk of a declared folder: a runner's walk of a target's sources included. A
folder Jin cannot list is one unreadable entry with nothing under it; a folder Jin can list but may not search gives
each member under its own name, unreadable, with nothing under it (rule 4.25). [answer]

A declared `outside` path is written relative to the repository's top folder, as an absolute path, or starting `~/`
for a path under the caller's own home folder: the one Jin was started with, never the scratch home a test runs with
(rule 8.6). That is `HOME`, or on Windows `USERPROFILE`, where `HOME` is never read, as rule 8.6 takes it. When Jin
was started with no home folder (that variable unset, empty, or not an absolute path), a `~/` path cannot be
resolved, and Jin never guesses one, since a wrong home folder would make it hash the wrong bytes: a verb that judges
results by the declared `outside` paths ends as the tool fault `no-home` (rule 13.1), naming the entry, when it reads
them. A verb that never reads them never meets it. A test does
not see the caller's home folder. A test that reads a file there is told where by an absolute
path or by a variable the repository names under `caller_env`, and the file is declared under `outside` so its bytes
count. Jin never gives a test the caller's home folder: everything under it would then be an input nobody declared,
and rule 8.1 says such a file never counts, so a result could hold while what the test read had changed. [answer]

8.5 Which declared `outside` files a result carries. A traced run carries those it was seen to read, and those its
build is made from. A run Jin does not trace (rule 11.5) carries every declared `outside` file: Jin cannot see which
ones it read, and a declaration says the bytes count. So a change to any of them makes such a result stale, and a
change to any of them while such a run runs is a change under rule 12.2. [answer]

A result carries a declared `outside` folder when it is untraced, or when it is traced and read or listed a file
under that folder. A name added to or removed from that folder (a file, a folder or a link, rule 8.4), or a link in it
pointed somewhere else, makes every result that carries it stale, and such a change while the run runs is a change
under rule 12.2.
[answer]

8.6 An environment variable of the caller counts only when `jin.toml` names it under `caller_env` (Bob: "a check
must be able to name environment variables that key its receipt, so a run with different values never reuses one made
without them"). Undeclared variables never count, as with undeclared outside files (rule 8.1).

- **What a result carries.** A result or receipt carries the value each named variable had when its run started. A
  receipt saved again carries the values of the run that saved it again: an empty set when `jin.toml` names no
  variable, never the values an earlier run had. Jin
  cannot see a program read a variable, so a run carries every named variable, as an untraced run carries every
  declared `outside` file (rule 8.5). This holds for every runner. No runner narrows it to the names a test was seen
  to look up: a program the test starts, or code below the language, reads the environment unseen, and seeing more
  would mean holding values back from the test, which must run with the caller's values.
- **How it is compared.** An unset variable is compared as unset, never as empty: its being set is a change, as its
  being unset or given another value is. Jin keeps only a digest of each value, never the value, and prints neither:
  the feedback names the variable alone.
- **What a change does.** A named variable whose value differs from the one a stored result or receipt carries makes it
  stale, as a changed declared `outside` file does (rule 8.3), and selects that result's test (rule 6.4), whether or
  not any file changed. A result recorded before a name was added carries no value for it, so the name's being added
  selects it too.
- **Which names.** Every name listed counts, a name that describes the caller's session included, and a name a
  runner also reads for its build, such as `RUSTFLAGS` or `CARGO_PROFILE_TEST_DEBUG`: the repository asked for it. A
  name Jin sets itself for every test run, such as `TMPDIR`, is refused as `bad-config` (rule 2.8), since the caller's
  value is not what the test sees. A name Jin sets or clears only for its builds (rule 11.10), such as
  `CARGO_TARGET_DIR` or `RUSTC_WRAPPER`, is not refused: the test runs with the caller's value.
- **Where the tools are.** A test runs with a scratch home folder of its own, made in the temporary folder (`TMPDIR`,
  or the system's when that is unset), and so does every listing Jin runs. When Jin cannot make it there, no program
  that needs it can start: the call ends as the tool fault `no-temp-folder`, naming the folder and the system's error.
  It is met once, at the moment the first program Jin runs for the call would start, a listing or a test (rule 15.1),
  with no run started (rule 15.3), and alone: no fault in the tracer is named for it, since no program ran (rule
  11.5). The root whose listing met it is not listed, and its tests are not known, even those a listing handed back.
  It ranks by that moment (rule 9.1): a stop still outranks it, and it outranks being told to stop or the bound only
  when met strictly before. A call that runs no such program, such as `--plan` (rule 9.4) or one answered wholly
  from stored results, never meets it and says nothing of the temporary folder. The caller's other variables are
  not passed to it unless `caller_env` names them. But the test still finds the same tools the caller's own build
  finds. `PATH` is kept, and so is where a runner's toolchain lives: under Cargo, `CARGO_HOME` and `RUSTUP_HOME`, with
  the caller's values, or where they lie under the caller's own home folder when the caller sets none. On Windows the
  caller's own home folder is `USERPROFILE`, and `HOME` is never read there. On Windows the test also keeps
  `SystemRoot`, `ProgramFiles`, `ProgramFiles(x86)` and `ProgramData`, with the caller's values: the MSVC toolchain
  finds its linker and SDK through them, and without them rustc takes the first `link.exe` on `PATH`. The Windows
  names of the home (`USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `TEMP`, `TMP`, `HOMEDRIVE`, `HOMEPATH`) are never kept:
  the scratch home sets them. Jin's Cargo builds use the same. Without them a test that starts `cargo` through rustup cannot choose a toolchain, and fails
  for a reason that is not in the code. They locate tools, so they are no input (rule 8.1): the versions are recorded
  instead (rule 12.5). A repository may still list them under `caller_env`, and they are not refused, since the test
  sees the toolchain the caller's own tools find.
- **How Jin finds a program.** Jin finds every program it starts, Ting's included, as the caller's own shell would:
  on `PATH` in order and, on Windows, with `PATHEXT` in each folder, never in the current folder. A Ting it does not
  find is not installed: `init` ends as `no-ting`, and `prove` makes the wide run of rule 7.8.
- **While a run runs.** A call's environment is fixed when it starts, so a variable never changes while a run runs.

[Bob, answer]

## 9. The verbs

Jin has eight verbs: `prove`, `proven`, `init`, `new-test`, `tests-for`, `forget`, `show` and `prune`. Each answers `--help`
with its usage and options. `cjin --help` lists every verb and every option, and `cjin --version` prints the version.
[help, r66, r67]

### Exit codes

The design gives exit 5; exits 0, 1 and 4 are as `cjin --help` gives them. House rule 3 (Bob, 18 December 2026)
leaves two meanings besides success: a stop, and a tool fault with its reason. It retired exit 3 (rule 14.6).
[r18, r49, help, Bob]

| Exit | Meaning |
| --- | --- |
| `0` | Every node asked for holds, or the verb did what it was asked. |
| `1` | A stop, the only one: a test failed, ended in error or is disputed, a build failed, or (for `proven`) a node asked for is not proven. |
| `3` | Retired. Jin never gives it (rule 14.6). |
| `4` | A tool fault: something Jin could not go around that says nothing about the code. The last line names the reason and the slower path (rule 13.1). Ting not ready with nothing run is the tool fault `ting-not-ready` (rule 7.7). |
| `5` | The work stopped before it was done: `prove --within` reached its bound (rule 10.3), Jin was told to stop (rule 10.10), a run was not kept because a file it read or is built from changed while it ran, or, with `watch = true` (rule 2.8), because the system's reports of changes during it came late (rule 12.2), or, with a `[watch]` mode, because the system said it lost reports of changes during it (rule 12.2), or a receipt was not written because the code it would cover changed before it was saved, so it no longer holds. Repeat the same command. |

9.1 A stop outranks a tool fault, and both outrank exit 5. The stop here, and wherever this rule says a call stopped,
is exit 1's (a test failed, a build failed); being told to stop (rule 10.10), or a bound that leaves work (rule 10.3),
is exit 5, so a tool fault outranks
it only when met strictly before the work stopped: before the signal or the bound, whichever came first. One met at
that moment or after does not. A bound whose cut left no work (rule 10.5) stopped nothing, so it is no such moment: a
fault met after it is an ordinary fault, ranked as this rule says. Nor is a run or a listing not kept (rules 11.1 and
12.2): with neither a signal nor a bound, every fault the call met outranks exit 5, except how that listing, or the
build it needs, itself ended, a failed build included, which is never a listing fault (rule 11.1), and the line that
says what was
not kept is named before it. A save of what finished that fails after the signal
or the bound still outranks exit
5: it is no run Jin ended (rule 10.10), and nothing went around it, since what it would have kept is lost. Bookkeeping
is no such save (rule 7.8). The line that says the bound passed or Jin was told to stop never stands in for a fault's
line: when a fault decides how the call ends, that line is named before the fault lines and the fault's line is last.
Every call
names each tool fault it met, whatever it exits with. On exit 5 these are the faults it went around and those met
once the work had stopped; they are named before the last line, which still says the work stopped before it was
done (exit 5, not a stop). That last line ends with `Repeat the same command.`, whatever stopped the work: the bound,
being told to stop, a run not kept (rule 12.2) or a receipt that no longer held. The sentence is said once, on that
line alone: never on a line that says the bound passed or Jin was told to stop when that line is named before
another ending, and never on exit 1 or 4. In `--json` it is part of `work_stopped` (rule 9.6). A call that ends in a
stop ends on the line of the first stop it met; the other stops it met and the faults it met are named before it,
first met first. Each is met at its own moment (rule 15.1): a failing test when its run ended; a root whose build or
listing failed when its build or listing ended; a kept failed listing that answers for this call, refused without
running, when the walk reaches its root; a picked file its tool could not collect (rule 11.6) when the walk reaches
the root whose listing named it; a receipt the store refused when the save answered. So the listing stops rank by
those moments, never by the walk's order alone, whether or not a bound cut the walk: two listings that ran at once
rank by which ended first. Each failed root names its own line (rule 11.6). A tool fault is one per tool
and reason: it is named once, at the earliest moment the call met it, with that meeting's text (rule 15.1). Only a
call no failing test or build stopped ends on the first fault met, a call told to stop or bounded included when the
fault came strictly before. Of faults met at the same moment, `no-temp-folder` counts as met first, since it kept
every test from starting (rule 8.6); the others count as met in the order Jin added them. So the same call names
them, and ends on one, the same way every time. A root `proven` cannot list is
the reason its node does not hold (rule 9.7), not a fault met.

A test the call picked that neither ran, answered from a stored result, stayed pending, was left out, nor is gone
(rule 6.8) is a fault in Jin: the call ends as the tool fault `internal` (exit 4), naming each such test. It never
exits 0. [r49, Bob, answer]

### `prove`

```text
cjin prove --level <word> [--zone <name>] [--base <rev>] [--plan] [--include-ignored] [--within <time>] [--jobs <n>]
           [--json]
cjin prove --level <word> --full --because "<reason>" [--zone <name>] [--include-ignored] [--within <time>]
           [--jobs <n>] [--json]
```

9.2 `prove` runs the procedure (section 5) for the change, at the level given and every level before it.

| Option | What it does |
| --- | --- |
| `--level <word>` | The level to prove up to, one of `levels`. Required. |
| `--zone <name>` | One zone of `jin.toml`. |
| `--base <rev>` | What the change is taken against where a zone has no receipt (rule 6.3). The default is the merge-base with the upstream branch. With no upstream it is the fork point from `develop`: the merge-base of `HEAD` with the branch `develop`, or with `origin/develop` when there is no usable local `develop`. A `develop` that shares no history with `HEAD` counts as none. With neither, it is `HEAD` (rule 9.3). |
| `--plan` | Say what would run and why. Run nothing. |
| `--full --because "<reason>"` | The full run (rule 5.5). Each needs the other. |
| `--within <time>` | The caller's bound on this call, such as `150s`, `10m` or `1h30m` (rule 10.3). |
| `--jobs <n>` | How many test files run at once (rule 10.7). |
| `--include-ignored` | Pick the tests the tool marks ignored as well (rule 6.9). |
| `--json` | The report as JSON. A test's output in it is bounded as in the text report (rule 10.11). |

`--level`, `--zone`, `--base`, `--plan` and `--full --because` come from rulings 1, 20, 28, 37 and 38, and the
default of `--base` from ruling 66; `--within` and `--jobs` from rulings 49 and 50; `--json` from `cjin --help`;
`--include-ignored` from the designer's answer (rule 6.9). [help, answer]

9.3 Before it runs, `prove` says the size: how many tests, the estimated time from stored durations, and the changed
files that selected the most tests, largest first. On every call of a bounded proof (rule 10.3) the total counts the
same set of tests, from the first call to the last. A test spared on a later call is reported as answered, not
dropped.

When `--base` is not given and `HEAD` has no upstream, the change is taken against the fork point from `develop` (the
`--base` row above), so the branch's committed work is part of the change. The size says `no upstream: taken against
the fork point from develop (<commit>); give --base <rev> to take another`, and the report ends with the same line.

With no `develop` either, the change is taken against `HEAD`, and committed work is no change. A `develop` that
shares no history with `HEAD` counts as none here, the local one and `origin/develop` alike. A zone with no receipt
whose edits are all committed is then not visited (rule 6.3). Zones whose receipts no longer match are still visited,
so the run can look complete while the changed zone was never proven. So the size says `no upstream and no develop:
taken against HEAD; give --base <rev> to prove committed work`, and the report ends with the same line.

Either line is printed on its own line under the size line, exactly as quoted, with no full stop, whatever was visited
and however the run ends, and never changes the exit code (rule 13.2).
"Ends with the same line" means the line is never after the call's ending: a call whose ending has a line of its own
ends on that line, with this one just before it. A stop ends on its first stop line (rule 9.1, exit 1), a call whose
work stopped on its line that says so (exit 5), and a tool fault on the tool fault's line (rule 13.1); when it met
several faults, that is the one rule 9.1 ends the call on, the first met. A call that ends before its size
line is printed still says the line once its base was taken by default, since the line says what the change was taken
against; a call that ends before its base is known says none. In `--json` it is the field `default_base`, which holds the same sentence, or `null` when the change was taken
against an upstream or a `--base` given. [r48, r93, answer, Bob]

9.4 `--plan` says the same from what is known without building. A count not yet known is printed as "not yet known",
never as 0. [r48, r68]

`--plan` exits 0 when it has said its plan, whatever the plan foresees: a root whose tests are not yet known, a build
a kept listing says fails, tests that would fail. It ran none of them, so it meets no stop of its own, and repeating it
would not finish anything, so it never exits 5 for what it could not know. It exits 4 only for a tool fault in its own
work, such as a git call that cannot answer (rule 13.1), and where `prove` would stop because Ting or the store is not
ready (rule 7.8). A changed file that no runner covers is one: rule 11.9 decides it
from what is known before anything is built, so `--plan` meets it as `prove` does, and ends as `no-runner`. So is a
picked test whose inputs the folder does not hold: `--plan` names it as `prove` does and ends as `left-out` (rule
4.9). [answer]

9.5 `--plan` writes and creates nothing: no database, no folder, no tool link, no build. [r38]

It opens the store only to read. Such an open changes nothing in it: no table or index is created or altered, and a
table that is not there reads as empty. The side files SQLite itself keeps beside a database it reads are not a
write by Jin. The same holds for `proven` (rule 9.8). [answer]

`--plan` never lets Cargo write a `Cargo.lock`, even one git would not track (rule 11.7): every `cargo` call it
makes takes `--locked`. A root whose lock git does not track, or that has none, and that Cargo cannot answer for
without writing one has tests not yet known (rule 9.4). `--plan` names it with that reason and with `cjin prove`,
which may write the lock, as the next step, never says "no test" for it, goes on with the other roots, and exits 0 as
above. A tracked lock Cargo would have to change is the tool fault `lock-stale` here as in `prove` (rule 11.7), since
`cjin prove` would meet it the same way. Any other error of a `cargo` call `--plan` makes is read the same way: one
the tool fault table names (rule 13.1), such as `tool-failed` or `tool-missing`, is that fault, met as `prove` meets
it; a listing or build question that starts and fails, which `prove` would meet as a failed listing or build (rule
11.6), makes that root's tests not yet known, named with what Cargo said and with `cjin prove` as the next step, and
`--plan` goes on with the other roots and exits 0. A root whose receipt still holds asks Cargo nothing: `--plan`
says it is answered, as `prove` would (rule 9.6), whether or not a `Cargo.lock` is there. A lock git does not track is
not what the receipt rests on (rules 4.16 and 11.8), so a missing one never makes such a root not yet known. [answer]

Each such root gives one plan line for every zone and level whose picks need it. A root Cargo cannot answer for
without writing its lock gives, with the runner's name and the root's folder as `roots` writes it:

```text
plan <zone> <level>: not yet known: Cargo cannot list the tests of <runner>:<root> without writing its Cargo.lock, and --plan writes nothing. cjin prove may write it: run cjin prove.
```

A `cargo` listing call that starts and fails gives the first line of what Cargo said:

```text
plan <zone> <level>: not yet known: Cargo could not list the tests of <runner>:<root> (<what Cargo said>). cjin prove meets it as a failed listing: run cjin prove.
```

The line stands in for the lines that root's tests would have given; the lines the zone's other roots give still
print. In `--json` it is one entry of `planned`, the same text without the leading `plan `, as every plan line is;
it adds no field. [answer]

9.6 A run answered by a receipt says so in its last line: the tests the receipt holds are counted as answered. [r85]

In the text report, a test answered from a stored result reads `answered <outcome> <test> (<reason>) (result <id>)`,
the `(<reason>)` only when one was recorded (rule 4.24), and a test whose run saved a result names that result's id the
same way, so the id can be given to `show` (rule 9.28). [answer]

In `--json`, `tests` holds one row for each test the call answered from a stored result, ran, or left to run. A test
that a receipt holds has no row: it is counted in `answered`. Other tools read this answer, so its counts keep these
rules.
- **A row** has `test`, `outcome`, `result_id`, `answered`, `disputed`, `seconds` and `why`, and may carry
  `message`. A row for a test that ran in this call, or that a stored result answered, also has `reason`: its word
  (rule 4.24), the same in both, or `null` where none was recorded or the test was skipped.
  - `seconds` is the test's own measured time (rule 10.6). It is `null`, with the key present, where that time was not
    measured, as in a run with no test's own time, and where the row answers from no run, as a pending row does;
    never `0.0`, which would read as measured.
  - `why` is always present, `[]` when empty, and carries the run's why on every row whose outcome has one, as the
    text report shows it (rule 4.24). It holds short prose lines, one per entry, each saying what happened or what to
    do; never the test's output, which stays in `output`, bounded by rule 10.11. A pytest error row's why is the
    error's last line, bounded as rule 10.11 bounds a test's output, or `pytest reported an error; see the output`
    when there is none. A skipped test did not run (rule 4.23), so it has no run's why: its row's `why` is `[]`, as
    the text report, which only names it, shows it.
  - A row's why lists at most 10 reasons, then `and <n> more` with the exact count of those not shown; the text
    report's not-run and plan lines show the same. A changed folder is one reason: `it is built from the files of
    <folder>, and <n> changed files lie under it`, or `and 1 changed file lies under it` when there is one. What
    happened to the run, such as a pytest error's last line, is not a reason: it is the why's first entry, bounded
    as rule 10.11 says, and the reasons and `and <n> more` follow it, so the same picks show the same reasons on
    every row and line.
  - A test left alone (rules 6.4 and 6.7) is neither a row nor counted as answered, except in a bounded proof that
    keeps one total from call to call (rule 9.3).
  - `result_id` is the id of the stored result the row answers from, or that its run saved. It is `null` where nothing
    was stored.
  - A row answered from a stored result has `answered` true and always has its result id.
  - A row's outcome is `unproven` only for a test left to run. A test that ran but whose result was not kept (rules
    11.8, 12.2) has its real outcome and a `null` result id: its verdict counts for this call, and Jin never makes up
    an id for a result it did not keep.
- **The counts.**
  - `answered` is the rows answered from a stored result, plus the tests receipts hold.
  - `ran` is the rows that ran in this call, except those the tool skipped, which `skipped` lists by id.
  - `remaining` is the rows left to run.
  - So the rows number exactly the answered rows, plus `ran`, plus the skipped, plus `remaining`.
- **Exit 0** has `remaining` 0.
- **`stop_line`** is always present. On exit 1 it holds the line the call ends on: the first stop the call met (for
  `proven`, its first not-proven line), the same text as the report's last line (rule 9.1). On any other exit it is
  `null`.
- **`work_stopped`** is always present. On exit 5 it holds the call's last line, the same text as the report's: the
  line that says the work stopped before it was done, whether the bound passed (rule 10.3), Jin was told to stop
  (rule 10.10), a run was not kept (rule 12.2) or a receipt no longer held. On any other exit it is `null`. Exit 5 is
  not a stop (rule 9.1), so its line is never `stop_line`, and it is not a node left to run. Each exit's ending has
  one home: `stop_line` for exit 1, `fault` for exit 4 (rule 13.1), `work_stopped` for exit 5. A line that says the
  bound passed or Jin was told to stop, on a call that ends on a stop or a fault, is not that call's ending: it is in
  `findings`, in the order the text report gives it.

[answer]

### `proven`

```text
cjin proven --level <word> [--zone <name>] [--json]
```

9.7 `proven` is read-only. It answers for a node at a level with step 1 of the procedure, and runs nothing. It exits
0 when every node asked for holds by a receipt that matches its code, and 1 when one does not. A store it cannot
read ends it as the tool fault `store-not-ready` (exit 4, rules 7.8 and 12.3). If it has already found a node that
does not hold, it still exits 1 and names the fault before its last line (rule 9.1). Told to stop, it exits 5 and ends
on rule 10.10's line, which counts the runs it ended: none, since it starts no test (the git calls it makes to read
the repository are no runs). It takes no `--within`, so it never
prints the bound line. A fault it meets at or after the signal is named before that line. A node it found not holding,
or a fault it met, before the signal still decides: exit 1 or 4 (rule 9.1). [r11, answer]

A node whose tests lie in a root that cannot be listed does not hold, so it is exit 1 whatever the cause. `proven`
lists and builds nothing (rule 11.6), so a failed build, a missing tool or a listing past its deadline is never a tool
fault of its own. Where a kept listing says why the root cannot be listed, `proven` says so. For a partial receipt,
`proven` names how many tests it holds, says the rest are not proven, and exits 1. `proven` takes no base: it
compares no change, and a node with no receipt does not hold. The one commit it works from is `HEAD`, which picks
each zone's receipt (rule 6.3); the program resolves it once (rule 15.13). Nor does `proven` name a file no runner
covers (rule 11.9): a node holding such a changed file never has a receipt written, and a change to it after a
receipt was written breaks that receipt's match, so the receipt already answers. In a repository with no commit
yet, `HEAD` names none, which is no fault (rule 12.6). No receipt can then be a zone's (rule 6.3), so every node asked
for does not hold, and `proven` names each and exits 1 without reading the store. [answer]

`proven` walks the zones in the order `jin.toml` declares them, as `prove` does, and meets a root it cannot list when
the walk reaches it (rule 9.1). Such a node is named once, by that listing's line: no holds or not-proven line is
printed for any of its roots. A fault that leaves the walk able to go on does not end it: a node found not holding
later still exits 1, with the fault named before it (rule 9.1). A store it cannot read, or being told to stop, ends
the walk, and a node the walk had not reached is not named. [answer]

`proven` never judges which runner covers a file (rule 11.9), so it asks Ting nothing (rule 7.7). It needs no such
judgement: a node holding a changed file that no runner covers got no receipt from `prove` (rules 11.9 and 4.3), and a
later change to any file of a zone makes its receipt stop matching (rule 4.8). So the receipt that matches is the
answer, and `proven` never names a file as `no-runner`. [answer]

9.8 `proven` writes and creates nothing: no database, no folder, no tool link, no build. It opens the store only to
read, as rule 9.5 says. [r38, answer]

### `init`

```text
cjin init [--undeclared]
```

9.9 `init` drafts the zone map and tells the reader how to finish it. With no `jin.toml` in either place (rule 2.8),
it creates `.code-chi/jin.toml`, making the `.code-chi` folder when there is none, never `jin.toml` at the top,
unless it finds no test tool to draft it from (below). With
one, it adds to it where it is. `init` writes with its own edit of the file's text, which keeps comments and
formatting, at the path ccutillib names for the Code Chi place or at the legacy path. To edit the Code Chi file, it
reads that file's text at that path, for the edit alone. The settings Jin acts on still come only from ccutillib's
read (rule 2.8). Just before it replaces the file, it reads the text again. If the text differs from what it first
read, it changes nothing and says so. This check is best effort. A write by another program that lands between that
last read and the replace is not caught, since no file system replaces a file only if it holds given bytes. `init`
takes no lock. It never writes through ccutillib, which replaces a whole file. It creates a file only where none is, and never replaces one that appeared
while it worked. The file it creates holds
the `levels` line and the `[[runner]]` tables it can detect at the repository root: a Cargo workspace or package
(`Cargo.toml`), a Python project (`pyproject.toml`, `setup.py`, `setup.cfg`, `pytest.ini` or `tox.ini`) and a Swift
package (`Package.swift`), one table for each it finds. When it would create the file and finds none of these, it
creates nothing, since a file with no runner runs nothing, and ends as the tool fault `no-runner` (exit 4), naming
the file it would have made and printing the level words and a `[[runner]]` table to write there by hand; with the
file written, `init` goes on from it. It never changes runner tables that exist. With no `levels`,
it writes `levels = ["zut", "zit", "rit"]`. With no zones, it writes one zone per build unit (a Cargo package, a
top-level Python package, a library target of a Swift package; a Swift test target is not a zone). It never changes a
map that exists. [r46, r63, r65, r71, answer, config]

9.10 Every run of `init` prints, in this order: the map; for each pair of zones, how much one reaches into the other
and through which files, worst first, saying exactly what was measured; then plain steps. The steps say what to do
about each pair, how a merge or a split is written in `jin.toml`, what to leave alone, and the command that checks
the result. A reader who has never seen Jin must be able to act from the output alone. The same input gives the
same output. The example of a split never separates code from the tests placed with it: fixtures, helpers and
test-only build units under a folder of tests stay with those tests. In every measure of use `init` makes (the pairs
here, whether rule 9.11 advises a merge, the levels of rule 9.14 and the placements of rule 9.15), a zone's code is
its files that are not test files (rule 3.3). Using another zone's test file is not a use of that zone; a helper or
fixture is not a test file (rule 9.13), so using one is. Placing a test file never changes what another file is
measured to use. Placing a folder whole (rule 9.16) can, through the helpers and fixtures it carries: from then on
they are that zone's code, as any of its files is. The size of a zone (rule 9.11) counts all its files, test files
included. [r46, r90, answer]

9.11 `init` advises a merge only when two zones use each other in both directions: they cannot be tested apart. Each
advised merge states the size of the zone it would make. A merge that would put more than a third of the
repository's files in one zone carries a warning in the same line. Use in one direction is ordinary layering. For
it, `init` names the test files that make that use and gives the two fixes: declare the test at a higher level, or
test through a stand-in. A use of a shared zone is neither: `init` advises no merge with a shared zone and names no
test file for using one (rule 2.10). A use Ting marks uncertain (bound by name only, as in rule 6.6) is not a
measured use. It counts toward no advice: no merge, no test file named for one-way use, no level (rule 9.14) and no
placement (rule 9.15). The pair lines (rule 9.10) still show it, marked as bound by name only and counted apart from
the uses Ting is sure of. [r62, creator, answer]

9.12 `init` lists the test files that carry no declaration, each with the exact line it needs. With `--undeclared`
it prints them in a form a script can apply: `<path>\t<line>`, one per file. `init` changes no test file. [r55]

A file whose `codechi:test` line names a word not in `levels` (rule 3.6) is not in that list, `--undeclared`
included. It already carries a line, and a second would leave two declarations in one file. Its fix is the word,
either changed to a listed level or added to `levels`. `init` names it as rule 3.6 does: the file, the word and the
listed words. [answer]

9.13 The list holds only files in which a runner lists tests (rule 3.3): never a helper, a fixture, a `conftest.py`
or a file whose comment form Jin does not know. When a runner's listing is incomplete, `init` ends as the tool fault
`listing-incomplete`, names the listing and writes nothing (rule 9.19). Its slower path is the same command once the
runner lists its tests whole, or the declarations written by hand (rule 3.1). It never guesses from file names.
`listing-incomplete` is for a listing that ended without listing its tests whole, and only when nothing more specific
was met: a fault with its own name ends `init` as that fault. A root whose listing passes its deadline in `init` is
`listing-timeout`, named for that root, and `init` writes nothing. [r64, Bob, answer]

A root whose build fails is not an incomplete listing. It is a stop, as it is for every verb (rules 11.6 and 13.1):
`init` exits 1 with the build's errors and writes nothing. [answer]

A runner root the folder leaves out (rule 4.9) is named once, `<runner>:<root> was not listed: this folder leaves it
out; run init in a checkout that holds it to list it`. It is kept in what `init` writes, since its roots come from
git's index, and it is never `listing-incomplete`; `init` exits 0. Every tracked `Cargo.toml` or `Package.swift` the
folder leaves out is named once, `<path> is left out by this folder, so init cannot tell whether a zone belongs to
it; run init in a checkout that holds it`, from git's list of left-out files. Every other tracked file under a root
`init` lists that the folder leaves out, whose comment form Jin knows (rule 3.1), is named too, from the same list:
`left out by this folder, so init cannot tell whether they hold tests: <path>, ...; run init in a checkout that
holds them`, a folder whose tracked files are all left out (rule 4.9) named as the folder. Only a listing tells a
file's tests, and the folder does not hold these, so such a file is in no list `init` prints, `--undeclared`
included; it is never `listing-incomplete`, and `init` exits 0. There is one line per kind. [answer]

9.14 The level `init` proposes for a test file comes from what the test was measured to use. One source file of its
own zone gives the lowest level; several source files of its own zone, the zone level; another zone, a level above
the zones. A use of a shared zone does not count (rule 2.10), nor does a use Ting marks uncertain (rule 9.11). [r63,
creator, answer]

9.15 Many layouts keep tests in a folder of their own (`tests/` next to `src/`). When `init` drafts a map, it puts
each such test file in the zone of the one build unit it was measured to use, by adding its path to that zone. A test
file that uses several units is left outside the zones and proposed at a level above them. A use of a shared zone is
counted only for a file that uses no other zone (rule 2.10). A use Ting marks uncertain is not counted (rule 9.11).
Against a map that exists, `init` prints the paths to add, one per line, and changes nothing. [r56, r65, creator,
answer]

Under SwiftPM, a test target's dependencies on the package's library targets, as SwiftPM gives them (its target
graph, rule 13.4), are uses Jin is sure of for every test file of that target. They come from the build, not from a
name, and Jin never reads `Package.swift` itself (rule 7.1). They count wherever a measured use counts (rules 9.10,
9.11 and 9.14, and this rule). [answer]

- **Placement.** A test file whose target depends on one zone's target goes in that zone. One whose target depends on
  several zones' targets is left outside the zones and proposed at a level above them.
- **Level.** A target dependency names a zone, not its files. Where Ting is sure of files of the test file's own zone,
  those files decide its level (rule 9.14). Where Ting is sure of none, so that its only sure use of its own zone is
  its target's dependency, it is proposed at the zone level, which covers every file of the zone.
- **Names still count for nothing.** A use Ting binds by name only, such as an `@testable import`, stays uncertain
  (rule 9.11). Where the target's dependency makes the same use sure (the same test file, and a file of a zone its
  target depends on), the pair lines show it once, as sure, and not apart.

9.16 `init` writes a folder, not its files. When every file of a folder goes to the same zone, the path added is the
folder: the widest such folder that holds no zone's path. [r90]

9.17 A test root that `init` accepts is one that `prove` accepts. [r67]

9.18 `init` is bounded by the size of the repository, not multiplied by it. It asks Ting in batches, many files in
one call, never one call per test file. It says at the start how many files it will measure and prints a line of
progress at least every 30 seconds. On a repository of several thousand test files it finishes in minutes.
`init --undeclared` builds nothing it does not need in order to list tests. [r70]

- **The ceiling.** Before each pass of measuring, `init` says the most calls that pass will make to Ting, and keeps
  to it. A pass that would go past its ceiling is a fault in Jin: `init` stops before the call, ends as the tool
  fault `ceiling` and writes nothing (rule 9.19). Its slower path is a `jin.toml` written by hand (rule 2.8). The ceiling counts the measuring calls only. Ting's list of test files and the runners'
  placing of listed tests come before it, batched like every call to Ting (rule 7.9).
- **The second pass.** When `init` places test files in the zones it drafts (rule 9.15), it measures once more, so
  that what it prints counts them in their zones. That pass asks the first pass's questions again, and new questions
  only for the folders placement added. It says its own ceiling before its first call.

[r70, answer]

9.19 An `init` that ends as a tool fault writes nothing: no zones, no runner tables, no `levels` line. [r76, Bob]

"Writes nothing", here and in rule 9.13, means nothing in the repository: no `jin.toml` and no declaration line. It
does not reach Jin's store. A listing `init` made is kept or not by rule 11.6, as any verb's is, and one during which
a file it read changed is not kept, as rule 11.1 says, a name added to or removed from a folder it listed included
(rule 12.2): `init` then exits 5 and writes nothing, since what it would write rests on that listing. An `init` told
to stop (rule 10.10) exits 5 the same way and writes nothing it had not already written whole; the listings it
saved stay saved, and a prune the stop cut is no work left (rule 12.5). `init` builds Cargo
untraced, so a failed Cargo listing it made is never kept (rule 11.6); the next `prove` lists that root again. [answer]

9.20 `init --undeclared` says where the line goes: on the first lines of the file, before any code (rule 3.1). [r84]

9.21 For a test Jin cannot place, `init --undeclared` gives the line for the file the test tool builds it from,
when that file is known from the build (rule 7.6). Otherwise it says plainly that the test belongs to its test target
as a whole (rule 7.5). For each target, it names that target's tests Jin cannot place: the first 10, then
`and <n> more` with the exact count of the rest. [r89, Bob, answer]

### `new-test`

```text
cjin new-test <path> --level <word> [--print]
```

9.22 `new-test` creates a new test file that holds the declaration line in the language's comment form, on its first
line. It says that the line must stay before any code (rule 3.1), and prints what remains to do and the `prove`
command to run after. [r44, r84]

9.23 `new-test` creates nothing, and ends as a tool fault naming what to give instead, in the three cases below. A
tool fault met before the file is written, such as git's listing or the worktree a Swift package is dumped from,
also creates nothing: the call ends as that fault (rule 13.1). A test of a level above the zones may live outside
every zone. [r44, Bob]

- **`file-exists`:** the file exists. Its slower path is the declaration line added to that file by hand (rule 3.1).
- **`unknown-level`:** the level is not in `levels`. Its slower path is a level `levels` lists, or the word added to
  `levels` (rule 2.6).
- **`no-zone`:** the level needs a zone and the path is in none. Its slower path is a path inside a zone, or the path
  added to a zone's `paths` (rule 2.8).

9.24 `--print` shows the line and the placement check, and creates nothing. [r44]

9.25 Jin creates a new test file and never changes an existing one. [r44]

### `tests-for`

```text
cjin tests-for <file>... [--level <word>] [--json]
```

9.26 `tests-for` prints, for each file named, the tests whose stored results were recorded on its current content,
with each test's newest outcome. It is for other tools. It runs nothing and writes nothing. `--level <word>` keeps
only the tests of that level and every level before it, by the level each test file declares; a test written in
product code is of the lowest level, and a test of an undeclared test file is of the levels rule 3.5 gives it.
[r66, help, Bob]

In `--json`, each test carries two fields for its level. `level` is the lowest level it is of, as one word, as in
version 1 of the format. `levels` lists every level it is of, lowest first: one word for a declared test or a test
written in product code, and the levels rule 3.5 gives a test of an undeclared test file. Neither is ever empty or
null: a test with no level to run at has no stored result, so `tests-for` never prints it. [answer]

A test's newest outcome may be `skipped`: Jin keeps a skip as a record (rule 4.23), so `tests-for` gives it, with no
reason (rule 4.24). A failure, error or dispute stored on the same content outranks a newer skip there, since a skip
replaces only passes (rule 4.23) and `prove` answers from that failure, error or dispute (rule 4.18). [answer]

In `--json`, each test carries `reason`: the reason recorded beside the result whose outcome it gives, one of the
five of rule 4.24, or `null` where none was recorded. A skip's is `null`, since a skip has no result (rule 4.24). A
dispute's is `null` too: a dispute is no one record, so no recorded reason belongs to it, whichever record the id
shown names (rule 4.1). In the text each test reads `<file> <outcome> <test>`, then ` (<reason>)` whenever `--json`
gives that test a reason, and the same reason; where `--json` gives `null`, the text gives none. [answer]

The newest outcome is taken among the test's results on that content under every key it was stored under. In
`tests-for` each key counts as its own code, so results under different keys never form a dispute: a pass under one
and a failure under another give whichever is newer. Results of one key that disagree give `disputed`, as of that
key's newest result, whichever record the id shown names: a dispute is no one record, and which one is named never
decides the answer (rule 4.1). This is deliberately not `prove`'s answer. `tests-for` checks only the content of the
file named and judges no key as holding, so it cannot tell which keys hold on the code as it is; `prove` and
`forget` take the results of every holding key together, where a pass and a failure or an error are a dispute (rule
9.27). [answer]

`tests-for` asks Ting nothing (rule 7.7). It starts no program but git, and asks git only what every verb asks it to
read the folder (rule 10.13 bounds each call); it never starts the build tool. It takes a test's file from what Jin
has stored: the file the stored test's id names, or else the file Jin placed the test in (rules 7.5 and 7.6), as its
runner keeps that placement. That placement is the newest listing's, and it stands until a later listing replaces
it, even when a file that listing read or was built from has changed since: `tests-for` lists nothing, so it never
learns a newer answer, and the edited file still holds the test until a listing says otherwise. Whether a test is
written in product code is read per file, from the roles kept with the newest listing of that file's root (rule
15.11), with no check of what changed since, as for its placement, and is said of every test `tests-for` gives for
that file. Where that newest listing failed or kept no roles, an older one does not stand in: the file's tests are
left out and counted as below. A placement whose file
is no longer in the folder is not known. Only `tests-for` keeps a placement past a change; `prove` and `--plan` place as
rule 11.6 lets them. It reads that file's declaration as `prove` reads it (rule 3.1), as it is now. A test whose file Jin
has not stored, such as one placed only by its test target (rule 7.5), is left out, and `tests-for` counts such tests
once, saying that their files are not known. [answer]

`tests-for` is bounded as `prove` is (rules 10.9 and 10.13). Checking its stored results against the folder has the
same 60 seconds altogether in a call. A placement needs no such check, since `tests-for` takes the newest one as it
stands. Past the deadline, what is not yet checked is missing (rule 12.3): `tests-for` prints the tests it checked,
leaves the rest out, and says once how many it left out because they were not checked in time, and that the same
command checks them again. It still exits 0, and the deadline is written to the fault log as `check-deadline` (rule
13.5). [answer]

### `forget`

```text
cjin forget <test> --because "<reason>"
```

9.27 `forget` clears only an error or a dispute, so the next `prove` decides afresh. It never reopens a pass or a
plain failure: asked to, it changes nothing and ends as the tool fault `not-forgettable`. Its slower path is `prove`
after the change, since a stored pass or failure answers only for the code it was recorded on. [r12, Bob]

What `forget` refuses is judged by the test's own answer on this code, as `prove` would give it, never by one stored
result alone: a pass and a failure, or a pass and an error, of one code that disagree are a dispute (rule 4.1), and a
dispute is cleared, its pass included. The answer on this code is taken, as `prove` takes it, from the results of
every key that holds on this code together: those results are all of this code, so a pass under one holding key
and an error or failure under another are a dispute. A key that does not hold is of another code: its results are
never part of the answer or of a dispute, and its newer result does not decide. A pass stored only under such a key
is not the answer on this code, and `forget` never clears it. It judges the test against the node and level `prove`
would take it at, from the level
its file declares (rule 7.2). It asks Ting nothing (rule 7.7), so a listed test with no file is one Jin cannot place,
judged as rule 7.5 judges one, by its test target as a whole. It reads no base: the base says only what a change is
taken against (rule 6.3), and `forget` selects nothing, while a chain file no receipt records counts as changed
(rule 4.13). A test `prove` would name and leave out (rules 3.5 and 7.5), and a test that no runner
`jin.toml` declares takes, which `prove` never lists or runs (rule 11.1), have no answer on this code, since no
receipt holds them, so neither is a pass or a plain failure, whatever its newest stored record. When the
test's answer is not a pass or a plain failure, `forget` clears every error and dispute stored for the test, on
whatever code it was recorded, so the next `prove` decides afresh wherever it runs. Clearing one `prove` would not
have used costs only a rerun.
When none is stored, there is nothing to clear: `forget` says so, changes nothing and exits 0, so it is safe to
repeat. That holds whether no result was stored or the one stored is missing because Jin cannot read or use it (rule
12.3). `forget` clears what it can read. A record it cannot read is named and left, and the call exits 0; the
record's code is never printed, nor its key. `forget` prints one line per test, as `prove`'s row does (rule 12.3):
the reasons of every record of the test it cannot read, under every key, in the order rule 12.3 names them, joined
by `; `: `<test>: a stored record cannot be read (<reason>; <reason>); nothing forgotten for it, and the next prove
runs it.` Each record gives its own reasons, so two records with the same reason give it twice; only within one
record is a reason given once (rule 12.3). [answer]

When a key's answer is missing because a record Jin cannot read makes it so (rule 12.3), whether that record is the
key's own newest, another key's newer record, or one with no readable key, the key's readable errors and disputes are
cleared as any others: its answer is missing, so it is neither refused nor answered from the older record. "Nothing
forgotten for it" speaks of the record that cannot be read, which is left. [answer]

`forget` clears and stores its `--because` reason, the finding `show` prints (rule 9.28), in one write to the store:
both are kept or neither is. When that write fails, nothing is forgotten, and the call ends as the tool fault
`store-not-ready` (exit 4) with the line `store not ready, nothing forgotten: <reason>`. Its slower path is the same
command once the store is ready (rule 7.8). A tool fault from `forget` therefore always means it forgot nothing: no
error or dispute was cleared and no reason was stored. Repeating the command is the way on.
A `forget` told to stop after that write was kept, as while its prune asks git for the live folders and branches
(rule 12.5), keeps what it cleared (rule 10.10): it says what it forgot, as it would had it ended on its own, then
the one line that says it was told to stop, last, and exits 5. Exit 5 from `forget` can follow a clear; repeating
the command is safe, since what it cleared is gone.
[answer]

### `show`

```text
cjin show
cjin show <result id>
```

9.28 `show` prints the findings Jin has stored and the calls with no recorded end (rule 12.6). It takes no options.
A stored output `show` cannot decode is a damaged record: it is named as missing, is no fault, and `show` exits 0
(rule 12.3). Where it prints a test's output, it prints it as the store keeps it (rule 12.5): whole when it is at
most 65,536 characters, otherwise its first and last 32,768 characters with the line `[jin: <n> characters cut]`
between them. [help, answer, Bob]

Of listings, `show` prints, for each root `jin.toml` configures, the listing answer rule 11.6 gives now: a kept
failed listing that answers, with what the tool printed, before any listing that ended well. A root no longer in
`jin.toml` is not shown. [answer]

`cjin show <result id>` prints the output Jin stored with that result, as the store keeps it (above). The id is the
one a report gives a row answered from or saved by a stored result (rule 9.6; `result_id` in `--json`), so a stored
failure can always be read without running the test again. It is the evidence asked for by name, not a report, so
rule 10.11 does not cut it further.
- **An id the store does not hold** is the tool fault `usage`, naming the id. A result `forget` cleared or a later
  save replaced is one the store does not hold, before any prune as after (rule 12.5).
- **A skip** has no output to show: `show` says the test did not run, and exits 0.
- **A damaged record,** whose output or other fields Jin cannot read, is named as missing with its test and reason,
  is no fault, and `show` exits 0, as above (rule 12.3).
- **A store Jin cannot use as a whole** cannot say whether it holds the id: the call ends as `store-not-ready`
  (exit 4), naming the store's reason (rule 7.8). [answer]

### `prune`

```text
cjin prune [--json]
```

9.29 `prune` applies rule 12.5 to the whole store at once, with no time limit, and runs no test. Then it compacts the
store's file so it shrinks on disk. Only `prune` compacts the store, after it has removed what 12.5 lets go; the prune
each saving call makes never does. While it runs, a call that only reads the store goes on. A write that meets the
prune's hold waits once, as for a slow store, then finds the store not ready and stops (rule 7.8), with the reason
`a prune is running`. A write the store can take while the prune runs without losing it is taken: the prune holds
the store only as long as it must so that no write is lost. It prints
how many results, receipts and outputs it removed and the store's size before and after, then exits 0. When
compaction is refused or fails, it says so with the reason, and that the space removed stays inside the file for
reuse, so the store does not grow while it lasts; this is never a fault of the prune. A store it cannot open is the
tool fault `store-not-ready` (exit 4), and so is a prune that cannot learn the live folders and branches from git:
without them it cannot tell what rule 12.5 keeps, so it removes nothing. Two calls at once do not damage each other (rule 12.1). [Bob]

With `--json` it prints one JSON object on one line, with these keys in this order: `version` (1); `results`,
`receipts` and `outputs`, how many of each it removed; `bytes_before` and `bytes_after`, the store's size in bytes;
`vacuumed`, whether it compacted the file; `vacuum_error`, the reason compaction was refused or failed, else `null`;
`set_aside`, as rule 12.3 gives it; and `findings`, in the order the text gives them. [answer]

## 10. Bounds and jobs

10.1 Jin has no batch caps: no limit on the number of tests in a run, no fitting to an estimated time, no built-in
wall deadline. `prove` runs every selected test to the end. [r47, Bob]

10.2 The caller bounds a call. Without `--within`, the run continues until it ends or the caller stops it (rule
10.10). [r49, Bob]

10.3 `--within <time>` counts everything from the start of the call. After the bound has passed, Jin launches no
test run, and listing, Ting calls and builds are stopped, with every process they started. A test run is given its own limit (rule 10.6) or the time
the bound leaves, whichever is less, so the bound is overrun only by the time it takes to end what is running. A test
the bound stopped is not an error: it is left to run, and the next call runs it again. When work is left, `prove`
exits 5 with the same command to repeat; a cut that left no work ends nothing (rule 10.5). `--within` is allowed with
`--full`. [r49, r61, r88]

The git reads a call needs before its Ting wait (the files a sparse folder leaves out, then the tracked files) are
made once, before that wait, and what the call says after the bound comes from them. After the bound has passed,
Jin starts no git read, and one in flight is stopped like any other call. [answer]

What the bound stopped is never a fault: a listing, a build or a call to Ting or git that the bound ended, or that
ended at a deadline the bound cut short, is counted as work left, as rule 10.10 counts what a stop ended. Which
deadline ended it decides this, never whether the bound had passed by the time Jin looked: a listing or build that
ran its whole limit, ending before the bound's end or at the same moment, is `listing-timeout` or `build-timeout`,
and only one whose own limit would have ended strictly after the bound's end was cut short by the bound (rule 10.6).
A listing or build that ends on its own, with its own exit, is judged by when Jin first sees that exit, since Jin
learns of an exit only when it looks: seen after the bound passed, it is the bound's and counts as work left, whatever
its exit code, and the next call that reaches it finds its own result. Jin sends no stop to a process it has seen
end. A git or Ting call that ends on its own before its own deadline (rule 10.13) keeps its own result, since it asks
a question and saves no work (one Jin first sees end after that deadline ended at the deadline, rule 10.10): an
exit that is git's answer (such as `merge-base --is-ancestor` saying no) or an answer Ting gave (rule 7.7) is an
answer, and a failure of either is a fault met when Jin sees it, ranked as rule 9.1 says. A runner's version
question (rule 12.5), such as Cargo's `rustc -vV`, is a question in the same way: its failure is `tool-failed` (rule
13.1), met when Jin sees it, and one still running when the bound passes is stopped as a git call is, and its root's
build is work left. Any other program Jin runs to make a build is part of that build.
A placement question (where a test is declared, rule 7.5) is the one Ting call the bound ends that leaves no work of
its own: each name it left unanswered is unplaced, as a name Ting cut short is (rule 7.7), and its listing stays
whole. Its tests are tests of their target as a whole, and they are work left only when they are selected and not
finished. A placement the bound cut is never by itself a reason to exit 5. A tool fault
the call met that the bound did not cause (a tool that is not installed, a git call that failed on its own) outranks
exit 5 only when met strictly before the bound passed (rule 9.1). One met at that moment or after is named and logged
(rule 13.5), and the call still exits 5: the same command meets it again, before its own bound, and then it outranks.
A listing or build Jin first sees end after the bound passed is none of these: it is the bound's, as above, and
nothing is taken from its exit, so it names no fault. [answer]

10.4 Under `--within`, a file whose selected tests' stored durations add up to more than the time left is passed over
while another file that can run and fits is waiting. A test with no stored duration adds nothing: Jin never assumes
30 seconds for it. The time a file's last run kept for the file itself, which no test owned (rule 10.6), is added
once to that sum, so a run's start is counted once, never once per test and never not at all. [answer]

When no such file fits, the first launch of the call is still made if time remains, to the first file not yet run in
the launch order below, whatever it needs. Otherwise work is left for the
next call (rules 9.1, 10.3 and 10.5). A launch is the start of a test process. The call's first launch is spent by
the launch permit's first yes (rule 15.3), whether or not its process then started; launches and runs started still
count only processes that started. A build is none, its kept answer
included: a file whose build failed launched nothing, counts no run started, and leaves the first launch to the next
file, while its root ends as rule 11.6 says.

Every run, picked or wide (rule 7.8), launches the tests of the change in hand first. First the zones that hold a
changed file (every zone, when a shared zone holds one, rule 2.10), in `jin.toml` order, and within each zone the
tests whose own file is new or changed first. Then the zones visited for other reasons, in `jin.toml` order, then the
tests above the zones, again those whose own file is new or changed first. The order holds across the whole call,
from one zone's launches to the next. A file run that holds tests of the first group and others goes wholly into the
first group. Any other ordering Jin makes, such as by stored durations, moves a file run only within its group.
When no file is changed, as in a `--full` run of an unchanged tree, nothing goes first and the order is that of the
zones and their tests. Under `--within`, the check that a run fits is made per file run, the same for every group,
and a file run that does not fit is named as left (exit 5). The order changes no verdict: it decides only what a
bounded call reaches before its bound. [answer]

With or without a bound, the selected tests of one test file run in one process. The exception is a Cargo command
line too long for the platform (rule 10.9). A test is run alone only when its file's run gave no clear result for it,
or the file is listed in `[feedback] per_case`. Such a later launch of a file's tests (a test run alone, or a further
round of the same file) is a launch like any other under the bound: when it no longer fits the time left, it is
passed over and its tests are left for the next call, while other files go on. Only the bound having passed, being
told to stop (rule 10.10), a store that cannot take a result (rule 7.8) or a tool fault no launch can go around,
such as `no-temp-folder` (rule 8.6), ends every launch. A failed build ends its own root (rule 11.6), and launches
elsewhere go on. In the same way, a tool fault met at a launch of one runner, such as its test tool missing or
failing to start, ends that runner's launches, which would meet it again, and the other runners' launches go on: a
stop they find still outranks the fault (rule 9.1). [r61, r72, r88, r91, Bob]

10.5 A call under `--within` either makes progress or says truthfully why not. A call makes progress when it saves a
finished test or the whole listing of a root. Reading a kept listing is no progress, since an earlier call did that
work. What a call saves, it saves before it ends. The bound ends a call only when its cut left work: tests left,
roots not listed or work not yet known, as the bound line below names them; a cut that left none ends nothing, and
the call ends as its
finished work decides. When the bound, or a launch passed over (rule 10.4), ends a call that saved neither, `prove`
says so,
names how many runs started, and ends as the tool fault `no-progress` instead of asking to be repeated. Its slower
path is a longer `--within`, or none. It never says nothing was launched when something was. [r49, r88, Bob]

- **The bound's rule only.** A call a stop ended before the bound passed was not ended by the bound, since a stop
  outranks a tool fault (rule 9.1): it ends on its stop line (exit 1) and names no `no-progress`, whether or not it saved
  anything. A call told to stop (rule 10.10) exits 5 whether or not it made progress. A call that
  saved nothing, with a root fault met strictly before the bound passed, names both: `no-progress` among the fault
  lines, and the root fault as the last line (exit 4). A bound whose cut left no work ended nothing (the bound
  line, below), so it names neither the bound line nor `no-progress`, and the call ends as its finished work and its
  faults decide. A fault met at the moment the bound passed or after it, such as a store first found not
  ready then (rule 7.8), does not decide how the call ends (rule 9.1): it
  is named among the fault lines, and `no-progress` is the last line (exit 4). A call that saved something exits 5
  instead, with the bound line last and the fault named before it. A failed wait on a test process Jin first sees
  then is no such fault: it is the bound's, its tests are work left, and nothing is named for it (rule 15.3).
- **A bound and a signal in one call.** Whichever came first decides how the call ends. A signal at the same moment
  as the bound counts as after it, so the bound came first: the bound alone would have ended that call, and exit 5
  would promise a repeat that the same bound defeats (rule 10.3). A signal strictly before the bound
  passed makes it a call told to stop: exit 5, and no `no-progress`. A bound that passed first with nothing saved
  ends the call as `no-progress` (exit 4), with the line that says it was told to stop named before the fault lines.
  When both end a call that exits 5, the first met is the last line and the other is named before it. A bound whose
  cut left no work (the bound line, below) ended nothing, so it does not come first here: a signal after it makes the
  call one told to stop, exit 5, ending on its one told line, with no `no-progress` and no bound line. The same rule
  names what ended each test run, build, listing or git call the two cut: the bound when it passed first or at the
  same moment, the stop only when Jin was told to stop strictly before, so no part says it was stopped by one end
  when the other came first. [answer]
- **A launch passed over before the bound.** A call that ends having passed over a launch that no longer fit the time
  left (rule 10.4), while the bound had not passed, has no moment the work stopped: every fault it met counts as met
  before, ranks as rule 9.1 says, and outranks exit 5. The tests passed over are still tests left on the bound line,
  which then never says the bound passed, since it has not: it starts `the time left did not fit the tests left`
  instead, and is otherwise the bound line.
- **The bound line.** The line that says the bound passed is printed when the cut left any work (tests left, roots
  not listed, work not yet known), before any stop or fault lines, on exit 1, 4 or 5 alike, except where it is the
  line that ends the
  call: on exit 5 with the bound first, it is the last line, which says the work stopped before it was done, so the
  faults the call went around come before it (rule 9.1), and the default-base line just before it (rule 9.3). When
  the cut left none, there is no such line, and the call ends as its finished work decides. There is one such line
  per message. It names the work left
  once, in at most two kinds: tests left (their names, then their count), which holds every test the bound left
  unfinished, including the tests of a run it kept from starting; and roots not listed. Work the bound left that Jin
  cannot yet name as either, such as a call to git it cut before git named the change, or after every root was
  listed (rule 10.3), is said instead as how many tests are left being not yet known (rule 13.3), and the call ends
  exit 5 when it saved a listing or a result, else as `no-progress` (above). It counts no runs: a run is
  one file's test process (rule 10.4), and the tests left already name every test such a run holds. When no test
  run started, it says `0 test runs started`. How many runs started is the `no-progress` line's to say (above),
  whatever the count, so on a `no-progress` call the bound line leaves that clause out and the count is said once.
  The roots not listed are every root the call would have walked that the
  bound left unlisted, by name, in the order Jin lists roots: the one whose listing the bound cut and each it never
  reached. Those are the roots of every zone in the call's scope: under `--full` every zone (rule 5.5), and a zone
  visited for a stored result that is not a pass (rule 4.18) as much as one holding a changed file. A root of the
  repository node outside every zone is among them when the repository node is in the call's scope (rule 6.1), never
  under `--zone` (rule 5.2). A root that holds nothing in the call's scope (rules 5.2 and 6.1) is not one the call
  would walk, whether the scope comes from `--zone` or from the zones the change touches, and it is never named. A
  root whose whole
  listing this call saved is listed (rule 10.6) and is never named either. A root a failed build or a tool fault left
  unlisted is not work the bound left: its own stop or fault line names it (rule 9.1). [answer]
- **A bound that passes before the work starts.** When the bound passes before Jin starts the call's work, the call
  saved nothing, so it ends as `no-progress` (exit 4). Before `jin.toml` is read there is no work Jin can name, so
  there is no bound line. After it is read, the bound line names the roots the call would have walked, as roots not
  listed, as far as the call knew its scope when the bound passed. With `--zone`, that is the zone's roots. Otherwise,
  once git has named the change, it is the roots of the zones the call had placed in its scope from `jin.toml`, git
  and the store: every zone under `--full`, else each zone holding a file changed against `--base` or its receipt
  (rules 6.2 and 6.3) and each visited for a stored result that is not a pass, with the repository node's roots as
  the bound line says. A zone the call would have learned
  of only later, from Ting's reach, a declared `outside` file or a `caller_env` value (rule 6.2), is not named. Before
  git has named the change, the call has read `jin.toml` but cannot name its work as tests or roots, so the bound
  line says only that how many tests are left is not yet known (the bound line, above). [answer]

10.6 One test has a limit of 30 seconds, or the `[limits] test` that `jin.toml` sets (rule 2.8); a file run of
several tests has that limit for each. A test that goes past its own limit gets feedback that it is slow, whatever
its result. One whose failure the run had reported clearly keeps that failure as its result (rule 5.10); any other
is stored as its error. Either way the next call does not launch it again for the same code (rule 4.18). The
feedback is printed with the result and is never part of it (rule 13.2): it comes from the limit the test went
past, whether the run was stopped there or ran on to finish, and no stored row carries its text. It is printed only
in the call that ran the test and measured its own time (rule 13.6), among that call's findings, and is never saved
as a stored finding (rule 12.5); a later call that answers from the stored result prints none. A file run
of several tests whose tool lets it end itself at a test's limit or at the bound, as pytest's does, is given 5
seconds more to end and keep what finished. Past that, Jin stops it (rule 10.10). Jin never stops a test or a
build for being silent: a run that prints nothing and reads nothing for a while is ended only by its own limit, the
bound or a stop, and one silent past its limit went past its limit. [r52, r61, r88, answer, Bob]

- **A test's own time.** A test went past its own limit only where its own time was measured (rule 13.6), as
  pytest measures each test in its run. Where one process runs a file's tests and its tool gives no test's own time,
  as Cargo's harness does, the run as a whole has the test limit times the number of its tests. A run that ends
  within it judges no test as past its own limit, however its time splits. A share of that time is never a test's
  duration, and slow feedback names the file (rule 13.6). A run that reaches it is stopped there (rule 10.10). Its
  clear results stand, and each test with no clear result runs alone (rule 5.10), where its own time is measured and
  its own limit judged. [answer]
- **Only its own time is a test's duration.** A test's stored and shown duration is the time measured for that test
  alone, under every runner, and rules 13.6 and 13.7 judge only that. Time in a run that no test owns, such as the
  process's start and collection under pytest or Swift, or the whole of a run with no test's own time, is the file's.
  It is kept once with the file's run, never divided among its tests. The file's time is the run's wall time less
  every test's own time measured in that run, never below 0. A time measured for a test is that test's whether or not
  its result is kept, so it never counts as the file's. The wait for a watch's settle window (rule 12.2) is neither a
test's time nor a file's. [answer]

- **A build** has a limit of 6 minutes, or the `[limits] build` that `jin.toml` sets (rule 2.8), or the time the
  bound leaves when that is less. Which one ends it is named by what ran out: when the bound's end comes strictly
  before the build's own limit, the call has reached its bound (rule 10.3); otherwise each root it was building is
  the tool fault `build-timeout`, and the other roots go on (rule 10.13). A build Jin makes during listing is a build,
  on its own deadline, and so is the build Jin makes under Cargo before listing the roots it must build. Its compile
  is off the listing clock.
- **A root's listing time** is the time of the learn-calls Jin makes for it (its packages, its targets and their
  graph: `cargo metadata`, `swift package describe`, `swift package dump-package`), in listing or in a run, whether
  Jin lists the root or its tests are stored. The `cargo metadata` the build before listing makes is such a call.
  - A call that serves several roots, such as one `cargo metadata` for a workspace or one describe of a dependency
    several roots use, counts in full for each root it serves. A call made for one root counts only for that root, and
    a listing call charges the configured root that asked, so the targets of one root share its listing time.
  - A call that serves several roots is never cut at one root's remaining listing time: it runs under its own
    deadline, and its time is then charged to each root it served. A root waiting for a call that serves it shares
    that call's deadline and is charged its time in full.
  - Once a root's own calls pass `[limits] build` (6 minutes by default), that root is the tool fault
    `listing-timeout` (rule 10.13): its finished tests keep their results, and the rest are named under the fault, none
    pending without it. A root whose listing has timed out is not asked again in that call. The other roots, those the
    call did not serve, go on. A failed call that served several roots is named under each of them, and one answer, a
    failure included, serves a workspace for the whole call.
  - `--within` still caps every root by the clock (rule 10.3): a call cut by the bound is the bound, never a root's
    `listing-timeout`.
- **One workspace, several roots.** Under Cargo, a root's workspace is the one Cargo reports for it (the
  `workspace_root` of `cargo metadata` run at the root), for builds and listing alike. Jin never looks for it itself
  (rule 11.7). When one answer covers a workspace that several roots
  share, each root holds only the packages whose manifest lies under its own folder (the deepest root, when roots
  nest), in `init` and `prove` alike. A root gets the answer Cargo gives for its own manifest: a failure Cargo gives
  that root because of the workspace above it is that root's, and a root Cargo builds alone never takes the
  workspace's failure.
- **The doc tests' build.** Under Cargo, the doc tests of a package have a build of their own: the one their listing
  makes (`cargo test --doc --message-format json -- --list`). It is a build like the main one: traced and recorded as
  rule 11.8 says, in Jin's own build folder (rule 11.10), under the build limit above. The doc tests then run with
  the environment that build used, so they use what it built and traced. Since a package's doc tests are known only
  from that build, a package gets it when the call lists its doc tests: a package with a library in a zone the call
  visits (rule 6.1), and none outside them, so nothing builds the whole workspace (rule 11.3). A kept listing that
  answers (rule 11.6) is not made again.
- **When the bound or a signal cuts a listing.** Each root is listed or not listed at the end of the call. A root is
  listed when the store holds its whole listing: one this call saved, or a kept listing that still matches, read
  whole.
  - After the cut Jin still reads kept listings from the store, since a store read is no listing (rule 10.3). But it
    settles a match only from the store and what the call already holds: a root whose match would need a runner, git
    or Ting call after the cut is not listed. Those reads end at the `--within` deadline or at the store's 60-second
    read budget (rule 12.3), whichever comes first, and a root whose match needs a read past that is not listed.
  - A save that failed lists nothing. Every other root the call would walk (rule 10.5), of every runner, is not
    listed: its tests are work not done (exit 5), and none of them is a fault, a `listing-timeout` or left out.
  - The call names the roots not listed, and the tests of listed roots it did not run, as work left (rule 10.5). A
    fault met before the cut outranks exit 5 (rule 9.1), and the cut is still named, before the fault lines.

[answer]

10.7 `--jobs <n>` sets how many test files run at once in one call. The default is 1. It never sets how a build
compiles: Jin gives a build no jobs count of its own, so the tool picks, and the caller's own setting for that tool
holds. [r50, answer]

10.8 Jin does not look at the machine's memory or load, and does not wait for other `cjin` processes. How many run at
once on a machine is the caller's to limit. A make jobserver the caller passes is part of that limit: a program Jin
starts keeps open the jobserver files the `MAKEFLAGS` (or `CARGO_MAKEFLAGS`) it is given names, and no other file Jin
holds open. [r50, answer]

10.9 No size of repository breaks Jin. No query, command line or message grows with the number of paths, tests or
zones in a way that can fail. Every list handed to the database or to another program is sent in bounded batches or
as a table. The test names of one file's run are handed over inside that run (rule 10.4). Where a tool reads them
from a file, they go in a file (pytest). Where it takes several lists, they go in lists of at most 100 names (Swift's
`--filter`). Cargo's libtest takes one list on its command line. So a cargo file run passes module prefixes where
the tool's own listing shows they pick exactly the tests asked for, and otherwise every name, in one process, while
the command line fits the platform's limit, measured rather than counted.

- **What is measured.** The bytes of the command line, with the environment the run is given, against the limit the
  platform sets.
- **What stands in for the unknown part.** Part of that environment may be made only at launch: the variables Jin
  itself adds. An upper bound for that part stands in for it. The bound is never below what Jin adds, so it can only
  split a file early and never makes a command line fail.

Only a command line that would not fit splits the file into the fewest runs that fit, and the output says so. None of this caps the tests a run holds (rule
10.1), and no run is given a test it was not asked for. The acceptance suite holds a case with a zone of 2,000 paths
and a selection of 2,000 test files. [r47, r86, r91, creator, answer]

10.10 A stopped test leaves nothing running. When Jin stops a test, for its own limit or for `--within`, every
process that test started is ended before Jin exits, whatever tool started it and whatever process group it put
itself in. [r87]

A run that Jin stops at its own limit, at a deadline (rule 10.13), or at the bound is killed then, with every process
it started, on every path and every platform. Nothing asks it to end first and nothing waits after: its result is
already decided by what ended it, so a grace would only add time. Only a told stop (below) asks first. [answer]

Jin signals only a process it can show the run started: its process id together with its start time, as a record
Jin made during the run gives them (a read of the process table, or the trace's own record of the process). A process
id alone proves nothing, since once the process ends the system may give the id to another program, and ending that
program is a harm no later call can undo. A process Jin knows the run started but cannot prove in this way is never
signalled: the call names it once, as a process the run started that may still be running. [answer]

Jin stops its runs the same way when it is told to stop itself: on Ctrl-C (`SIGINT`), `SIGTERM` or `SIGHUP`, and on
Windows on Ctrl-C, Ctrl-Break or the closing of its console. [Bob, answer]

- **What it ends.** Every run in progress (a test run, a listing, a build, a call to Ting or git), with every process
  each one started, as for a test Jin stops. It launches nothing more.
- **What Ting runs on its own.** A process a call to Ting detaches to run on its own, out of the call's own process
  tree, is Ting's and not the call's: Ting keeps one server for each of its state folders, shared by every Ting client
  and ending itself when idle. Jin never ends it, on a stop as when the call ends on its own (rule 10.12), and never
  names it as left running. What is still in the call's own tree at the stop is ended as above. [answer]
- **What it keeps.** What finished is saved (rule 12.2), except under a `[watch]` mode other than `"off"`, where a
  call told to stop never settles and so saves nothing it ran; no receipt is written from a run it stopped. A test it
  stopped is not an error: it is left to run, and the next call runs it again (rule 10.3).
- **How it ends.** It says once, in one line, that it was told to stop and how many runs it ended, and exits 5, as a
  call `--within` stopped: the same command repeats the work. This holds whatever the verb, and however early the
  signal came: one message never holds two such lines.
- **What it ended is not a fault.** A run it ended (a call to Ting or git included) is counted among the runs it
  ended, never as a tool fault or a stop. A test that finishes failing in the grace is a failure kept (rule 4.21),
  not a run it ended, so the call ends on that stop, exit 1, with the line that says it was told to stop named before
  it. A stop or a tool fault the call met before the signal still outranks exit 5
  (rule 9.1).
- **What ends after the signal counts as ended.** A call to Ting or git that ends after the signal was received,
  however it ends (a signal, an exit code, an answer read within rule 10.12's grace, or a wait on it that failed), is
  counted among the runs Jin ended. It is never a tool fault, and Jin acts on no answer it gave. Every end counts by
  when Jin first sees it, never by when it may have happened: a test run's root process that exited before the signal
  but that Jin first sees exited at or after it counts as ended by the stop, as does an end of any run that Jin first
  sees at the moment of the signal. A test run that ends in the grace keeps what
  finished, as above: the results of its finished tests are kept (a failure is kept, rule 4.21), its exit code after
  Jin asked it to end judges no test, and the tests it was asked to run that did not finish are work left. Such a
  run is counted among the runs Jin ended when it left such a test, however its process ended, by a signal or by its
  own exit; one whose every test finished in the grace finished on its own and is not counted.
- **The first end reached decides.** A run can be ended by its own limit (rules 10.6 and 10.13), by the bound or by
  the stop. Whichever Jin reached first decides how that run ended, and a later one adds nothing for it: once a run's
  own limit has passed, it ended at its limit, and an exit Jin first sees after that is the limit's, not the run's
  own. So a run or listing that ended at its own limit is never also a run not kept (rule 12.2): a change the look
  at its end finds is not named for it, since its limit's fault already says how it ended and keeps nothing. When the stop and a run's own limit come at the same moment, the stop decides. Between the bound and the stop,
  rule 10.5 decides. When all three come at the same moment, the run's own limit decides: the stop counts as after
  the bound (rule 10.5), and a run whose own limit would not have ended strictly after the bound's end was not cut
  short by it (rule 10.6). For the wait on Ting, rule 7.7 decides each of these ties instead.
- **Listings and builds.** A listing or build that finished before the signal is kept by the usual rules (rule 11.6).
  One that ends after the signal is counted among the runs Jin ended and is not kept, however it ends. Its answer is
  a whole one or none, so only a test run's finished tests outlive the signal.
- **The grace** is 2 seconds from the first signal, and it is the whole wait.
  - At the signal, Jin asks every run to end (`SIGTERM` to it and every process it started), so a test can clean up
    after itself. On Windows Jin sends nothing at the signal: the grace still runs, so a test can finish, and what
    still runs when it ends is ended as a kill ends it.
  - When the grace ends, whatever still runs is killed.
  - No other wait is added after the grace, whatever the run, so a told stop ends within 2 seconds.
  - The grace never carries a run past its own limit (under `--within`, cut to the bound, rule 10.3). A run whose
    limit passes inside the grace is killed then; the stop came first, so it still ended by the stop, and its
    unfinished tests are work left, not errors.
  - A run Jin would have started after it was told to stop is not started: it is named as work left, and is not
    among the runs it ended. A program that started as the signal arrived is stopped as any other.
- **A second signal** while it ends them cuts the grace short: what still runs is killed at once, and then it exits.

10.11 What a test printed is bounded in a report. For each test whose output the report shows, it shows at most the
last 50 lines and at most the last 16 KiB (16,384 bytes) of that output, in the text report and in the `message` of
`--json` alike. It keeps whole lines, cuts inside a line only when the last line alone is longer than 16 KiB, and
never cuts inside a character. When it shows less than the whole output, one line before what it shows says how many
lines and bytes are not shown, for example `41,207 earlier lines (312,004,112 bytes) not shown`. The bound is on what
the report shows and on nothing else: the outcome is read from the whole output. What the store keeps is cut only as
rule 12.5 says. For a stored output that was cut when it was stored, the not-shown line adds `, and <n> characters
cut when it was stored`. [answer]

The same bound holds for a why that carries what a test printed (rule 9.6, a pytest error's last line, say) and for
a listing's diagnosis (rule 11.6), in the text report and in the row's `why` in `--json` alike. [answer]

10.12 A program that has exited never keeps Jin waiting for its output. Jin reads what a program it starts prints (a
test run, a listing, a build, a call to Ting or git) until that output closes. A process the program left running (a
daemon, a background helper, a server a test started) can hold the output open after the program has exited. So once
the program has exited, Jin reads its output for at most 2 seconds more, and under `--within` no later than the bound
(rule 10.3), then stops reading.

- **The answer.** What was read by then is the program's whole output (rule 10.11), and with its exit status it is
  the program's answer, read as if the output had closed there. A test's outcome is read from it, and a listing, a
  build or a call is judged by it as by any other.
- **Its input too.** The 2 seconds after a program exits cover everything Jin still waits on for it: reading its
  output and handing it the rest of its input, in one grace. Input the program has not taken by then, when it exited
  0, is a call that did not read all it was given, and is answered as that; a program that exited otherwise answers
  with its own output. No run ends as stopped, slow or timed out because its output stayed
  open: the program has ended, so this is no limit on it (rules 10.1, 10.2 and 10.6).
- **What came later.** Whatever is written to that output after Jin stops reading is not read and not kept.
- **The process left running.** Jin does not stop it for holding the output. Rule 10.10 ends processes for a test
  Jin stops.
- **A process left running never changes the answer.** Whether or not it held the output, a test's outcome, a
  listing and a build are judged only by what was read and the exit status. A process left behind never makes a test
  pending, a listing pending or a build failed.
- **Jin removes what it started.** When a test run, a listing or a build that Jin traces ends on its own, Jin ends
  every process it left running, once its output has been read, as rule 10.10 ends them for a test Jin stops. This is
  not said: only a process that held the output is named, on the line below. A git or Ting call is not traced, and
  what it leaves running is left.
- **What is said.** Each call says it in one line. The line names, once each, the programs whose output was held open
  after they exited and the processes that held it, by program and process id where the system tells which process.
  It says that what came later was not read. A listing or build that is the bound's (rule 10.3) gets no such line:
  its exit is not judged, and its output was read only up to the bound, not for the 2 seconds after an exit.

[creator, answer]

10.13 Every wait has a deadline. Past it, Jin takes the slower path the table names, and never waits on. Where the
wait is on a program Jin started, Jin stops that program with every process it started (as rule 10.10 does for a
test). Output read after a program exits is the one exception (rule 10.12): that program has already ended. Under
`--within`, each deadline is cut to the time the bound leaves (rule 10.3), except the settle window below.

| What waits | Deadline | Past it |
| --- | --- | --- |
| A test, or each test of a file run | 30 seconds, or `[limits] test` (rules 2.8, 10.6) | The test is stored as its error, unless the run had reported its failure clearly, which stays its result (rule 10.6); either way the feedback names the limit and the `[limits] test` line that would give it more. |
| A file run that ended itself at a test's limit or at the bound | 5 seconds (rule 10.6) | Jin stops it, with every process it started (rule 10.10). |
| A build, or a root's listing time | 6 minutes, or `[limits] build` (rules 2.8, 10.6) | That root is the tool fault `build-timeout`, or `listing-timeout` for a listing; the other roots go on. The slower path is a longer `[limits] build`. |
| Jin's own work recording one test run (hashing what it covers, attributing reads) | 60 seconds (rule 12.3) | That run's tests keep no result and are named once, `Jin could not record this run in time: <step>`; the call launches the rest and ends as the tool fault `record-timeout` (exit 4) unless a found failure exits 1 first. The save itself is one store write, timed as below. |
| Ting's first answer, and each later question | 10 seconds, and 60 seconds (rule 7.7) | Ting is not ready: the one Ting wait of rule 7.8 goes on, then the call stops as the tool fault `ting-not-ready` (rule 7.7). |
| `prove`'s one wait for Ting to be ready | 300 seconds, never past `--within` (rules 7.7, 7.8) | The tool fault `ting-not-ready`, nothing run. |
| `init`'s wait for Ting to catch up | 30 seconds (rule 7.7) | The tool fault `ting-not-ready`. |
| A program's output after it has exited | 2 seconds (rule 10.12) | What was read is its whole output. |
| The report of the mark that closes a run's reports, with `watch = true` (rule 2.8) | 5 seconds (rule 12.2) | The run is not kept: its tests are left to run, and the call exits 5 on the line that names the late reports, unless something outranks it (rule 9.1). It is never `cannot-watch`, since the next call may get its reports in time. |
| The settle window after a call's last run or listing, with a `[watch]` mode other than `"off"` (rule 2.8) | `settle_ms`, 1000 ms unless set, one deadline per call (rule 12.2), never cut by `--within`: a call the bound ended waits it out after the cut, so it may end up to `settle_ms` past the bound | Jin judges the call's runs and listings on the reports it has taken. A later report is not taken and ends nothing; there is no late line. |
| A call to git | 60 seconds | The tool fault `git`, naming the git command. The slower path is the same command once git answers. Two calls are not this: when git does not name the live folders and branches, `prune` ends as `store-not-ready` and removes nothing (rule 9.29), and the prune a saving call makes prunes nothing and is never a fault (rule 12.5). |
| Reading the store | 60 seconds altogether in a call, then one more window, up to 300 seconds altogether with the first (rules 7.8, 12.3) | The store is not ready for the rest of the call: the tool fault `store-not-ready` (rule 7.8). |
| One write to the store | 60 seconds | The same (rule 12.3). |
| Checking stored results, receipts and listings against the folder before the first launch, a listing's walk of the folders under its root included (rule 11.6) | 60 seconds of checking altogether in a call | Every result, receipt and listing already confirmed stands, and is used as if the check had finished: the check is never thrown away. Only what is not yet checked is missing, for the rest of the call: its tests run fresh where they are picked, a test whose unchecked newest result is or may be a failure, error or dispute is picked (rule 6.7), no receipt answers from it (rule 12.3), and a listing not checked is made afresh. Nothing checks it later in the call; the next call checks it afresh. The run goes on. The output says once how many stored results the call had to check, how many were checked, the seconds of checking this deadline counted, and which node and level the check had reached. Each time this deadline is reached it is written to the fault log as `check-deadline` (rule 13.5), and the exit code does not change. The acceptance suite holds a case with a store of 100,000 results whose check ends without reaching this deadline. Three readings are not part of this check and are never cut short by it: the declared `outside` files read as they are now (rule 8.2), since every check and every new result is compared against them; the look for gone files and gone tests a listing makes when it failed (rule 11.6) or was not kept because a file changed while it ran (rules 11.1 and 12.2), since it runs only after such a listing and what it finds can decide the exit or which tests are named as left; and, under a `[watch]` mode (rule 2.8), the look for the folders links lead to from each root the call will list (rule 12.2), since a folder it missed would go unwatched. None of them is a wait (rule 15.10), so none has a deadline of its own; `--within` bounds them as it bounds the call. |
| Writing the answer to standard output | 60 seconds altogether in a call, whatever `--within` says, since the work it bounds is done | The tool fault `output-blocked`, unless a stop outranks it (rule 9.1). Jin stops writing, and says so once on standard error and in the fault log (rule 13.5). Results are saved as each run ends, or under a `[watch]` mode when the call settles them, before it writes its answer (rule 12.2), so the same command answers from them without running the tests again. A reader that closes its end is not this: Jin stops writing and exits as the call would have, with no fault, as when the answer is cut short by `head`. A stop signal while writing is rule 10.10's stop. |
| The whole call | Only `--within` (rules 10.1 to 10.3). Under a `[watch]` mode other than `"off"`, a call the bound ended goes on for up to `settle_ms` after the cut, to settle what finished (rule 12.2) | Exit 5, or the tool fault `no-progress` (rule 10.5). |

[Bob]

10.14 State that a dead process left never counts. Every mark Jin leaves that says work is in progress (a build
folder another `cjin` holds, a cache copy being made, rule 11.10) names the process that made it: its process id and
when it started. A Jin that finds such a mark checks that process. When it is gone, or the id now names a process
that started later, the mark is stale: Jin clears it, removes what that process left half made (a cache copy never
moved into place), and goes on as if the mark were not there. Jin never waits on a stale mark, and goes around a
live one by the path its rule names. [Bob]

The id names a process that started later only when that process's start time is more than 2 seconds after the one
the mark records. Within that it is the same process, and the mark is live: a start time read again can differ by
rounding, and reading a live run as gone would remove its work, a harm no later call can undo, while the other error
only leaves the mark for a later call. This margin is for marks alone; which process Jin may signal is rule 10.10's.
[answer]

A temporary folder Jin makes for a run (a scratch home for a test, a trace's scratch folder) is such a mark: its name
carries Jin's own prefix, the process id and the start time. A later call that finds one under the temporary folder
that holds it removes it once that process is gone, as rule 11.10 removes a working folder whose run is no longer
alive; a folder without Jin's prefix and that mark is never Jin's to remove. [answer]

A lock the system holds for a process, such as a file lock, is a mark that checks itself: the system drops it when
the process ends, so taking it is the check, and it needs no process id or start time beside it. Such a lock is the
mark only when nothing reads the lock file's presence or contents as work in progress. A Jin that takes a lock a dead
process held still removes what that process left half made. [answer]

A marker file written, read and removed only while its writer holds such a lock does not mark work in progress. An
example is the `FILLING` file in a cache or build folder being filled. A Jin can only see the marker after it has
taken the lock, and taking the lock proves the writer has gone. So the marker means only that something was left half
made, and it needs no process id or start time. A Jin holding the lock that finds such a marker clears it and what was
half made, then goes on. A marker written or read without the lock is a mark under this rule's first paragraph.
[answer]

## 11. Runners and languages

11.1 A runner lists the tests of its tool and runs the ones Jin selects. Jin runs Cargo, pytest and Swift. Jin
does not aim to stay compatible with earlier versions: it adds no alias, fallback, migration or test that exists only
for an earlier Jin. The rules that read data an earlier Jin left (rules 4.8, 4.13, 4.23, 12.3 and 12.5) are there so
that data never answers wrongly while it is kept. None of them converts it: what Jin cannot read as written is missing
(rule 12.3). `old-config` (rule 2.9) only names a Jin 1 file and prints how to move it. [Bob, creator]

A listing, or the build it needs, during which a file it read or is built from changed is treated as such a run is
under rule 12.2. It is not kept, its root is listed again at the next call, and the call exits 5. It is never a
listing fault, and the change says nothing about the code. A listing Jin does not trace, such as a Cargo test
program's own listing (its build is traced) or a Swift listing (rule 11.5), read the files its kept listing rests
on: those are the files Jin looks at again when it ends, compared as rule 12.2 compares a run's. [answer]

A runner lists what its tool collects when it is run as usual over the runner's roots, and nothing more. A file the
tool's own configuration keeps out of collection is never listed, even when Jin lists that file alone. Under pytest
that is the `collect_ignore` and `collect_ignore_glob` of a `conftest.py`, the `python_files` patterns,
`norecursedirs`, and `--ignore` in its options. Such a file is not a test file (rule 3.3).

[design, r54, creator]

11.2 Other languages are added one at a time, each as a complete runner that passes the runner contract suite and a
fixture repository in its language. [r54]

11.3 Only the packages of the selected tests are built. Nothing builds the whole workspace. [r42]

11.4 Only documented options of a test tool are used. Where a tool cannot build less than all its test targets by a
documented option, Jin lets it build what it needs and says so once, as a cost. [r60]

11.5 Jin never switches off another tool's protection in order to trace, and never runs a substitute for a program
in order to trace it. Where a test tool cannot be traced as it normally runs (SwiftPM starts its own sandbox), Jin
runs it untraced, as the tool is normally run.

A Jin that runs inside another Jin's trace, as when a test runs Jin, leaves the enclosing trace in charge: in every
process it starts, the enclosing tracer holds the hooks, and the inner Jin sees what that tracer records. The outer
Jin's answers rest on its trace, so the inner one never takes it away. A test of Jin's tracer therefore proves the
tracer that encloses it: it proves a tracer change only when the Jin running it is built from the same code.

A program a test starts that the repository does not build, such as `cp`, `mkdir`, `rm`, `clang-stat-cache` or any
other system tool, is watched by its arguments only, never by tracing what it does inside (Bob, 12-19). Every
existing repository file its arguments name counts as an input of that test: an argument, or the part of one after its
first `=`, names a file when, read as a path from the folder the program starts in, it is an existing file inside the
repository. Each such file counts as a read the test made, under the rules for any read (build output and Jin's own
state are passed over, rule 11.8). What else it reads, and what any process
it starts reads, goes unobserved: no fault in the tracer, never named as one, and never a reason to hold its test.

An interpreter is the exception to what its arguments tell (creator, 12-26). A program the repository does not build
that runs code it reads from files, known by its name (`python` or `python3` with any version after it, `node`,
`ruby`, `perl`, `php`, `sh`, `bash`, `zsh` and `dash`), reads more than its arguments name: a module it imports, a file
a script sources. It is still never traced. A test that starts one has inputs nothing tells: its result covers every
file the repository tracks, as below, and Jin names the interpreter with `inputs not known` as the reason. Only the
tests that ran in the process that started it are widened: where a file's tests share one process (rule 10.4), Jin
cannot tell which of them started it, so each of them is widened and named, never a test of another launch. A file
listed in `[feedback] per_case` runs each test alone, so only the one test is widened; the line naming the
interpreter says so when the file is not listed. The test tool's own run is not such a start (below). A launcher
that only starts the interpreter it stands for, such as the `python` in a Windows virtual environment's `Scripts`
folder, is that interpreter: the interpreter it starts is part of its run, never a start of its own. Started as the
test tool's own run, it is that run, traced; started by a test, it is one interpreter start, widened once.

A program the repository builds is one whose file lies under a build folder: one that a build Jin ran for a listed
root writes (rule 11.7), or build output as rule 11.8 names it (`target`, `.build`). Every other program a test starts
is one the repository does not build. The test tool's own run, which Jin starts, is not a program a test starts: it
is traced as this rule says.

The same holds for a program the system protects from tracing. On macOS that is a program whose signature keeps the
tracer out, so that it could be traced only by taking away that protection. Jin meets it in four forms:

- **A program of the system's own,** in a folder the system protects (`/bin`, `/sbin`, `/usr` but not `/usr/local`,
  and `/System`), such as `cp` and `true`,
  or signed as one of the system's own programs (the platform flag in its signature) wherever it sits, which never
  loads the tracer, whatever else its signature grants.
- **Entitlements the system guards,** as with `/usr/bin/ssh-keygen` and `codesign`.
- **The hardened runtime.** A program signed with it, which the tracer could not be injected into, such as the
  `xcodebuild` of an Xcode beta, or Homebrew's `dart`, signed with the hardened runtime and no grant for the loader's
  environment variables.
- **Library validation.** A program whose signature asks the system to load only libraries signed by the same team
  or by Apple, which the tracer could not be injected into, such as an `xcodebuild` signed with that flag alone.

Jin tells these forms by the program's folder and its signature's flags: a system folder or the platform flag, the
hardened runtime flag, or the library-validation flag. It reads no entitlement's value, so a hardened program is
protected whatever it grants. Guarded entitlements are met on programs of the system's own. How a traced copy of the
program went (one Jin could not prepare or start, one that did not load the tracer, or one whose program changed
during the run) never changes which it is.

A process that a protected program starts, directly or through processes it started, belongs to that program's run.
When the tracer does not see such a process, whatever reason it gives, the process's reads are that program's
unobserved reads: no fault in the tracer, never named on its own, and never a reason to hold its test.

A tool's own sandbox is the same case. A process that such a sandbox keeps the tracer out of goes unobserved,
whatever program stands above it: no fault in the tracer, and never a reason to hold its test. SwiftPM runs each
package's manifest program in its sandbox, through `/usr/bin/sandbox-exec`.

A program or process the tracer could not see for any other reason is a fault in the tracer. So is a program the
tracer could not be injected into whose signature does not keep the tracer out, when no protected program started it
and no tool's sandbox holds it. A fault in the tracer never holds its test back either (house rule 3): the result is
kept, and the program is named with the reason the tracer gave, such as `ReadLost`.

This holds for every program Jin traces, the steps of a build included, and for a trace that fails as a whole.

- **A build whose trace lost reads** is used. Its tests run, and their results are kept. Jin names the program with
  the reason the tracer gave. What the tests are built from is what the trace did see.
- **A compile missing from the trace,** where the build tool says it compiled a unit but the trace holds no compiler
  for it, is a fault in the tracer unless the trace shows a protected program or a tool's sandbox in that build. The
  compile is absent from the trace, so Jin cannot see what started it, and one seen in the build is taken to have
  started it. Other unseen programs in the same build do not explain it. The build is used either way, explained or
  not: the fault is named, and never ends the build. What that unit is built from is what
  its compiler wrote down that it read: the dependency file (`.d`) it wrote beside its output (rule 4.13). Jin names
  the compiler, with `no compiler trace` as the reason.
- **A tracer that cannot start, or a trace Jin cannot read,** is a fault in the tracer for every program of that run
  that ran or may have run; a run that never started has no program the tracer missed, and none is named. A trace
  folder Jin cannot make, where the test's scratch home was made (rule 8.6), is a tracer that cannot start. The run
  goes on untraced, as a tool Jin cannot trace does, and is never started again. Jin names the fault as feedback
  (rule 13.2), and the fault log writes it with its slower path, `untraced` (rule 13.5). It never ends a call.
- **A tracer the system does not let trace** is the system's protection, not a fault in the tracer. The run goes on
  untraced, as above, and is not named as a fault.
- **A program whose inputs nothing tells** is one that the repository builds and that a test is, or that a test
  started, when neither its compiler's trace nor its dependency file (`.d`) is there to say what this build of it is
  built from. Cargo removing the dependency file is one cause. A dependency file Jin cannot read (rule 4.25) says
  nothing either, so it is the same case: the build is used, never ended by it. A program Jin had seen before is no exception: what an
  earlier build of it was built from says nothing about this one. The test's result is kept, failure or pass. This
  is the case where no run would tell (rule 12.2). Where a second run would tell what a newly discovered program is
  built from, the first run supplies no pass, whether or not a cut follows it: its failure is kept (rule 4.21), and a
  test whose second run the bound or a stop prevented is work left (rule 10.3), never a result with inputs not known.
  A run that also started a program whose inputs nothing tells is the exception: its result is kept covering every
  tracked file, as below, and runs no second time, since a second run could only narrow that cover.
  Jin takes the result kept where no run would tell to cover every file the repository tracks, so any change to the
  repository makes it stale, and Jin never keeps it against inputs it does not know. Jin names the program, with
  `inputs not known` as the reason. A doc test's
  program is one rustdoc builds and throws away, so Jin names the doc test by its id instead of a path that is not
  there. A later build that
  Jin sees, traced or with its dependency file, tells what the program is built from, and from then on the test's
  result covers what it covers as usual.
  - A pytest run whose traced root process recorded no read of the test's own file is the same case: a trace that
    missed that read has missed the run's reads. Its result is inputs not known and covers every file the repository
    tracks, as above, and the run is named once as a fault in the tracer. When the tracer already names that root
    `ReadLost`, that line names it and no second line does; the result is still inputs not known. A run whose root
    did record its own file's read and lost others is the same case: its result is inputs not known too, since a
    fixture file such as `conftest.py` is read at every run. A root the tracer did not see, such as a protected
    program, is not this case.
  - Such a result also carries every declared `outside` file, as an untraced run does (rule 8.5).
  - It also keeps the names in every folder of the repository. Those are found by the walk a listing keeps for the
    folders under its root (rule 11.6), with the same folders passed over. So a file or folder added anywhere makes
    the result stale, in a folder that holds no file git tracks too. Build output and Jin's own state folder are passed
    over (rule 11.8), so a build never makes it stale.
- **None of these is ever a tool fault that ends the call, or a refusal** (rule 14.6).

The test runs as usual and its result is stored; only the reads the tracer did not see go unobserved. It is never
held back, and never left without a result, for any of these reasons. No stored result holds a test back: a test an
earlier Jin held back, for one of these reasons or any other, is held no longer and runs at its next selection, as a
test left to run does (rule 12.2). What such a test covers comes from what it is built
from, from Ting, and from the reads that were observed. Each call says it once, one line per cause, whichever
runners met it: one line naming the test tools that ran untraced; one line naming each protected program and each
tool's sandbox once; and one line naming each program the tracer could not see through a fault of its own, with the
reason it gave and the tests whose results stand without those reads, or, for a listing, the root it was listing.
[r59, answer, creator]

11.6 Tests that cannot be listed are unknown, never absent. When a root's tests cannot be listed, `prove`, `proven`
and `--plan` say why and never print "no test" for it. They go on with the other roots, and a node whose tests are
in that root does not hold. Why it cannot be listed decides what it adds to the exit, below. Rule 9.1 orders that
with everything else the call met, so a test that failed in the same call makes it a stop (exit 1) even where the
listing's reason is a tool fault, and the fault is still named. [r78, Bob]

A node that does not hold for this reason still runs what it picked in the roots that were listed, and their results
are kept as usual; `--plan` lists them too. Its tests in the root that cannot be listed are not known, so no other
test can be told apart from them as built from that root or not, and none is left out on that guess: unknown is
never absent.
[answer]

- **Its build fails.** That is a stop (exit 1), with the build's errors (bounded as rule 10.11 bounds a test's
  output).
- **A signal ended the build or listing.** A signal Jin did not send is the build failing, as above, with `signal
  <name>` as the cause (rule 4.24). A signal Jin sent ends it as the rule that sent it: the build limit
  (`build-timeout` or `listing-timeout`, rule 10.13), the bound (work left, rule 10.3) or a stop (counted among the
  runs Jin ended, rule 10.10). Once Jin was told to stop, whatever ends a build or listing after that counts as ended
  (rule 10.10), a signal Jin did not send included. In the same way, a build or listing that Jin first sees end after
  the bound passed is the bound's, work left (rule 10.3), whatever ended it, a signal Jin did not send included.
- **The tool is missing.** That is the tool fault `tool-missing`, naming the tool. The slower path is the tool
  installed, then the same command.
- **The listing passed its deadline.** That is the tool fault `listing-timeout` (rule 10.13).
- **The listing ends well but not whole.** A listing the tool says ended well, yet whose list and count disagree
  (fewer tests listed than the tool counted, or more), or that Jin cannot read whole, is the tool fault `listing-incomplete`, in every verb (rule 9.13 for
  `init`). Jin cannot read it whole when the count is missing or is no number, or when a line Jin's own listing
  writes cannot be read, such as a file the tool could not collect: then Jin cannot tell its tests are all there. No test or build failed,
  so it is never a stop (rule 13.1), and like any listing that ended in a tool fault it is never kept. It is never
  exit 5 either, since the same command would list the same way.
- **The listing fails for a reason Jin cannot name.** That counts as its build failing: a stop (exit 1), with what
  the tool printed, bounded as rule 10.11 bounds a test's output. It is never exit 5, since the same command would
  fail the same way. A listing the bound cut is no failure either: its root is not listed (rule 10.6), and the call
  ends as rule 10.5 says for any bound, exit 5 when it saved a finished test or a root's whole listing, else
  `no-progress` (exit 4). A listing the cut left partial is never saved as a whole one. [answer]

- **One file the tool cannot collect does not make its root unlistable.** Under pytest, a module that fails to import
  is such a file. It is named once, with what the tool printed for it (bounded as rule 10.11 bounds a test's output),
  and the rest of the root is listed and runs. The file's tests are unknown, so its node's receipt is partial (rule
  4.6). When the call would pick the file (it is new or changed, Ting reaches it from a changed file, or a wide run
  covers its zone; rules 6.4 and 7.8), its tests cannot be built: the call ends as for a test in error (exit 1), with
  what the tool printed. Otherwise the file is left out, and the exit code does not change. This is a file Jin can
  read. When the tool names a file it could not collect and Jin's look finds that file unreadable, it is no listing
  fault and never makes the call exit 1, picked or not: it is named once as unreadable, with no tool output (rule
  4.25), its tests are unknown, its node does not hold, and the rest of the root's listing stands. One root can hold
  both kinds: each file is named once by its own kind, and a picked file Jin can read still ends the call exit 1. A
  fault the call met before any test launched, such as one placing the listed files (rule 7.7), launches nothing, and
  the call ends exit 1 on that file's line, with the fault named before it (rule 9.1).
- **A failed listing names the files that are gone.** When a root cannot be listed, Jin looks through the listings
  it keeps for that root for files that are no longer there. That root is the configured root that could not be
  listed, never the folder a walk was in. Every listing Jin keeps, a failed one included, answers for its own root
  alone: a root nested in it, or one it is nested in, is a root of its own, whose kept listings never answer for it,
  and this look never reads them. A listing's own root is the deepest configured root of its runner that holds the
  path it listed: a listing of a folder inside a root that is no configured root of its own, such as one zone's part
  of the root, is that root's listing. Within its root it answers only for the folder it listed. A failed one answers
  for any later listing of that root that would hold that folder, the whole root or another zone's part around it,
  and for no folder it did not list: another zone's part beside it is listed on its own. So the look reads, of the
  listings kept for that root, each one whose folder holds the folder that could not be listed (or the file that
  could not be collected, below), from the root itself down to that folder, and names each test once however many
  of them list it. A root that lists with files the tool could not collect
  (above) gets the same look for the tests of those files, since a source that is gone is one reason a file cannot
  be collected (rule 6.8): each such test is named as below, beside its file's own line, and the exit is what that
  file decides. It names each test those listings list that is
  recorded, at its newest code, as reading one or as listing a folder on its path, ignored
  tests included, saying to delete the test or point it at the new file. When the newest code's reads cannot be
  answered, every reader those listings list is named. A reader in another root is named by its own root's look.
  That look asks only whether each such file is there. It is not part
  of the check before the first launch, whose 60 seconds never leave a gone file unnamed (rule 10.13): what it
  finds can decide why the root cannot be listed, and so the exit.
- **A failed listing is kept only with the reads Jin saw it make.** A listing that ran untraced, or whose trace has a
  fault in the tracer (lost reads, a missed program), is one whose reads Jin did not see. A protected program or a
  process a tool's sandbox holds is not: its reads go unobserved as rule 11.5 says, it counts by the files its
  arguments name, and the listing is kept with what was seen. A failed listing whose reads Jin did not see, or
  that ended in a tool fault (a tool that is not installed, a listing past its deadline), or that a signal Jin did not
  send ended, a build it needs included (a stop with `signal <name>` as its cause, as above), is used for its own call
  and never kept. In its own call it outranks any listing Jin keeps for that root: the kept one never answers for a
  root this call could not list. What made it fail can lie outside every file Jin could compare, so no file being the same shows that
  it still holds: kept, it would go on answering after the tool was installed.
  - **A Cargo build that fails is kept,** in `prove` and in listing, unless a signal Jin did not send ended it, it
    read a file git does not track (below), or Jin saw it read no file that could make it stale: no file of the
    repository and no declared `outside` file (rule 8.1). A tool's own program, an interpreter or a package outside
    the repository never counts, and neither does a path git does not track under the build output (`target`,
    `.build`, `.swiftpm`; rule 11.8): it is never an input, so it can never make the build stale, and it is no read
    of a file git does not track either. With no such read to compare, nothing could ever show it stale. Each way it is still
    a failed build: a stop, named with its errors.
    `init` builds Cargo untraced and keeps nothing.
    Jin traces Cargo's builds (rule 11.8), so it saw what the failed build read,
    and the listing is kept with those reads. A compiler that changes later never makes it stale, as with any result
    (rule 8.1).
  - **A Cargo test program whose `--list` fails** after its build succeeded is never kept, whatever its harness.
    The program was built, so its build's reads did not decide the failure: what fails then fails as the program
    runs, on what Jin runs untraced and did not see, such as a library the system loads, the environment, code that
    runs before `main`, or a `harness = false` target's own `main`. The failure is used for its own call; the next
    call builds, which Cargo finds already done, and lists again.
  - **A pytest listing that fails is kept the same way,** in `prove`, in listing and in `init`, with the same three
    exceptions. Jin traces pytest's collection, so it saw what the failed listing read. A trace that lost reads or
    missed a program keeps it out, as for any listing (below).
  - **A Swift build that fails is never kept.** SwiftPM builds untraced (rule 11.5), so Jin did not see its reads.
- **A listing answers only where what it read is the same.** A listing Jin keeps, failed or not, answers in a folder
  only where every file it was seen to read is the same there, as a stored result does. Otherwise its root is listed
  afresh. When a kept failed listing and a kept listing that ended well both answer for the same folder, the failure
  answers, whichever is newer, as a stored failure answers first for a test (rule 4.18). Two answers from the same
  files mean the listing depends on something Jin did not see, so the one that ended well proves nothing. A listing that read a file git does not track is used for its own call and never kept, and the file is
  named once. So is a listing whose trace lost reads or missed a program, and one that started a program whose inputs
  nothing tells (rule 11.5): its tests are known and run in this call, and it never holds the root back. It did not
  fail, so it is never a failed listing. But Jin cannot tell what else it read, so it never answers a later call: the
  program is named, and the next call lists afresh. A listing that finds no test program where the build said it
  made one is the tool fault `build-output-missing` for that root, as a run is (rule 13.1). `proven` lists nothing (rule 9.7). Where a kept failed listing answers, it says why, as above. Where no
  kept listing answers, it says the root's tests are not known because no listing is kept for this code, with no
  failure text, and nothing else changes: a node there holds only by a receipt that matches its code.
- **A listing also depends on the folders under its root.** Beside what the tool was seen to read, Jin keeps the
  names in each folder under the root, so a file or folder added anywhere there lists the root afresh. That walk
  passes over Jin's own state folder, a path git does not track that rule 11.8 sets aside, Python's caches
  (`__pycache__` and `.pytest_cache`), and a folder whose name starts with a dot and that holds no file git tracks,
  such as `.venv` or `.mypy_cache`; a file whose name starts with a dot never is. Whether a name is such a folder goes
  by the latest kind Jin saw for it in the call, from the walk, a report or a look (rule 12.2): a report that gives no
  kind changes nothing, and a name made and gone during a run before Jin saw its kind is no such folder. The other
  names here are passed over by their name or path, whatever they are. The walk only adds to what the tool was seen
  to read: a folder the tool read is
  among its reads whatever its name.

[creator, answer]

11.7 A Swift runner root is one Swift package. `init`, listing, building and `prove` all use the `Package.swift` at
the runner's root. A nested `Package.swift` is a package of its own only when `jin.toml` lists its folder as a root.
[r82]

A Cargo root is the folder of one package, whether or not that package is a member of a workspace (a member is
listed and built at its own manifest, `--manifest-path <root>/Cargo.toml`, though Cargo builds it in its workspace),
or a folder that holds packages of a workspace: it stands for each
package of that workspace inside it, as `init` writes it and `prove` reads it (rule 9.17). A folder of packages may
have a `Cargo.toml` of its own (a workspace, one with only a workspace table included) or none, as `crates` under a
workspace `Cargo.toml` at the top of the repository. A folder with none is listed by asking Cargo, from that folder,
which workspace it belongs to, as Cargo finds the workspace of any member. Jin itself never looks above a root for a
`Cargo.toml`. A Swift root stays one package, as above.

A Cargo or Swift root that holds no package is the tool fault `no-package` for that root. "No package" means, for
Swift, no `Package.swift` at the root, and for Cargo, no package at the root and none inside it that its workspace
lists, where Cargo finds a workspace for it at all. The fault names the root and the file it lacks, and the other roots
go on, as with a build that passes its deadline (rule 10.13). A root that a sparse folder leaves out is not this case:
it is left out (rule 4.9). Nor is a listed package that sits under a workspace which does not list it among its
members, so that Cargo refuses to list it: that is a listing that fails, which counts as its build failing (rule
11.6), a stop with what Cargo printed. The repository's manifests are its own code, and `cargo test` there fails the
same way. [answer]

A Cargo test target that names `required-features` its package does not turn on by default is not a test target of
the run, as `cargo test` with no feature options leaves it out. It is not listed, built or run, and it is never a
fault. Jin uses no feature options of its own: the repository's defaults decide what its tests are. As with ignored
tests (rule 6.9), a test left out this way is never a test with no result, and no receipt counts it.

- **The line.** The output says once per call how many test targets were left out this way, on one line that names
  every such target, whether or not a declared file lies under it: `1 test target was left out` or `N test targets
  were left out`. A declared file under such a target is named on the same line as one that may be in one of them. A
  target whose root file is at the repository's top covers only the files at the top.
- **Only what this call knows.** Jin keeps which targets were left out with each stored listing. A listing stored
  before Jin kept this does not answer, and its root is listed again before its tests are placed (rule 11.6). The
  line counts only roots this call listed, or answered from a stored listing that still answers. A root whose listing
  failed is named by its own listing failure, never from a stale stored listing: that listing describes other code,
  and the failed root already says its tests are not proven. [answer]

A root's `Cargo.lock` is the one Cargo uses for it: for a member of a workspace, the workspace's, in the folder Cargo
reports as its workspace root. Jin never edits a repository, so where git tracks a root's `Cargo.lock`, every `cargo`
call Jin makes for that root takes `--locked`. A lock file Cargo would have to change is the tool fault `lock-stale`,
with the slower path `cargo update --workspace --manifest-path <root>/Cargo.toml`, then a commit of that
`Cargo.lock`, then the same command. A root's lock file that git tracks counts as tracked even when it is gone from the folder: Cargo would have to
write it, so it is `lock-stale`. A lock file git does not track, or none, takes no `--locked`: Cargo may write one
there, and that edits no file git tracks. `cargo metadata --no-deps` takes `--locked` whatever
the lock file's state: it neither reads nor writes one, so the flag changes nothing there. [answer]

Jin runs `cargo` only at a root `jin.toml` lists or a package such a root stands for, never in another folder of the
repository. A program the repository
builds that a test starts is built from a listed root whose dependency graph holds its package, whichever root that
is. Where no listed root holds it, Jin does not build it: it is a program whose inputs nothing tells (rule 11.5),
named once with `inputs not known`, and the call's exit does not change. [answer]

11.8 Under Cargo, a file that a step of the build reads in the build folder is attributed to the unit of the build
that made it, and the reader takes in that unit's inputs (rule 4.13). That holds for the output folder of another
package's build script (its `OUT_DIR`), which a dependent's build script learns through Cargo's `DEP_*` links.

- **A path package's output folder.** A read under it is attributed to that package's build script and takes in that
  build script's inputs.
  - One build may hold more than one build-script unit of the same package: for example, one for the package as a
    build dependency and one as a normal dependency. When Cargo does not say which unit made the folder, the read is
    attributed to every one of them and takes in all their inputs.
  - More inputs can only make a result stale sooner. They never let a stale result answer, as with rules 4.12 and
    4.22.
- **A package whose source is outside the repository** (from a registry or a git source, pinned by the lock file).
  Jin traces no unit of such a package. Its build script's output is pinned by the lock file, as its source is, so a
  read under that output folder is dropped (rule 8.1).

Neither is ever an unattributed read, and neither is refused. For example, a SQLCipher package's build script reads
the headers that the registry package `openssl-sys` installed under its own output folder. That read is dropped.

A file under the build folder that no unit of the build made is not one the build used. Cargo reports every unit of
the build, those it found already built included, so what no unit made is something an earlier build left there. The
compiler reads such files as it searches for a crate and passes over those that do not match, as with a proc-macro
library an earlier build left in the dependencies folder.
- **A build step's read of such a file** is no input. It is never attributed, never named and never refused, and
  the build, its results and its listing are kept as usual.
- **A test's own read of such a file while it runs** is different: the test used it. The result is kept, never
  refused, and the file is named once. Jin cannot tell what the file was built from, so the result covers what the
  result of a program whose inputs nothing tells covers (rule 11.5).

A read under the build folder of a path that is not on disk and that git does not track is no input. It is never
attributed and never refused. A program looked up on the `PATH` makes such reads: with `target/debug` on its `PATH`,
a test that runs `git` probes `target/debug/git` first. A file git tracks that a sparse folder leaves out is not this
case: it is its index entry (rule 4.9).

A file git tracks is an input wherever it sits and whatever its folders are called: what the compiler read (rule
4.13), and what a test was seen to read (rules 4.10 and 4.11). Only a path git does not track is set aside by where
it sits. That covers a path under a folder named `target`, `.build` or `.swiftpm` (build output), and one under
`.git`, `.jj` or `.jin` at the top of the repository (the state of version control, and of Jin 1). Such a path is
never an input, and never counted as a read of a file git does not track.

A file git tracks is one in git's index. That one set decides everywhere a runner asks: a package's files, a doc
test's file, what a build or a test read.

Jin's git calls read the git configuration the caller's git reads, including config files chosen by
`GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM` or `GIT_CONFIG_NOSYSTEM`. Overrides a parent git passed down for one call
(`GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_COUNT` and its numbered keys, and the old `GIT_CONFIG`) are not read. None is an
input.

A file git does not track, outside the paths set aside above, that a test, a build or a listing read is work the
repository has not recorded yet. Such a run is used for its own call, and its verdict counts: a failure stops as any
failure does.
- **Nothing that read it is kept.** That means no result, no build reads, no listing (rule 11.6), and no receipt rests
  on it. It holds for the unit that read the file and for every unit built from that unit. The next call runs it
  again until git tracks the file.
- **The file is named once.**
- **A file the run made.** A file that was not there when the run started, and that the run itself wrote before it
  read it, is no input of that run and no read of a file git does not track: the run made it from inputs already
  counted, and its being made is no change to them (rule 12.2). Only a traced run shows that order (rule 11.5); an
  untraced run, or a file that was there at the start and written again, reads it as any untracked file.
- **A check of whether such a path is there,** without reading it (a `stat`, such as a program looked up on the
  `PATH`), is an input like any other. It never makes the run one that read an untracked file.
- **A lock or toolchain file** (`Cargo.lock`, `Package.resolved`, `rust-toolchain`) is passed over as a pinned tool
  version, as rule 4.16 has it, only while git tracks it, whether it is on disk or gone. One that git does not track
  is read as any untracked file.

[creator, Bob, answer]

11.9 A changed file that no runner covers is never proven. It never holds with no tests. A runner covers:

- every file under its roots;
- for pytest, every Python file of the repository as well, because pytest loads code from anywhere and its roots say
  only where tests are collected;
- every file from which Ting reaches a test it lists, and every file that a stored result of such a test was built
  from or read. In a wide run Ting's reach is not known, and nothing stands in for it here. A file is covered by the
  first two bullets, or by what a stored result was built from or read. The zone a wide result covers (rule 7.8)
  decides what goes stale and what runs, never that a file is covered. So a wide run never passes over a file that a
  picked run would name. It can name one that only Ting's reach would have covered: a file outside every runner's
  roots that no stored result was built from or read. That is `no-runner` as usual. The fault lies in where the file
  sits, its slower path needs no Ting, and so Ting's state is not what makes it a fault (rule 7.7).

When a changed Rust, Python or Swift file (`.rs`, `.py`, `.swift`) inside the scope (rule 6.1) is covered by no runner
that `jin.toml` declares, `prove` and `--plan` name each such file and say that no runner lists tests for it. The
rest of the call runs, and the node holding the file does not hold. The call ends as the tool fault `no-runner`,
unless a stop outranks it (rule 9.1). Its slower path is a runner of the file's kind whose roots hold it (for Swift, a
root at its package, rule 11.7), or the file's folder added to a runner's `roots`. Jin decides this from what it
knows before anything is built (the roots, Ting's reach and the stored results), so `--plan` and `prove` agree. Only
Rust, Python and Swift files are checked, because those are the languages Jin's runners test (rule 11.1). A file in
another language, a document or a data file is never named by this rule. [creator, Bob]

11.10 Jin's test builds are its own. Under Cargo and SwiftPM alike, Jin builds tests in build folders of its own, apart
from the build output of the repository's products, and the folders of one repository share those builds: a run's
build starts from what an earlier build of the repository at the same base already compiled, not from nothing.

- **Never the folder's build output.** A test build never writes into a folder's `target/` or `.build/`, nor wherever
  the repository or the caller puts Cargo's or SwiftPM's build output (`CARGO_TARGET_DIR`, `build.target-dir`,
  `--scratch-path`). Jin gives the tool a build folder of its own instead. So a product build and a test build never
  share a build folder, and neither ever makes the other build again.
- **The repository's own code is compiled where Jin sees it.** Every package whose source is in the repository is
  compiled by the compiler itself, under trace, with no rustc wrapper, so every compile of it is seen (rule 4.13). A
  package from a registry or a git source, which Jin never traces (rule 11.8), is compiled through the rustc wrapper
  the caller set (`RUSTC_WRAPPER` or `CARGO_BUILD_RUSTC_WRAPPER`), such as sccache, when the caller set one. A
  compiler cache answers a compile without running the compiler, so the repository's own packages never go through
  one: a compile that does not run reads nothing Jin could see. Cargo passes a workspace member's compile through the
  caller's wrapper too, so Jin makes itself Cargo's rustc wrapper and routes each compile: one whose crate's root
  source file lies in the repository, and Cargo's questions to the compiler, run the compiler itself; any other goes
  to the caller's wrapper, or to the compiler when the caller set none.
- **A routed compile is the compiler's own.** When Cargo starts Jin as its rustc wrapper, Jin only routes: it runs no
  verb, adds nothing to what the compile prints, and exits with the exit code of the program it routed to, which is
  not one of Jin's exits (the table at the start of section 9). It has no stop handling of its own: the run that started the build ends it with
  every process it started (rule 10.10). A routed program Jin cannot start, or one that ends with no exit code, ends
  the compile with exit 1, so Cargo reports a failed build (rule 11.6).
- **A working folder for each run.** Each run builds each Cargo workspace and each Swift package (rule 11.7) in a test
  build folder of its own, its working folder. No two runs share one, so no run waits for another's build. Under
  Cargo it lies in the repository's folder of the state folder (rule 12.1). Under SwiftPM it is `.git/ccjin/<run>` of
  the run's checkout; where that cannot be made, `.build/ccjin-<run>` when git ignores it and it is no link;
  otherwise the state folder, and the call says so once. Jin fills it from the cache below, cloned where the file
  system can clone and copied where it cannot, or leaves it empty when there is no cache.
- **A working folder lasts one run.** When the run ends, however it ends (its tests done, a failed build, a fault or a
  stop), Jin removes its working folder. A working folder whose run is no longer alive (the process crashed or was
  killed) is removed by the next call of the repository that finds it.
- **A removal that fails.** When Jin cannot remove a working folder, a staged program folder, a temporary folder or a
  cache it lets go, the call says so in one line with the path and the reason. That is feedback (rule 13.2), printed
  with the result and in `--json` among the findings, never a tool fault: no answer rests on it, and the next call
  that finds the folder removes it. A folder Jin renamed on its way to removing it is still that folder: a later call
  that finds it in the same place removes it, once the process that renamed it is no longer alive, and names a
  removal that fails again in the same way. A call that writes nothing removes nothing, so it never prints this line:
  `--plan` (rule 9.5), `proven` (rule 9.8) and `tests-for` (rule 9.26) leave such a folder for the next call that may
  write. A cache or build folder Jin cannot clear while it fills it is named in this line too, and keeps its
  `FILLING` marker, which goes last, so it stays half made (rule 10.14): Jin never builds in it, and lets it go as it
  lets a working folder go. The temporary folder a run fills to place a cache (What a run may write, below) is not
  such a folder: Jin never builds in it, it carries no marker, and one Jin cannot remove is named in that place's one
  line.
  - **What a Swift copy must not keep is the one exception.** What was built for a target that Jin removes from a copy
    of the cache before the build, the linked files with it, and the module cache no copy keeps (Under SwiftPM,
    below), is removed so that SwiftPM builds it again here, and an answer rests on that. This is a copy a build is
    about to use; the copy a run places is not (What a run may write, below). When Jin cannot remove it, the build
    would use what another folder
    made, so the call ends as the tool fault `internal` (rule 13.1), its output naming the path and the reason. It is
    never this line.
- **Staged test programs.** The test programs a run stages in order to start them are kept in a folder of that run's
  own in the repository's folder of the state folder, beside the caches and never inside one, and are removed when
  the run ends, as its working folder is.
- **One SwiftPM package cache.** The folders of a repository share one SwiftPM package cache (`--cache-path`) in the
  repository's folder of the state folder, so a package dependency is fetched once, not once for each run.
- **The cache and its key.** Jin keeps one test build folder per base commit for each Cargo workspace and each Swift
  package, the cache, in the same place. The base commit is the commit `--base` resolves to (rule 9.2). A run whose
  base commit has no cache uses the cache of the newest commit that is an ancestor of its base. With none, it builds
  from nothing. A cache whose commit this folder's repository does not hold (git has collected it, or this clone
  never fetched it) is no ancestor of this run's base: Jin passes it over, and this is never a fault. It does not
  remove it, since another folder sharing the state folder may still hold that commit; the cache leaves as the three
  most recent are kept, below. Jin learns that the commit is not here by asking git whether it exists, never from a
  failed ancestry check, so any other failure of git stays the fault `git` names.
- **What a run may write.** A run never builds in a cache and never changes one. A run places its working folder as
  its base commit's cache, when the run ends, only when all of these hold:
  - every build the run made ended without error, the doc tests' build included: a build that passed its limit did not
    end without error, and may have left the folder half written;
  - the run was not stopped, neither by a signal (rule 10.10) nor by the bound (rule 10.3), so placing a cache never
    makes the bound overrun by more than ending what runs;
  - its base commit has no cache.

  It places a copy: it fills a temporary folder beside the caches from its working folder and renames that folder to
  the cache in one step, so a cache is whole or absent. When two runs do this at once, the first rename wins, and the
  other removes its own copy. Before the rename, Jin removes from the temporary folder the module cache no copy keeps
  (Under SwiftPM, below). When it cannot, it lets the copy go and places no cache, and the call says so in one line,
  as for a folder it could not remove (above): the path, the reason, and that no cache was placed for that commit,
  then the copy it lets go when it cannot remove that either. No build uses that copy, so it is never the exception
  above. The working folder then goes as every working folder does. Jin keeps the three caches made
  most recently for each workspace and package, and removes an older one when it places a new one. A run whose cache
  is removed while it clones it builds what its clone lacks.
- **Why a receipt stays true.** Jin never takes the build tool's word that what was built elsewhere is up to date:
  Cargo and SwiftPM judge by file times, and a copied build folder holds what another folder compiled.
  - **Under Cargo,** a unit that Cargo did not compile in this run is used only when the store holds what it was built
    from, recorded when it was compiled under trace (rule 4.13), and every one of those files has the same content in
    this folder now. Otherwise Jin has Cargo build that package again, traced. The store is shared by the folders of
    the repository (rule 12.1). It keeps what a unit was built from as repository paths and their content, never as
    the paths of the folder that built it. So a unit from the cache counts exactly as one built here, and a receipt
    names only inputs whose content Jin checked in this folder. A read in the build folder is attributed as rule 11.8
    says, to the unit that made the file, wherever that unit was compiled. The same holds for the doc build: where it
    finds a unit the store does not hold the inputs of, Jin has rustdoc build the doc tests again, traced, in the
    run's working folder, and removes nothing the run's main build made. A doc test whose inputs that build still
    does not tell is a program whose inputs nothing tells (rule 11.5).
  - **Under SwiftPM,** which Jin does not trace (rule 11.5), a copy of the cache keeps what was built for a target
    only when the package's `Package.swift` and `Package.resolved`, and every file of that target and of each target
    it depends on, by the target graph SwiftPM gives (rule 13.4), are the same in this folder as at the cache's
    commit. Before the build, Jin removes from the copy what was built for every other target, so SwiftPM builds
    those again here. What was built for a target is every file SwiftPM made for it: its object and module files
    and, for a target SwiftPM links (an executable, a test bundle), the linked file. A linked file is kept only when
    its own target and every target linked into it are kept; otherwise Jin removes it with its target, so an
    executable SwiftPM builds beside the test bundle is always the one this folder's files make. No copy keeps the
    toolchain's module cache (the `ModuleCache.noindex` folder and the `Session.modulevalidation` file in the build
    folder), on every system, whatever targets it keeps: it is made from the toolchain and the system's libraries and
    holds the paths of the folder that built it, so the sameness of a target's files cannot vouch for it.
- **What it says.** The run says once which commit's cache it started from, or that it had none. `--plan` and
  `proven` neither copy nor make a cache (rules 9.5 and 9.8).

[Bob, creator, answer]

11.11 Under Cargo, Jin reads every line of a test binary's terse listing, both the ordinary listing and the listing
with `--ignored`.

- A line ending in `: test` names a test. Its name is everything before that ending.
- A line ending in `: benchmark` names a benchmark. Jin does not run benchmarks.
- A test named in the second listing is ignored, whether or not the first listing named it. It is counted once and
  placed as any other test is (rules 6.9 and 7.5).
- An empty listing holds no names. An empty name, a repeated name within one listing, disagreement about the kind of
  a name, or any other line makes that binary's listing unknown. Neither listing supplies any names for proof.
- Jin names the binary once, with the listing and the offending line, bounded as rule 10.11 says. The rest of the root
  is listed and runs. Rule 11.6 applies to that binary as to one file pytest cannot collect, including the partial
  receipt and the exit when the call would pick it.
- The binary stands for its test target, as a test Jin cannot place does (rule 7.5). It is shown by the target's
  source file, and the call would pick it when any file the target is built from changes, as well as where rules 6.4
  and 7.8 would pick that source file.

Rustdoc's separate listing keeps its own format. [Bob]

## 12. The store

12.1 Jin keeps its results and receipts in its database: one database per repository per machine. A repository is
known by its first commit, so its clones, worktrees and request folders on one machine share one database. Each
repository's database is a file of its own in the state folder, beside the repository's folder there, which holds its
test builds (rule 11.10). The state folder is `ccjin` under
`$XDG_STATE_HOME` when that is an absolute path, else `~/.local/state/ccjin/` (`%LOCALAPPDATA%\ccjin\` on Windows).
`CJIN_STATE_DIR`, when set and not empty, names the state folder instead. A team, or a line of a repository whose
branches have parted, may keep a store of its own this way. Two stores share nothing: a result recorded in one never
answers in the other. [design, answer, config, creator]

The database file and the repository's folder are named by the first commit's full id. On Windows, where a path is
limited to 260 characters, both are named by the first 12 hex digits of that id instead, so the builds below the
folder leave the build tool room for its own folders.
- **The recorded id.** The database records the repository's full id. A database that records none is this
  repository's: the first call that opens it to write records the id as it opens, even when that call then writes
  nothing more, which adds a record and changes none, and a call that only reads it checks nothing. Recording the
  id belongs to the open, not to the call, so it opens no call record (rule 12.5). [answer]
- **The check.** Only a short name is checked, since a full id cannot belong to two repositories. When the database
  under the short name records another first commit, neither it nor the folder beside it is this repository's, and Jin
  uses the full-id names for both instead, so two repositories never share a store. A recorded id Jin cannot read
  is not none and is never recorded over: it cannot show the database is this repository's, so under a short name
  it counts as another first commit, and under the full id, which no check reads, it is named once (rule 12.3) and
  changes nothing. [answer]
- **Chosen once.** The names are chosen once per call, before the store opens, and the database file and the folder
  always take the same kind of name. [answer]
- **A Windows store under the full-id names from an earlier Jin.** An earlier Jin named a Windows store by the full id.
  This Jin does not read it or move anything from it: it makes the short-named store and folder beside it, and the
  old store is a store set aside (rule 12.3). The writing open that makes the short-named store, when a database
  under the full-id name is there beside it, names that one once by its path, with the set-aside line and the
  `set_aside` field of rule 12.3, and changes nothing in it. A call that writes nothing names nothing. When the check
  above sends a call to the full-id names, that database is the store and nothing is set aside. [answer]

A shallow clone does not hold the repository's first commit, so Jin cannot tell which database and folder of the
state folder are the repository's: its database and the folder of its test builds (rule 11.10). A call that needs them
ends as a tool fault, `shallow-clone` (rule 13.1). This is not a store Jin cannot use (rule 12.3): Jin cannot
tell which store is its own. A call that needs neither, such as `new-test`, goes on. [answer]

A repository with no commit yet has no first commit to name its store or its folder, so it has neither, and Jin
makes neither. No commit yet means `HEAD` names a branch that does not exist yet. A `HEAD` that names an object git
does not hold, or an object that is no commit (such as a tree), is not that: its history cannot be read, so Jin cannot find the first commit, and opening the
repository ends as the tool fault `git`. A call that would write to the store or build in that folder, or that resolves a base, ends as the
tool fault `no-commit`, met when Jin opens the repository, before it resolves a base or writes anything: `prove`,
with or without `--plan`, and `init`. A call that only reads the store finds nothing stored and goes on: `forget`
has nothing to clear (rule 9.27), and `proven` holds no node (rule 9.7). The first commit names the store, and
nothing from before it is carried. [answer]

12.2 Results are saved as each run of a test file ends, before a retry of any of its tests (rule 5.10) and before the
next part of a Cargo file split under rule 10.9. Under a `[watch]` mode other than `"off"` they are only kept for the
call then, and are saved when the call settles them (below).

Where Jin must run a test again to establish what a newly discovered program was built from, the first run supplies
no pass. A failure it reported is kept (rule 4.21). Where no run would tell, because nothing says what the program
is built from, Jin does not run the test again. The result is kept and taken to cover every file the repository
tracks (rule 11.5).

A run during which a file it read or is built from changed is not kept: it may have read the file in one state and be
stored against another. Its tests are left to run, and the next call runs them again, since what they read has
changed. The call exits 5 (rule 9.1), on a line that names the file and every test the run held that is left to
run; when more than one run is not kept, that line is the first one's. A failure the run reported is still kept
(rule 4.21). A change to a file's
mode or attributes during the run is a change too, and a folder the run listed has changed when its names did (rule
4.25), less the names a root's walk passes over (rule 11.6): a write under such a name is no change, and any other
name added to or removed from that folder is one. With `watch = true` or the `"files"` mode, a name reported added or
removed is one even when it is gone again or back again when the run ends, since the run may have listed the folder
while it was there. By default only the look at the run's end judges the folder, so only names that differ at the end count (below).

What Jin watches while a run runs depends on `watch` in `jin.toml` (rule 2.8): missing or `false`, `true`, or a
`[watch]` table, whose modes the paragraph after the late line gives. By default, Jin watches nothing: it
asks the system for no reports, makes no mark, never ends a call as `cannot-watch` or for reports that came late, and
learns what changed during a run from the look at its end alone (below), with the run's trace. With `watch = true`,
Jin also learns of writes, and of names added or removed, from the system's reports. What this rule says of those
reports, the mark that closes them, their deadline, `cannot-watch` and the late line holds only then; the look at the
end of a run holds in both. A call asked to run no test, such as `prove --plan`, watches nothing in any mode, since
the reports serve only to judge the runs, and the listings they need, of a call asked to run tests. Jin learns of
them from the system's reports for the repository's top folder and for each declared `outside` folder (rule 8.4),
and for each folder a link the call's walk followed leads to. Under a `[watch]` mode other than `"off"` (below), they
also cover each folder a link leads to from a root's listing, which walks as rule 8.4 says every walk does: before it
starts taking reports, Jin finds by the listing's own rules each folder a link leads to from each root the call will
list, so the reports for it are taken from that start. That look is no part of the check of stored results and is
not cut by its deadline, since a folder it missed would go unwatched; it is no wait (rule 15.10), and `--within`
bounds it as it bounds the call. It may use what the check's walk of the same root found. Under such a mode, a link
to a folder whose reports Jin is not taking, made after that start under a folder a listing walks, is a change to
that listing even when the listing's own build made it, since Jin took no report of what lies behind it: the listing
is not kept, and its line names the link. The next call takes reports for that folder from its start. By default and
with `watch = true` no such look is made, and rule 11.8 excuses a listing's own work as it always has. So with
`watch = true`, a folder a listing reaches only through a link the call's walk did not follow is unwatched: the look
at the run's end alone judges it, as by default, and a name that came and went there goes unseen. A call asked to
run tests that cannot get those reports for one of them, though it can read and list it, ends as the tool fault
`cannot-watch`, naming the folder and the error the system gave: without them a name that came and went would go
unseen, and a run not kept would promise a repeat that cannot help.
Jin judges a run only once every report through the run's end has reached it. Those reports come with no end of their
own, so Jin marks the end: as the run ends, it makes and removes a file of a unique name in its own temp folder,
which it watches through the same reports from the start of the call, and the report of that file closes the run's
reports. Jin never writes into the repository for this. The temp folder is one per call, made in the temporary
folder of rule 8.6 and named as rule 10.14 names a temporary folder Jin makes, so a later call removes one a dead
call left; a call that cannot make it, or cannot make or remove a mark in it, ends as `no-temp-folder` (the run
that mark would have closed is not kept, and its tests are left to run), and one whose reports the system will not
give ends as `cannot-watch`, naming it, as for the repository's top. A report that does not come within the deadline
rule 10.13 gives leaves the run not kept, as one during which a file changed. Its line says that the system's
reports of changes during the run came late, past 5 seconds, and names every test the run held that is left to run;
it names no file, since none is known to have changed. Jin's mark is
no change to any run, even where the temp folder lies inside the repository.

A `[watch]` table (rule 2.8) gives the other modes, and what this paragraph says of them holds only with one.
- **Which calls watch.** Jin resolves the table once per call: its `mode` and `settle_ms`, and for `prove` any `mode`
  or `settle_ms` that `[watch.prove]` sets in their place, so `prove` can watch, or not, apart from the rest. `scope`
  says which calls the table's own mode serves: `"prove"` only `prove`, `"all"` every call asked to run tests. Only
  `prove` runs tests today, so both scopes serve it alike, and `[watch.prove]` still sets its `mode` and `settle_ms`.
  A call outside the scope, a call asked to run no test, and the mode `"off"` watch nothing and wait for nothing, as by
  default. What a call is asked is fixed at its start, never by what it then launches: `prove --plan` is asked to run
  none, while a `prove` that lists a root and then finds no test to launch still watches, and settles its
  listings.
- **`"files"`.** Jin takes the system's reports of each path written, added or removed, for the folders listed above
  for `watch = true`. A report counts as it does with `watch = true`: a write to a file the run read, or a name added
  to or removed from a folder it listed, is a change even when it is undone by the run's end.
- **`"directories"`.** Jin takes only which folders had names added or removed, never one name per report. A report
  counts only for a folder the run listed, or one that holds a file the run read or a path it read as absent. Jin
  lists that folder when it takes the report, during the run, and keeps that listing. After the run, with the run's
  whole evidence, Jin judges each such listing as the look at the end judges the folder: names that differ from the
  call's walk, other than the run's own, are a change, and so is a file the run read that now has other bytes, or a
  path it read as absent that is now there. A report alone is no change.
- **The settle window.** These modes make no mark. Jin starts taking reports before the first run or listing it
  judges, and takes them while every run and listing goes on. After the call's last run or listing ends, Jin takes the reports that reach it
  until one deadline, `settle_ms` after that end, by a clock that never goes back. Then it judges the call's runs and
  listings on what it has taken. A call that made neither has nothing to settle and waits for nothing. The deadline is one per call, never one per test, file or job, and no report moves it. With `settle_ms = 0`,
  Jin takes only what has already reached it. A report that comes after the deadline is not taken and ends nothing.
  These modes have no late line, since the look at the end of each run has already judged what lasted. The wait is no
  part of any test's or file's time (rule 10.6). A call the bound ends (rule 10.5) still waits out its window after
  the cut and settles what finished: the wait is outside the bound, as writing the answer is (rule 10.13).
- **Results before the deadline.** Jin keeps each run's results for the call as the run ends, but under these modes
  that is no save: they are unsettled until the call's deadline has passed and its reports are judged, and are saved
  only when the call settles them (below). An unsettled result
  answers no other call. A taken report that is a change to a run's inputs leaves that run not kept, as one during
  which a file changed: its results are withdrawn before they settle, its tests are left to run, and the call exits 5
  on the line that names the file. When a report is taken does not say when its change was made, so a report counts
  against every run of the call that started before Jin took it and whose inputs it touches, whether that run had
  ended or not, and however runs overlapped. The rules for a report hold unchanged: a write the change time dates
  before a run's start, with the margin above, is no change to that run, and neither is the run's own work (rule
  11.8). The results of a call that ends before its deadline, killed or told to stop (rule 10.10), never settle, so
  they are never saved and answer no later call.
- **What settling is.** Until its call settles them, a run's results are the call's own and touch nothing else. A
  root's listing the call made is kept and settled the same way, as is everything below said of results. So is each
  build record (rule 12.5) a run or listing of the call made: a later call answers from it in place of a traced
  build, so it settles with the run or listing that made it, and goes when that one is not kept. A build that served
  the listings of several roots at once, as one Cargo workspace answer does (rule 10.6), was made by each of them: its
  records settle with each such listing that is kept, and go only when none of them is. So does a listing's
  note (rule 15.15), since a later call reads its roles and takes the newest note as deciding: it settles with its
  listing, and when that listing is not kept the note goes with it and the note before stays the newest.
  - They replace no stored result, register no test, let no receipt be written and end no hold. Every earlier result,
    answer and hold stands.
  - They are no record the stored history gives (rule 15.6).
  - Each keeps the time its run ended. A listing's is the moment its attempt returned, whether it ended well or as a
    kept failure.

  Settling is the one moment they are saved, as rules 12.3, 12.5 and 15.6 mean a save, and it is what a call does
  before it ends (rule 10.5). What the store promises the procedure for it is rule 15.17. Results that settle together are saved in the order their runs ended, by the time as
  measured, not as stored, so what replaces what is as if each had been saved at its run's end; rules 4.1 and 4.23
  still judge two results by their times as stored. Results a dead call left unsettled are removed as rule 10.14
  removes what a dead process left.

  The call's findings, a finding still pending, and that a test starts a new program on every run are saved as they
  are made, in every mode. They record what the call found, and none of them lets a later call answer from a result
  that a report withdrew: a test known to start a new program only makes its later results cover every file the
  repository tracks (rule 11.5).
- **What the system loses.** A quiet window proves nothing: a report may never come. When the system says it lost or
  dropped reports, as on an overflow, every run those reports covered is not kept, as one during which a file changed.
  Its line says the system lost reports of changes during the run, names every test left to run, and names no file.
  A mode asked for that the system cannot give for one of those folders ends the call as `cannot-watch`, as with
  `watch = true`, never as no watch.

The look at the end of each run and the run's trace hold in every mode.

In every mode, Jin dates a change against the run's start as follows, and the look at the end of each run uses the
same dating (below). A report of a write, with `watch = true` or the `"files"` mode, that reaches Jin after the run
started, but that the file's change time dates before the start, is a write made before the run, not a change during it. Jin
dates it by the change time, which no tool sets back, and allows a margin for a system that stamps times coarsely:
a change dated at most 100 ms before the start, or at most 2 seconds for a time stamped in whole seconds, counts
as made during the run. A file with no change time, or one that is gone, counts as changed. On a system that gives no
change time, such as Windows, the look at the end of a run dates a file by when it was last modified and also
compares its bytes, read afresh, with the bytes Jin recorded for it before the run: the file has changed when it was
modified at or after the start (as the margin allows), when its bytes differ, or when it cannot be dated or read.
The date alone would miss a tool that sets that time back, and the bytes alone would miss a file changed and put back
while the run read it.
The system's reports are never the only proof, on any system: a system may drop a report and give no sign that it
did, even ahead of a mark that arrives in time. So the look at the end of every run also dates, as above and with
the same margin, each file the run read and each folder the run listed, and looks again at each path the run read as
absent. It looks only at the run's inputs: paths inside the repository and under a declared `outside` folder or file
(rule 8.1). A file, folder or absent path outside the repository that `jin.toml` does not declare is never looked at,
since a change there is no change to the run's inputs. A file whose change time moved during the run has changed.

A path the run read as absent still holds when, at the end, it is absent as rule 4.25 says, for whatever reason (its
folder gone, or a file where a folder above it was), or it is one the run itself made (rule 11.8). Otherwise it has
changed, as it has when Jin cannot look at it. A name added or removed beside it changes nothing the run read, so Jin
dates no folder for it.

Jin keeps a listing as the digest of the names git shows in that folder when the call starts, less those the walk
passes over, not as the names themselves. A folder that is not there, and a folder below the repository's top with no
names left once the walk passes over the others, are kept alike, as no listing: one becoming the other is no change,
since no name the walk keeps came or went. The top folder with no names left is kept as the digest of no names, since
it is always there. A folder the run listed whose names as now listed give that digest has not
changed, whatever its change time and whatever the trace shows: the names the run read are the names there. A folder
the run listed whose names as now listed do not give it has changed, as a reported name would show, unless the run's
trace explains the difference. The trace gives only the run's own evidence (rule 15.2): the names the run made or
removed, a name it renamed counting as removed where it was and added where it went, and a folder it made counting as
a name it made, whatever that folder holds. The difference is explained only when the run made or removed a name in
that folder and the names as now listed, less the names the run made or removed, give the digest. A name the run
removed is not put back, so a listed name the run removed leaves the folder changed: the look errs to a run not kept.
Otherwise the folder has changed. A name another process adds that git would show is not in those start names; the next call lists
the folder afresh, so it is a change between runs there (rule 4.25) and no stored answer rests on it.

A listed folder whose names Jin cannot read at the end has changed. One whose names give the digest holds even where
Jin cannot date it or a folder under it, since its date is not asked; one whose names differ is never explained
where Jin cannot date it. A run Jin does not trace gives no
evidence: a folder it listed whose names differ leaves it not kept, and no path it read as absent is one it made. A
report still counts where it came: a name another process added or removed is a change even in a folder the run's
own work explains. A file passed over is
not one the run read here: a lock or toolchain file git tracks is a pinned tool version (rule 11.8), so an edit to it
while the run runs is no change, as an edit to it between calls is none (rule 4.16).
A `Cargo.lock` git does not track is read as any untracked file (rule 11.8), with one difference in how it is dated.
When `cargo` calls Jin made in this call wrote it (rule 11.7), whether before the run started or after, the margin
does not date it: it has not changed when its bytes and mode at the end of the run are those Jin read once the last
of those calls that wrote it ended, and other bytes or another mode are a change. Jin reads the lock's state before
its first `cargo` call of the call, so it knows which calls wrote it; a write by anything else is a change, even with
the same bytes and mode, and so is one Jin cannot tell the writer of. A call's write is one by `cargo`, `rustc` or a
build script under it, never by a test or doc test program it runs: that is the code under test writing the file.
The folder that holds the lock is dated the same way for that write: when its entries are those Jin recorded, but
for the lock that Jin's own calls created or wrote, the margin does not date it and it has not changed; any other
entry added, removed or renamed is a change.
A doc test run is `cargo test --doc` itself, so a write during it is the run's, judged against the lock as Jin
recorded it before that run: its bytes, mode, change stamp and file identity. Any of them different is a change, so a
rewrite that leaves the same bytes is seen too.
Jin tells the writer from its trace, or, for a `cargo` call it runs untraced while no code under test runs (such as
`cargo metadata`), by time: a write dated within that call is the call's. No code under test means none of any Jin call
using the same state folder, this one or another running at once (rule 12.1): a test of another call that is running
at either end of the untraced call, or starts and ends within it, makes a write within it a change. A test whose call
has ended, killed included, is not running. Code under test includes a listing that imports the repository's test
code, such as `pytest --collect-only`; a listing that runs no test body, such as a Cargo test binary's `--list`, is
not. Jin keeps each running test's mark, and a count of the tests started, in the state folder (`test-runs/`), never
in the repository, and a call removes its own marks as its tests end. A call that runs no test (`--plan`, `proven`)
makes no mark. In a traced window, a write that no trace names `cargo`, `rustc` or a build script for is one Jin
cannot tell the writer of, so it is a change, and so is a write in a traced window that a test of another call was
running in, as for an untraced call. A write by a process outside Jin that no trace sees and no mark shows, in a
window where Jin's own call also wrote the lock, cannot be told apart from that call's write and is taken as the
call's.
Why: Jin waits for each of its own calls to end, so it knows when each wrote the lock, and the margin is only for a
write whose time Jin can read from a stamp alone. [answer]

A file the build tool made and writes again with the same bytes, in a build Jin ran for this run, and that nothing
else wrote, has not changed: Cargo on macOS copies each build script's program afresh on every call. A write by
anything else, or with other bytes or another mode, is a change, and Jin looks for those first. The same bytes and
mode are those Jin recorded for that file before the run started; with no such record, or one that cannot be compared
(an unreadable state, rule 4.25), the file has changed. Which files the build writes, Jin takes from the last
build of the same unit that it traced. It keeps that list whether or not that build's run was kept, and reads each
file's bytes and mode from disk before the start. The units are those the test's program is built from in that build:
its library and harness, the build scripts it depends on, and the programs the build makes for it to start. A unit of
a package from a registry or a git source is none of them: Jin traces no such unit (rule 11.8), so it has no list,
and nothing it writes is an input of the run. A file no earlier build wrote has no record, so a unit's first build
costs one more call and never a loop.

Jin knows what wrote the file by a record it takes right after each build it ran: the change time and identity of
each file the build wrote. Later, the file counts as the build's only while both still match that record exactly.
- **No margin.** This compares a stamp with itself, not a time with a clock.
- **Whole-second stamps.** Where times are stamped in whole seconds, Jin takes the record only once the clock is more
  than 2 seconds past the stamp, so a later write cannot share it. It reads the stamp and identity at the build's end
  and again when it takes the record; if they differ, the file has changed.
- **No change time.** On a system that gives none, such as Windows, the record holds the modified time, and the bytes
  are compared afresh as above.
- **Identity on each system Jin runs on.** On Windows the identity is the volume and the file's index on it.
- **The limit.** Jin takes the file as the build left it when the build ended. A write by anything else during that
  build, or within the same stamp tick right after it, that leaves the bytes and mode the build wrote is not seen. A
  write by a process of the run is seen from the trace, and every later write is seen. [answer]

A result kept from a killed or stopped run is saved exactly as one from a run that ended: as the run ends, or under a
`[watch]` mode other than `"off"` when the call settles it, which a call told to stop never does (rule 12.2). No receipt is written from
a run Jin stopped (rule 10.10). A long run holds little in memory. [r51, r88, Bob]

A test that starts a newly discovered program on every run is a case where no run would tell what the program is
built from. Jin knows a program by what it is built from, not only by its path, so a program the repository builds
again at a new path from the same files is not new. When the run Jin makes to learn a program meets a program it has
not seen, a second new one, the result of that run is kept and taken to cover every file the repository tracks (rule
11.5). Jin keeps that the test does this, and at later calls it runs it once and keeps its result the same way,
without the run to learn. The output names the test once, saying that it starts a new program on every run. This is
never exit 5 and never an error. [answer]

12.3 Jin never drops or rewrites what an earlier Jin stored to fit its own form (below). A receipt or result it
cannot read as written is missing, and is rebuilt as work happens.

A record Jin cannot read in its store is missing (rule 4.20), and the slower path is to run its tests fresh. A store
Jin cannot use as a whole (a database it cannot open, one a newer Jin wrote, one that failed, or reads past their
deadline) is not ready, and the call waits, then stops (rule 7.8).

- **The tests it would have answered for run fresh.** A receipt that is missing never answers, and a result that is
  missing never holds (rule 4.7).
- **A store Jin cannot use as a whole** cannot tell Jin which tests have a stored failure, error or dispute, and rule
  4.18 makes those answer before any pick. So the call never runs wide in its place: it ends as the tool fault
  `store-not-ready` (exit 4), `store not ready, nothing run: <reason>`, or, once something finished that a save
  would keep, `store not ready, results not kept: <reason>` (rule 7.8).
- **A damaged stored output** that `show` cannot decode is a damaged record: it is named as missing, is no fault, and
  `show` exits 0 (rule 9.28). Only a query, a lock or a read of the store's files that fails is `store-not-ready`.
- **A record it cannot read** is missing, and what this run saves replaces it. Its test is picked even where the
  change does not reach it (rule 6.7). When the store cannot say what a record holds, that record is missing; it is
  never passed over as if absent. That covers an outcome other than pass, fail, error or skipped; a field of the wrong
  type, or one absent where the store's schema has it; versions Jin cannot read, or a build of Jin the record names
  but cannot give (rule 12.5). A damaged stored output makes its record missing in the same way, whether or not the
  output was needed. Where Jin names such a record, it says what is wrong in plain words, such as `its reason is not
  text`, `its reason is not one Jin writes`, `its output cannot be decoded` or `its <field> cannot be read`. It never
  uses a name from inside Jin, and never prints the value it could not read.
  - A record whose code cannot be read makes missing every code of that test whose newest result is not newer than
    it, and every code where the test has only skips. A skip is not a result and replaces only passes (rule 4.23),
    so it never spares a code here: the record it cannot read may be a failure. An equal time is not newer, and a
    record whose time cannot be read counts as newest.
  - A test whose only records have codes Jin cannot read is missing, and is picked even where the change does not
    reach it.
  - A store error Jin cannot classify is a failure of the store (below); a damaged stored output is a damaged record.
- **An older result never stands in for one Jin cannot read.** When the newest result of a test is one Jin cannot
  read or use (its inputs cannot be read, say), the test's result is missing, even where an older result of the same
  test can be read. The older one neither holds, nor spares the test (rule 6.6), nor answers for it as an ignored
  test (rule 6.9): it describes code the test has run past. What can still be read of the newer record only adds to
  selection: where its rows name a changed file, the test is picked, as by a recorded read (rule 6.4). Having no
  result Jin can read, such a test counts as one with no stored result where rule 6.8 picks tests in a gone test's
  place, so it may be picked there.
- **A database it cannot open, or one a newer Jin wrote,** is left as it is. Jin saves nothing to it. Left as it is,
  here and wherever this section or rule 12.1 leaves a store unchanged, means its stored bytes: the database file, and
  a write-ahead log that held records before Jin opened it, stay byte for byte as they were. The empty write-ahead
  log and shared-memory files the storage library makes beside a database it opens only to read hold no record and
  are no change. [answer]
- **Reading the store has a deadline.** A call's reads of the store take at most 60 seconds altogether, then one
  more window, up to 300 seconds altogether with the first (rule 7.8). Past that, the store is one Jin cannot use for the rest of the call, and
  `prove` ends `store not ready, nothing run` (rule 7.8). A store that was only too slow to read is still pruned by
  rule 12.5 within one write's deadline before the call ends, so it shrinks rather than staying slow; the prune never
  removes a result it has not judged by rule 12.5, nor a test's newest failure, error or dispute that `forget` has
  not cleared (rule 9.27). A store that cannot be used for any other reason is left as it is. The next call tries the
  store again.
- **Writing to the store has a deadline too.** One save that does not finish within 60 seconds makes the store one
  Jin cannot use for the rest of the call, as above (rule 10.13). What a save reads to make its write is part of the
  save: it is timed by the save's own 60 seconds, from the save's start, and never counts toward the call's reads
  above. So a call that has spent its reading time still saves what it finished.
- **A failure of the store itself** makes the store one Jin cannot use for the rest of the call, as a deadline does.
  - Such failures are a query, a lock, or a read or write of the store's files that fails.
  - This holds wherever the failure is met, including while reading a test's older entries after its newest one
    decided.
  - A damaged record is not such a failure. That record is missing, as above, and so is every record the damage
    keeps Jin from reading, such as each one stored later in a damaged block; the store stays usable.
  - Which entry of a test decides its result never turns a failed store back into a usable one.
- **Each call says it once.** Each record it could not read is named once in that call, with its test and the
  reason, however often the call meets it; a record several tests share is named under one of them, the same one on
  every call, and still makes each of them missing; the store as a whole is named once, and the call ends as rule 7.8 says. A
  damaged record is a missing one, never a fault and never exit 4; a store that fails is `store-not-ready` (rule 7.8).
  - `prove` says it once per test, in its row: `result Jin cannot read (<reason>; <reason>)`, the reasons of the
    records it names joined by `; `.
  - `proven` names each record it could not read once, in a line before its last line: `<node>: a stored record cannot
    be read (<reason>); it is missing, so <node> is not proven.` A missing receipt is a stale one (rule 4.20), so the
    node does not hold and `proven` exits 1, never 4 (rule 9.7). It runs nothing, so it never says tests ran fresh.
  - A record with more than one thing wrong is still named once, with every reason it carries, each once, joined by
    `; ` inside its parentheses, in one order that is the same on every call. Naming one would hide the rest. This
    holds in `prove`'s row, `forget`'s line (rule 9.27) and `proven`'s line alike. A record the call reads more than
    once, finding something different wrong at a later read, carries every reason met at any read: each was true
    when the call met it, and the call acted on it. [answer]
  - When no result of a test is kept, every record of it Jin cannot read is named, newest first. Readable records
    and skips older than an unreadable one are passed over. A record with no readable key is named under each key it
    makes missing, newest first, and a record named under several keys is named once, under the first of them in one
    fixed order of keys. That order is the same on every call and in every verb that names keys, with what Jin cannot
    key last; the order records happen to be stored in is not it, since saves and prunes change it. [answer]
  - When the record of the inputs a test was last stored under cannot be read or used, for any reason (its inputs
    or its time cannot be read, say), that reason is one of the reasons of that key's newest record. When the key
    has no record left, the reason is named as a record of its own, and first, since a record whose time cannot be
    read counts as newest. A record whose key cannot be read is named as the bullet above says. [answer]
  - An unreadable record older than a kept result of its key is passed over by `prove`'s answer and not named there,
    since that result decides the key. `forget`, which reads every record of the test, still names it and leaves it
    (rule 9.27).
  - A store failure or deadline met anywhere in that walk is the call's `store-not-ready`, never one test's missing.
  - A record Jin cannot read that belongs to no test is named once, by what owns it in words the reader knows, in
    the form `<owner>: a stored record cannot be read (<reason>); <what that means>.` A kept listing is missing, so
    its root is listed again; a build record is missing, so that build is made again; a stored finding is not shown,
    and is named under its test where the test can be read; a record the store keeps for itself, such as which
    version sets it holds, is left as it is. None of these is a fault or `store-not-ready`. Such a record is never
    overwritten, removed or read as a value it might have held, such as none or empty; what a save writes in its
    place is a new record beside it, as the next id above the highest one Jin can read. Where the record a save
    would write has the damaged one's own id, such as a receipt, which the store keeps one of per id, nothing can sit
    beside it: the save names it, writes nothing for that id, and what that record would have answered stays missing
    until the prune removes the damaged one (below) and a later save writes it. There are two exceptions to never
    overwritten: the prune's position (below), and rule 8.6's: a variable's value kept where only its digest belongs, as bytes Jin can read, is
    replaced by the digest of those bytes, in the store in use as in one set aside, and named once; a store never
    holds the value. Where even its bytes cannot be read, it is left as it is and named. A record a hold or call
    record names is named as rule 12.5 says. The one removal is the prune's (rule 12.5): a record a run can make
    again, such as an input set, a listing or a build record, that no readable record links any more, is removed
    as an unheld record is, and the prune that removes it names it once. A record the store keeps for itself, and a
    record no run can make again (below), stay. One record the store keeps for itself is made again by every prune:
    the place the prune's walk reached, which the next prune starts from. When a prune cannot read it, the prune
    names it once (`the store's prune position: a stored record cannot be read (<reason>); the prune starts again
    from the beginning.`), walks from the beginning, and the place it saves replaces it. Kept as it is, it would send
    every later prune back to the beginning, and what lies past its batch would never be pruned. [answer]
- **What an earlier Jin left is read as written, or not at all.** Jin converts, upgrades and repairs none of it, and
  never rewrites a record to fit its own form. A derived record it cannot read as written is missing, its test runs
  fresh, and Jin never infers a pass from it:
  - a pass recorded before its runner recorded a kind of input (rule 4.13);
  - a listing kept in an earlier form, whose root is listed again, since what this run saves replaces a record Jin
    cannot read (above);
  - a result, receipt, input set or build record in a form this Jin does not read.

  Three kinds are read as written and need nothing more. A receipt written before Jin recorded commits is never the
  one rule 6.3 compares against (rule 4.8). An old-style skip is told from an error by its kept output (rules 4.23 and
  12.5), and an error is kept. A result with no set of tool versions has versions not known in full, so it counts as
  made with the current ones (rule 12.5), and no row is upgraded.

  The records that no run can make again stand wherever Jin can read them as written, and nothing in this rule
  removes them: a stored dispute, failure or error, a finding, and a `forget` reason. [creator]
- **A store set aside.** This Jin's schema, 21, starts fresh: no step leads into it from an earlier schema, so Jin
  uses no store an earlier Jin wrote. A store of any schema an earlier Jin wrote is set aside. Jin leaves such a
  store unchanged except for rule 8.6's protection of secrets: a variable value kept in it is replaced by its digest,
  since a store never holds the value, and Jin changes nothing else in it. Jin reads nothing from it, keeps its
  results in a new store beside it, and names the store set aside once, by its path. Its derived records are rebuilt
  as work happens. Its disputes, failures and errors, findings and reasons stay in it unchanged and are no longer
  read. [creator, answer]
  - **The 8.6 write.** The storage library's own record of that write comes with it, and the digest is the only change
    to any record that Jin or an earlier Jin stored. A write cut short is made again by the next open, so a value may
    be digested twice; no one reads it, and it still keeps no value. The write never passes over a value that looks
    like a digest, since a secret can look like one. A store of schema 11 or later holds a variable value only where
    an earlier Jin's step into schema 11 was cut short, and such a store records that the step is unfinished. So the
    write reads only a store of schema 1 to 10 or one that records it, and every other store set aside stays byte
    for byte.
  - **A line of stores.** A new store's database file takes the name of the database of rule 12.1 with a number
    before the extension: `.2`, then `.3`, and so on. A new store that is itself one to set aside is set aside in
    turn, so a repository may leave a line of them, and a person may remove any store set aside. The line is the
    numbered files that are there, the one of rule 12.1 first, read in number order whatever numbers are missing, so
    removing a store never hides the ones after it. The store Jin uses is the first one at this Jin's schema. Where
    none is at it, a writing open sets aside the highest-numbered store and makes the new store with the next number.
    Jin reads a file as the storage library reads it, the write-ahead log beside it included, and changes nothing
    while it reads. A record lives only in a table, so a file that holds no table, read that way, holds no record and
    is no database, such as an empty file whose log holds no table either, or one that an earlier Jin's creation,
    cut short, left with no table. It is not in the line, and a new store may be made in its place, its log and the
    storage library's other files beside it going with it, so a creation cut short is made again. A new store is made
    whole under another name and then moved into its place, so a store being made is never in the line. A file that
    holds a table at a schema this Jin does not know, schema 0 included, is met as a newer schema is (below), and
    nothing beside it is removed; when the highest-numbered store is one, Jin writes nothing. A file Jin cannot read
    without changing it, such as an empty file whose log the storage library would throw away, is a database Jin
    cannot open (above): it and its log are left as they are, and when it is the highest-numbered store, Jin writes
    nothing. A link at a line path, or at the next number, that leads nowhere makes the store one Jin cannot use for
    the call (rule 7.8). It is never a gap and never a place to make a store, since the store it led to may only be
    out of reach. [answer]
  - **Named once.** The open that sets the store aside names it, whatever the call then ends as, a tool fault
    included: the line is among those named before the last (rule 9.1). It names only the store it set aside to make
    the new one; a store earlier in the line was named by the open that set it aside. A later open that finds the new
    store names nothing. When that open cannot open or make the new store, for whatever reason, the call ends as the
    tool fault `store-not-ready` (rule 13.1): it never goes on with a store that keeps nothing, since its results are
    to be kept in the new store. Only an open that may write sets a store aside, since the 8.6 write and the new store
    are writes. A call that writes nothing (`--plan` and `proven`, rules 9.5 and 9.8) reads the store at this Jin's
    schema where the line has one; where it has none, it reads nothing from the stores a writing open would set
    aside, so the store reads as empty, as one that is not there does. It names nothing and is no fault, and its
    `set_aside` is `null`.
  - **Where the line goes.** Jin prints the line once on standard error the moment the open sets the store aside,
    before anything else the call prints, with or without `--json`. So every ending carries it, one that prints
    nothing else included, and it counts as named before the last line even where that line is on standard output.
    In `--json` the field `set_aside` carries it as well, in every document the call prints: it holds `old`, the path
    of the store set aside, and `new`, the path of the new store, even one that could not be opened or made. It is
    `null` on every other call. [answer]
- **One schema number means one shape** of the store on every line of Jin: a number one line has used is never given
  another shape by another. A binary's known numbers are every number its line wrote or steps from, and it checks a
  store's number against that set, never by less-than. A binary that meets a number it does not know writes nothing
  to that store, as for a newer schema.

[r41, Bob, creator]

12.4 The store keeps what a test is built from apart from what it was seen to read (rule 4.13). [r69]

12.5 The store is bounded. For each test it keeps only:

- its results on the 2 newest codes it ran on, every run on each of those codes included, each made with the
  compiler and test tool versions this call's runner uses. When codes tie for second place, every tied code is kept.
  Its skips are kept by the same rule, on the 2 newest codes it was skipped on;
- every result a live branch or a live folder needs now, whatever versions made it. A live folder is each worktree
  git lists for the repository, the folder Jin runs in included; a live branch is each local branch. A live folder
  needs the results the newest call in it confirmed or saved; a live branch needs those the newest call at its tip
  commit confirmed or saved. Jin keeps, with each result, the folders and commits of the newest calls that confirmed
  or saved it;
- every result that a receipt still in the store rests on;
- each test's newest result when it is a failure, error or dispute, whatever code or versions made it: rule 6.7 picks
  the test by it, so removing it would let the failure go unseen;
- each record Jin cannot read (rule 12.3), whether or not its key or outcome can be read, while it makes a kept
  result of its test missing: removing it would let that older result answer. Once nothing it makes missing is kept,
  it decides nothing and goes as any other record. Another rule here keeps it only where Jin can read what that rule
  needs: a record whose code, versions, time or outcome cannot be read is not kept by a rule that needs it.

A result `forget` cleared is kept by none of these, a receipt resting on it and a live branch or folder included
(rule 9.27): `forget` says the next `prove` decides afresh, and a kept result would answer instead. Nor does it rank:
it is never a test's newest result, and it never makes its code one of the 2 newest codes. The newest result is the
newest one `forget` did not clear. The prune judges it by nothing but that it was cleared: its outcome and output
decide nothing, for it or for any other record.

A result `forget` cleared, or one a later save replaced (rules 4.23, 6.7 and 12.3), is gone from that write on, not
from the prune that removes its rows: no read answers from it, its output included, and `show` with its id ends as for
an id the store does not hold (rule 9.28), as it does once the prune has removed it. When a prune happens to run never
changes an answer. [answer]

A dispute is kept whole while any of its results is kept: every result on its code that `forget` did not clear, the
pass included.

A record that cannot say whether `forget` cleared it is missing (rule 12.3), and the bullet for each test's newest
failure, error or dispute keeps it when it would keep it were it not cleared. It never displaces: the newest record
known not to be cleared is kept by that bullet as well. It never counts toward the 2 newest codes, which needs to know
it was not cleared. Why: removing it could lose the newest failure `forget` never cleared, while keeping it costs only
space, since it answers nothing either way and the next `prove` that reaches its test runs it. Wherever else a rule
here meets such a record, it is read as not cleared where that keeps more, so it counts as a kept result that an older
record Jin cannot read makes missing, and as cleared where it would rank, displace another record or give one
standing, so the results on its code are judged as if it were absent and form no dispute with it. [answer]

For each node and level it keeps the receipts on the 2 newest codes they were written on, the receipts a live branch
or folder needs now, as above, and every receipt that a kept receipt relied on (rule 4.2). A removed receipt takes its
commit records with it; written again later, it holds only the commit that save gives it. A receipt saved again while
still kept adds that commit to those it holds.

For each root it keeps the listings on as many newest codes as results keep, and the one listing per root a live or
open holder answered from or saved (below). A removed listing goes with its record of inputs, and is a missing one:
the root is listed again where it is needed (rule 10.6), never answered from an older listing.

- **Output.** A kept result keeps its output only when it is a failure, error or dispute, or the test's newest pass;
  a kept skip keeps it only when it is the test's newest skip. Newest is by time, and every row tied at that time
  keeps its output too. A code kept only by a tie for second place keeps its results, not their pass output. An
  output not kept is empty text; the row and the answer it gives are kept.
  - An output longer than 65,536 characters is kept as its first and last 32,768 characters, never cut inside a
    character, with the line `[jin: <n> characters cut]` between them. The outcome was read from the whole output
    before it was cut.
  - An old-style skip (an error whose output shows the tool skipped the test) is recognised on the whole output when
    it is saved, and stored as skipped before the cut. A stored error whose output carries the cut marker is an error.
    A row an older Jin stored as an old-style skip keeps its whole output, since that output is what shows the skip.
- **Calls and what they found.** The store keeps the 20 newest calls. A finding recorded before the oldest kept call
  began is removed; a finding still pending, and the feedback findings (rule 13), stay until they are settled. The
  call that prunes counts as kept from its own start, even before its record is saved, so the cut is the earlier of
  the oldest kept call's start and its own: no call loses what it found, such as a `--full --because` reason, to a
  prune, its own included. [answer]
- **Learned programs** of a test that has no registration left are removed.
- **Build records** (what a unit was built from, rule 11.10, and which files its traced build wrote, rule 12.2) are
  kept while a call saved or used them within the last 7 days. A removed one is a missing one: the unit is built again
  under trace (rule 11.10), never answered from, and a unit whose list of written files is missing costs one more
  call, as its first build does (rule 12.2). In every mode, a build record a root's listing made is saved only when
  that listing is kept, and a build that served the listings of several roots at once (rule 10.6) is saved when any
  of them is kept and goes only when none is: by default and with `watch = true` it is saved once, with the first
  kept one, and under a `[watch]` mode it settles with each kept one (rule 12.2).
- **Input groups.** A group of inputs is kept while a kept result or a link from another input record still names it:
  the read path follows that link, so removing the group would turn a kept result into one whose inputs are not known.
  So what keeps a group is what the read path of a kept result reaches: the kept result's own set, a group set that
  set links, the members of a group that is itself kept, and a record an older Jin wrote that a reader still reaches.
  Of what an older Jin wrote, its record of a path a result covers is always reached; its record of a result's inputs
  is reached only while no newer link names the same test and code; and its record of a listing's inputs only while
  that listing is kept and no newer link names the same listing, whether that link can be read or not. An input
  record on no such path keeps nothing, and goes as every record of inputs no kept result uses goes (below).

Everything else is removed: an older result or receipt none of these keeps, and every result made with an older
compiler or test tool version than this call's runner uses that no live branch or folder needs, failures, errors and
disputes included. A removed result goes with its output, what it was built from and seen to read (rule 12.4), and
every record of inputs that no kept result still uses.

- **When.** Each call that saves to the store prunes it, within one store write's deadline (rule 10.13). What it does
  not reach in that time waits for the next call. Pruning never makes a call wait, and never changes a result it
  keeps. A prune the bound or a stop cuts is never work left and names nothing, its question to git for the live
  folders and branches included, unlike any other git call a call's end cuts (rule 10.5); `prune` itself is rule
  9.29. A bound that cut only a prune ended
  nothing, so the call ends as its finished work decides, with no bound line for it (rule 10.5); a call told to stop
  still ends as one told to stop, on its one told line (rules 10.5 and 10.10).

- **A removed result is a missing one.** The test has no result for that code, so it runs wherever it is picked, and
  it is never counted as holding (rules 4.7 and 6.7).
- **A removed receipt is a missing one,** and a missing receipt is a stale one (rule 4.20).
- **The 2 codes and the live branches and folders** are for the folders at different commits that share one store
  (rule 12.1). A folder that is still live keeps what its newest call used, a failure included. Where a folder's code
  is older than all of these, a test whose result was removed runs once more where it is picked.
- **A failure, an error or a dispute leaves the store by this rule too.** Rule 4.21 stores every failure; this rule is
  how long it is kept. A removed failure is a missing result: the test runs where it is picked, and meets the failure
  again if the code still fails. `forget` (rule 9.27) still clears an error or dispute that is kept.
- **A newer compiler or test tool** sends the results an older one made out of the store first, except where a live
  branch or folder needs them (a release branch that pins an older compiler keeps its own). This is retention only.
  The versions are never an input of a result and never make one stale (rule 4.16). A result whose versions Jin
  does not know in full counts as made with the current ones.
- **The versions** are those the runner's tools report for each root: Cargo's `rustc` and `cargo`, pytest's Python
  and `pytest`, and Swift's `swift`. A root can choose its own toolchain (`rust-toolchain.toml`, `xcode-select`, a
  virtual environment), so versions belong to the root, not to the runner. Jin also saves, with each result, the
  build of Jin that made it (`cjin --version` after the name). It says only which Jin made the result: it is never an
  input, never makes a result stale, and never decides what the store removes; a newer Jin keeps the results an older
  one made. A result saved with no build named has none and is whole; a record that names Jin's build entry but
  cannot give it is damaged, and that result is missing (rule 12.3).
  - **When.** Cargo and Swift ask their version question from the root before any build of that root, in any call:
    a listing's build and `init`'s build included. The question is also the check that the tool is there (below).
    A call that builds nothing for a root asks nothing for it, with one exception: a call that learns a Cargo root's
    packages for its host (`cargo metadata --filter-platform`) asks `rustc -vV` from that root for the host, building
    nothing. One answer serves the root for the whole call: Cargo's `rustc -vV` gives both the versions and the host
    platform, and is never asked twice, so when the root builds later in the call that answer is its version question.
    pytest's versions are those Jin records from inside each pytest run; pytest's header is not used, since a quiet run
    prints none.
  - **Saving.** They are saved with each result the runner saves for that root, and only in a call that saves one. A
    result's root here is the root whose build made it: a package Jin builds from another listed root is saved with
    that root's versions, since that root chose the toolchain. A root's results, for the removal below, are those saved
    with its versions.
  - **No answer.** When a tool cannot be started or cannot answer at all, as when a toolchain shim names a toolchain
    that is not installed, that is `tool-failed` for that root (rule 13.1). It is never a failed build, and the build
    is not tried. An answer Jin cannot read versions from is never a fault: that call knows those versions only in
    part.
- **Which results go.** "Older" means first recorded in this store before the current versions. Jin never compares
  version numbers. A call removes results made with older versions only for the roots whose versions it learned in
  full, and only that root's results. So a call that ran only pytest, one that did not build a Cargo root, or one
  that learned that root's `rustc` but not its `cargo`, removes none of that root's Cargo results for this reason.
- **Who needs what.** Each call that writes to the store (a `prove`, an `init` or a `forget`) opens its record at its
  first write, with its folder, the commit `HEAD` names and its kind; a call that writes nothing records nothing. It
  holds what it saves or answers from as it does so (results, receipts and listings), written with the write that
  makes them, in bounded batches.
  - A write here is a save that adds, changes or removes a stored row, or adds a hold; a save that does none of these
    is no write, and the record opens in the same transaction as the first one that does. The repository's id, which
    a writing open records in a database that records none (rule 12.1), is no write here. A save that repeats a stored
    row moves the time Jin stamps on it, and is a write: the listings kept on the newest codes, the build records kept
    while used, and the findings kept and their order all read that time. A hold is the call's: a save that gives this
    call a hold it did not have is a write, even when the row is unchanged.
  - The folder is the worktree's path; a detached `HEAD` or uncommitted edits count as that folder.
  - At its close a `prove` call's holds replace what earlier calls in that folder or at that commit recorded, unless a
    call that started later has closed there. Calls are ordered by start time, then process id, then record number:
    a later start saw a later tree, whichever closes last. An `init` or `forget` call's close settles nothing.
  - A live folder or branch needs, for each root, the one listing its newest call answered from or saved, as it needs
    the results that call confirmed or saved; a listing that call only read and did not answer from is not needed.
  - **An open call holds what it uses.** A call still running holds every result, receipt and listing it has saved or
    answered from so far; no other call removes them. A call that ended without closing (killed, crashed) holds
    nothing one hour after its last write to the store. A call whose holds aged out stays aged out: its later saves
    still save, and its close settles nothing, so it never replaces what its folder's newest call holds. Why: two
    calls at once do not damage each other, and a call that worked and then could not save because another pruned
    what it rested on is damaged. A hold keeps a record from removal, never its standing: a receipt that rule 4.19
    removes while another call holds it answers no call from that transaction on, the holding call included, and
    nothing written later rests on it. It stays stored only until the hold ends, then goes as a removed receipt does.
  - **A call record or hold Jin cannot read holds nothing.** It is a damaged record (rule 12.3), never a fault. Each
    call that reads one names it once among its findings, in the text report and in `--json`: `a call record Jin
    cannot read (<reason>); it holds nothing` or `a hold Jin cannot read (<reason>); it holds nothing`, with the
    reason in plain words. One with more than one reason, or read more than once with something different wrong,
    carries every reason met at any read, each once, joined by `; ` in one fixed order (rule 12.3). A call record an earlier Jin wrote without a field this Jin reads, such as its folder, is
    one (rule 12.3), and so is a hold whose holder is of a kind this Jin does not write. A call record removed only
    because it is no longer among the 20 newest is not read there, and is not named for it. A call record with any
    field Jin cannot read, its time included, counts as one whose holds aged out: it holds nothing, settles nothing,
    and the holds that name it count for nothing. A prune may remove it, and what only it held goes as an unheld
    record does. A hold that cannot say what it holds, or who holds it, holds nothing. Why: an unreadable time would
    make a hold last for ever, and a removal never gives a wrong answer (above).
  - Verbs that write nothing (`proven`, `show`, `tests-for`, `--plan`) record nothing.
  - A folder is live while `git worktree list` names it and it is on disk. A commit is live while it is the tip of a
    local branch.
  - Jin asks git for these once, in the call that prunes. When git does not answer in time, that call prunes nothing,
    and this is never a fault. When the call is told to stop while it asks, git's call is among the runs it ended
    and the call exits 5 (rule 10.10).
  - **A saving call's prune that fails changes nothing else.** A saving call prunes only after its saves. When the
    store refuses or fails that prune, the call says so in one line with the reason, and that is feedback (rule 13.2),
    never a fault: what the call saved stands, its exit code is the one it had, and what the prune did not remove waits
    for the next prune. The line reads `prune not done: <reason>; what it did not remove waits for the next prune`,
    with the reason as the store gave it, and it is among the findings in the text report and in `--json`. Rule 7.8
    is about saves, and none is lost here. `prune` itself is rule 9.29.
- **A removal never gives a wrong answer.** A missing result only runs the test.
- **What Jin keeps of the runners' listings** is bounded as results are: the listings on as many newest codes as
  results keep, and the one listing per root a live or open holder answered from or saved. A removed listing is a
  missing one: the root is listed again, so bounding never changes what a listing answers.

[answer, Bob]

12.6 A `prove` without `--plan`, an `init` or a `forget` records its start at its first write to the store. It closes
that record when the call ends, including when the caller stops it. Rule 12.3 applies.

Each reads the commit `HEAD` names before that first write, so the record can name it (rule 12.5). A git call that
fails there is the tool fault `git` (rule 13.1), met before anything is written. A repository with no commit yet
writes no record, since it has no store (rule 12.1). [answer]

A close that fails is feedback (rule 13.2): the call says so in one line, `call not closed: <reason>`, with the
reason as the store gave it, among the findings in the text report and in `--json`, and its exit does not change. No answer rests on the close, and what the call holds ages out one hour after its last write to the store, as
an unclosed call's holds do (rule 12.5). Its record stays open, as below. A store that failed earlier in the call decides the exit as rule 7.8 says. [answer]

The record names the process that made it, by its id and when it started. It records history. Rule 10.14 does not
clear it. Jin neither waits on it nor goes around it. Jin keeps the newest 20 open records by start order. An open record never ages out by time: it goes only when 20
newer open records are kept. What an
open call holds (rule 12.5) is kept apart from these records: it is held until the call closes, or one hour after the
call's last write to the store, whichever is first, whether or not its record is among the newest 20.

`show` names each call whose open record Jin keeps, `prove`, `init` and `forget` alike, and says only that. The record selects no test, keeps none from
running, removes no result or receipt and makes no dispute. [Bob]

## 13. Tool faults and feedback

13.1 Only a failing test or a failing build stops work (exit 1). Anything else Jin cannot go around is a tool fault:
it says nothing about the code, and a caller never treats it as a stop. [design, r15, r18, r67, Bob]

- **The exit and the last line.** The verb exits 4, and its last line is `tool fault: <reason>; slower path: <what to
  do instead>`. The reason is one word from the table below. The slower path is a command or a line to add, written
  out in full. `--json` gives the two as `fault.reason` and `fault.slower_path`. Where Jin writes the ending on
  standard error, this line, and no other line of the ending, starts with the program's name: `cjin: tool fault:
  <reason>; slower path: <what to do instead>`. Every line before it, the default-base line (rule 9.3), the faults
  named before it and the feedback lines (rule 13.2) included, is printed as its own rule quotes it, without the name.
  A report on standard output is Jin's alone, so its last line is the tool fault's line as quoted, without the name.
- **What comes before it.** The output names the cause as a fact, and never who should act (rule 1.4).
- **One per call.** A call that meets more than one names each in its output and ends on the first it met. A stop
  outranks them all (rule 9.1).
- **Exit 3 is never given** (rule 14.6).

13.2 Feedback is a fact printed with the result. It never changes the exit code. [r19]

It is printed whatever the call's exit, a tool fault included. In the text, each line of it comes first, in the order
`--json` gives its findings; then the lines that end the call, each in the place its own rule gives it; then the last
line, which on exit 4 is the tool fault's (rule 13.1). A call that ends as a tool fault never drops a finding. In the
text, each of the call's findings, and each line that ends the call named before the last (rule 9.1), is printed as
`finding: ` and then the line. The last line never is, and `--json` gives every line without it: in `findings`,
`stop_line` and `work_stopped` alike. Where this specification quotes such a line, it quotes the line without
`finding: `. [answer]

13.3 Output says only what is known, and only about this run. A count not yet known is printed as "not yet known",
never as 0. Feedback about costly tests (slow, reading another zone, written inside a product file) names only tests
selected in this run. [r68]

Output says what a rule does. The reader of a line, a help text, a fault or a next step may have no spec at hand, so
a rule's number never stands in for what the rule does (not `what rule 12.5 keeps` but `what the store must keep`).
A line that already says the action or the consequence may cite the rule after it. No line uses a label of the
team's process. The level words a `jin.toml` names (rule 2.6) are the repository's own words and are printed as
written. [creator, answer]

13.4 A test too deep gets the code slop warning, printed before any other feedback, one finding per test file:

```text
code slop warning: test too deep. Potential bad code structure detected.
<nature of the findings>
recommendation: <the fix>
```

- **Depth.** The depth is the number of links on the longest path of local library dependencies in what the test is
  built from, as the build tool gives it: Cargo's unit graph, or SwiftPM's target graph. Under Cargo the path starts
  at the tested package's library. When the package has no library, it starts at the test target's own local
  dependencies. Dev-dependencies start a path like normal ones. Build scripts and procedural macros are not counted.
  Under SwiftPM the path starts at each local target the test target depends on.
- **Too deep.** A test is too deep when its depth is more than 3 links.
- **No finding for end-to-end tests.** There is none for a test of a package with no library target, or of a package
  or target listed in `[feedback] programs`. Those are end-to-end tests, deep by design.
- **Python.** Python tests get no depth finding until Ting can answer a test's import depth. Jin reads no source
  and keeps no import graph of its own (rules 7.1 and 14.2).
- **The nature.** It names the tests, the depth, the longest path, and how many local units the test is built from.
  For example: `41 tests of resolve-rules are built from 82 local crates; the longest path has 5 links:
  resolve-rules → resolve-driver → store-kit → store → store-wal → kernel.`
- **The recommendation.** It names the first link on that path whose target is not listed in `[feedback] interfaces`:
  `make resolve-rules depend on an interface of resolve-driver, not on resolve-driver itself; test resolve-rules with
  a stand-in that passes that interface's contract tests.` It is left out when `[feedback] recommendations = false`.
- The warning follows rules 13.2 and 13.3: it never changes the exit code, and it names only tests selected in this
  run.

[Bob, creator]

Every tool fault whose cause is a rule of Jin's, not a failure, has one setting that overrides it, and its slower
path names that setting. The setting's default keeps the rule. Its line in rule 2.8 or rule 9 says its scope (the
call, the repository or the user) and its effect. No setting overrides more than one rule. An override either
completes the work by another route or with more room, and the call then ends as that work decides; or it keeps what
was done and leaves the rest, and the call still ends as the tool fault, naming what it left out. Work that could not
finish is never a pass, whatever the setting. [Bob via creator]

The tool faults, by their reason word:

| Reason | What Jin met | Slower path | Rule |
| --- | --- | --- | --- |
| `old-config` | A `jin.toml` in Jin 1's form | The steps to move it to this form, which Jin prints | 2.9 |
| `bad-config` | A `jin.toml` Jin cannot accept: not TOML, a table or key rule 2.8 does not name, a value of the wrong form, or a `jin.toml` Jin cannot read; the output names the file, the table and key, and what is wrong, or names the file as unreadable | That line fixed, then the same command | 2.8 |
| `tool-missing` | A runner's test tool that is not installed | The tool installed, then the same command | 11.6 |
| `no-package` | A Swift root with no `Package.swift` at it, or a Cargo root with no package at it and none inside it that its workspace lists | The package's manifest added at the root, or the root taken out of the runner's `roots` in `jin.toml` | 11.7 |
| `tool-failed` | A runner's tool that is installed but cannot be started, or cannot answer a question Jin asks it before any build or test (such as `rustc -vV` for the host, or the tool's environment); or a test process that could not start after the permit said yes, such as a test program Jin could not copy to run (rule 15.3); a build or listing that starts and fails is not this (rule 11.6), and a root's learn-calls (`cargo metadata`, `swift package describe`, `swift package dump-package`, rule 10.13) are its listing, so one that starts and fails, such as on a `Cargo.toml` Cargo cannot read, is a listing that fails; the output names the tool or test program and the command | That command run by hand until it answers, then the same command | 11.1 |
| `build-timeout` | A build past its deadline | A longer `[limits] build` | 10.13 |
| `listing-timeout` | A listing past its deadline | A longer `[limits] build` | 10.13, 11.6 |
| `record-timeout` | Jin did not record a test run within its deadline | The same command; the cause is Jin's, report it | 10.13 |
| `build-output-missing` | A build that ended well but left no test program where its tool said it built one, so that root's tests cannot run; the output names the program and the build folder; the other roots go on | The same command, which builds it again | 11.10 |
| `lock-stale` | A tracked `Cargo.lock` that Cargo would have to change to build or list a root (`--locked` refused) | `cargo update --workspace --manifest-path <root>/Cargo.toml`, then commit the `Cargo.lock` of the root's workspace, then the same command | 11.7 |
| `test-file-missing` | A test file Jin was to run was not there when it ran | The same command: the next listing drops a deleted file; if it repeats, report it | 6.8 |
| `no-runner` | A changed Rust, Python or Swift file that no runner covers; or `init` with no settings file to add to, where it finds no test tool at the repository's top folder to draft one from | A runner whose roots hold the file, or its folder added to a runner's `roots`; for `init`, the settings file written by hand with the level words and a `[[runner]]` table, as it prints, then `init` again | 11.9, 9.9 |
| `git` | A call to git that failed or passed its deadline. Not the question for the live folders and branches: in `prune` a failed answer is `store-not-ready` (rule 9.29), and in the prune a saving call makes it prunes nothing and is never a fault (rule 12.5) | The same command once git answers | 10.13 |
| `output-blocked` | An answer that its reader did not take within the deadline: the reader keeps its end open and reads nothing | The same command, with its standard output read as it comes or sent to a file; the saved results answer it without running the tests again | 10.13 |
| `shallow-clone` | A shallow clone, on a call that needs the repository's folder of the state folder | `git fetch --unshallow`, then the same command | 12.1 |
| `no-commit` | A repository with no commit yet, on a call that needs its store, its folder of the state folder or a base | The repository's first commit, then the same command | 12.1 |
| `no-progress` | `prove --within` that made no progress | A longer `--within`, or none | 10.5 |
| `ting-not-ready` | `prove` with an installed Ting not ready after its one wait, so nothing ran; or `init` with Ting not ready | The same command once Ting is ready; for `init`, or a `jin.toml` written by hand | 7.7, 7.8 |
| `store-not-ready` | Jin's store could not be read or written within its deadline, or cannot be used at all (it cannot be opened, a newer Jin wrote it, or it failed), before tests launched or after; the reason says which | The same command once the store is ready; if it stays slow, `cjin prune` first | 7.8, 12.3 |
| `left-out` | A picked test whose inputs the sparse folder does not hold, so its node is not proven, the output naming each root or path the folder lacks (4.9); or a changed test file the asked level cannot run (3.10) | Prove in a folder that holds it; or add its path to a zone, or declare a higher level | 4.9, 3.10 |
| `no-ting` | `init` with Ting unable to answer at all | The command that makes Ting answer, or a `jin.toml` written by hand | 7.7 |
| `listing-incomplete` | A runner's listing that ended well but did not list its tests whole, such as a list and a count that disagree, or that Jin cannot read whole (rule 11.6); in `init`, also any listing incomplete as rule 9.13 says | The same command once the runner lists its tests whole; for `init`, or the declarations written by hand | 9.13, 11.6 |
| `ceiling` | `init` with a pass that would go past its ceiling | A `jin.toml` written by hand | 9.18 |
| `file-exists` | `new-test` on an existing file | The declaration line added to that file by hand | 9.23 |
| `unknown-level` | A verb given a level (`--level`, or `new-test`'s level) that `levels` does not list. A test file that declares such a level is not this: it runs at every level and is named (rule 3.6) | A listed level, or the word added to `levels` | 9.23, 3.6 |
| `no-zone` | `new-test` with a zone level on a path in no zone | A path inside a zone, or the path added to a zone | 9.23 |
| `not-forgettable` | `forget` on a pass or a plain failure | `prove` after the change | 9.27 |
| `usage` | A verb or an option Jin does not know, an operand a verb does not take, one given without the option it needs, a `--zone` naming a zone `jin.toml` does not declare, a result id the store does not hold (rule 9.28), or a `--base` naming a revision git answers is no commit (`git rev-parse --verify --quiet --end-of-options <rev>^{commit}` exits 1, printing nothing; so a revision that starts with `-` is asked as a revision, never read as an option), named. Git that could not start, failed otherwise or passed its deadline stays `git`. Only a given `--base` can be usage; a default base (rule 9.2) git cannot give is `git` | The usage `--help` prints, or the same command with a zone `jin.toml` declares or a revision git resolves | 9 |
| `no-home` | A declared `outside` path starting `~/` when Jin was started with no home folder (`HOME`, or `USERPROFILE` on Windows, unset, empty, or not an absolute path), on a verb that reads the declared `outside` paths; the output names the entry | `HOME` (on Windows `USERPROFILE`) set to your home folder, or the path written as an absolute path, then the same command | 8.4 |
| `worktree-unresolved` | A worktree whose top folder Jin could not resolve to its real path, on a verb that matches reads against it; the output names the folder and the error the system gave | The same command from the worktree opened by its real path | 4.25 |
| `cannot-watch` | With `watch = true`, or a `[watch]` mode other than `"off"` that serves the call (rule 2.8), a call that runs tests where the system will not report changes in the repository's top folder, in a declared `outside` folder Jin can read and list, or in the temp folder Jin marks each run's end in; the output names the folder and the error the system gave | The same command once the system lets Jin watch that folder, such as with a raised watch limit | 12.2 |
| `no-temp-folder` | A test's scratch home, or the temp folder Jin marks each run's end in (rule 12.2), Jin could not make in the temporary folder (`TMPDIR`, or the system's when that is unset), so no test could start; or a mark in that folder Jin could not make or remove, so no run could be judged; the output names the folder and the error the system gave | The same command once the temporary folder is one Jin can write | 8.6 |
| `internal` | Anything else Jin could not go around | The tests run by their own tool, without Jin | 13.1 |

The feedback, by the rule that makes it:

| Feedback | Rule |
| --- | --- |
| The count of undeclared test files the change does not reach | 3.5 |
| Each undeclared test file a run selects, run at every level, with the line to add | 3.5 |
| A declared level not in `levels`: the file, the word it declares and the listed words | 3.6 |
| A new or changed declared test file in which the runner lists no test | 3.7 |
| A test that declares a zone level and lies in no zone: the file and the two fixes | 3.10 |
| A test written inside a product file: its cost and its fix | 3.8 |
| The count of files in no zone | 2.4 |
| A `jin.toml` that lists no `levels`: read as `zut`, `zit` and `rit`, with the line to add | 2.6 |
| `<test> is declared zut but reads <path> in zone <zone>` | 4.10 |
| How many tests were skipped, and which | 4.23 |
| A file the tool cannot collect, with what it printed; a listing that read a file git does not track | 11.6 |
| `Ting cannot yet say whether <test> reaches <zone> through its interface` | 4.12 |
| Each damaged record the store could not use, once, and why, and what that means for the call: in `prove`, its tests run fresh; in another verb, the record is missing as that verb says (`forget` names it and leaves it, rule 9.27; `show` names it missing, rule 9.28) | 12.3 |
| A run not kept because a file it read or is built from changed while it ran: the file, and the tests left to run | 12.2 |
| With `watch = true` (rule 2.8), a run not kept because the system's reports of changes during it came late: that they came late, past 5 seconds, and the tests left to run | 12.2 |
| With a `[watch]` mode (rule 2.8), a run not kept because the system said it lost reports of changes during it: that the reports were lost, and the tests left to run | 12.2 |
| A change that reaches a zone's public interface | 5.3 |
| A level with no tests holds | 5.8 |
| A test that gave the same fault on two consecutive attempts, said once without quoting the fault again; the stored finding keeps the fault's text for `show` | 13.1, 9.28 |
| Under `--zone`, how many tests at the level asked sit above the zone, and that the command without `--zone` reaches them | 5.2 |
| A program the tracer could not see through a fault of its own: the reason, and the tests whose results stand, or for a listing the root it was listing | 11.5 |
| A picked id no listing names now: dropped, and the tests picked in its place | 6.8 |
| How many tests are marked ignored, and the option that runs them | 6.9 |
| How many undeclared tests with no level to run at were left out, held by no receipt | 3.5, 4.6 |
| Each picked test whose inputs the sparse folder does not hold, left out, by name | 4.9 |
| How many tests Jin could not place, each by name, run at the lowest level of their target | 7.5 |
| Each path Jin may not read, once, with the tests that depend on it | 4.25 |
| Why a test above a zone reruns where code goes around the interface | 7.3 |
| A note from Ting, as Ting gave it | 7.7 |
| A wide run with no Ting installed: `full set, Ting not installed`, before the run and in its last line | 7.7, 7.8 |
| A full run with Ting not ready: `Ting not ready`, once | 5.5 |
| A full run that ended before its size line: `full run: <because>`, once | 5.5 |
| The size of the run before it starts | 9.3 |
| A change taken against a default base for want of an upstream (the fork point from `develop`, else `HEAD`), and the option that names a base | 9.3 |
| A slow test | 10.6 |
| A test, or a file, unusually slow compared with its peers: its time, the peer median and the ratio | 13.7 |
| A saving call's prune the store refused or failed, with the reason, once | 12.5 |
| Why a call under `--within` made no progress | 10.5 |
| A program's output held open after it exited: not read past 2 seconds; the program and the process that held it | 10.12 |
| A tool that builds all its test targets | 11.4 |
| `code slop warning: test too deep`, printed first | 13.4 |
| A fault log Jin could not write, once per call | 13.5 |
| Reads not observed: test tools run untraced, and programs the system protects from tracing | 11.5 |
| A program whose inputs nothing tells: the program, `inputs not known`, and the tests whose results cover the repository | 11.5 |
| Which commit's test build cache a run started from, or that it had none | 11.10 |
| A folder Jin could not remove (a working folder, a staged program folder, a temporary folder or a cache it lets go): its path and the reason | 11.10 |
| A Cargo test binary whose listing Jin could not read: the binary, the listing and the line | 11.11 |
| A test file run still going, on standard error at 30 seconds and at each doubling | 13.6 |
| A call with no recorded end (`prove`, `init` or `forget`), in `show` | 12.6 |

13.5 Every tool fault a call meets is written as one line to the fault log that the code-chi tools share,
`~/.local/state/code-chi/tool-faults.log` under the home folder Jin is given, on every system and whatever
`$XDG_STATE_HOME` says. The home folder is the caller's own, as rule 8.6 takes it: `$HOME`, or on Windows
`%USERPROFILE%`, where `$HOME` is never read; never `%LOCALAPPDATA%`.
A tool fault is anything Jin meets other than a failing test or build: what it ends on (exit 4, rule 13.1), and
what it goes around by a slower path: a wide run because no Ting is installed (rule 7.8), a Ting
not ready in a full run (rule 5.5), a program the tracer could not see through a fault of its own (rule 11.5), and a
check of stored results that reached its deadline (rule 10.13). This holds under `--full` too: a fault met is written
whether or not it changed what ran. Jin writes the log at the program's edge, once, before the call's ending is
printed; what it writes is each fault the call
met: the one it ended on, each named before its last line (rule 9.1), `output-blocked` included, and each it went
around. Every reason word of rule 13.1 can appear. The slower paths are only the four above: a store Jin cannot use
is never gone around (rule 7.8), so `store-not-ready` is the fault the call ends on or one named before its last
line, met when the store first failed for the call. [answer]

- **When.** Jin records when it meets each fault, and writes one line for each tool and reason in a call, whatever
  exit code the call ends with. The line's `time` and `minutes_lost` use the moment the fault was met, never the
  moment the line is written. A fault met in a call that a failing test or build ends is still written.
- **The line.** One JSON object on one line, with these keys in this order:
  - `time`: when Jin met the fault, in UTC to the second, as `2026-12-18T19:20:00Z`;
  - `tool`: `ccting` for a fault in Ting, `ccjin` for every other;
  - `version`: that tool's version as Jin knows it, or `unknown`. Jin's own is what `cjin --version` prints after the
    name, as `2.1.1 (fb7aba6502bc)`;
  - `reason`: the reason word (rule 13.1); for the slower paths, `ting-not-ready` for a wide run or a full run with
    Ting not ready, `untraced` for a program the tracer could not see, and `check-deadline` for a check of stored
    results that reached its deadline;
  - `folder`: the full path of the repository folder the call ran in;
  - `minutes_lost`: a number, the minutes from the start of the call to the moment Jin met the fault, to a tenth.
    It is a floor: what the fault costs afterwards is not Jin's to know (rule 13.3).

  A line is at most 2,048 bytes. A folder path too long for that loses its start and keeps its end. This is the line
  Dan's fault-log writer makes, so Dan's reader, and the alert built on it, read Jin's lines as their own.
- **How.** Jin makes the log's folder when it is missing and appends the line in one write, under an exclusive lock on
  the file of the kind Dan's writer takes (`flock` where the system has it). A log Jin makes is readable by its owner
  only. Jin waits at most 2 seconds for the lock, then appends without it.
- **When it cannot.** A log Jin cannot write is said once in the call's output, as a finding (rule 13.2), and changes
  nothing else:
  not the exit code, and no line about the log is written.
- **Only facts.** The line names a tool and a reason, never an owner (rule 1.4). What follows from it, such as an
  alert when the same reason comes twice in an hour, is the caller's.
- **Tests.** The path follows the home folder, so a test that runs Jin gives it a throwaway home, and a test's
  faults never reach the shared log.

[Bob, creator, answer]

13.6 When a test file's run has gone 30 seconds without ending, Jin prints one line on standard error naming the file
and the elapsed time. It prints another at each doubling of that time, while the run continues.

Slow feedback names a test only when its own time was measured. Where the tests of a file run have no time of their
own (rule 10.6), only the file can be named slow, by rule 13.7's rule for a file's time and its line, never one of
its tests.

Progress lines change no limit, result or exit code. [Bob]

13.7 A test unusually slow compared with its peers gets one feedback line. It is advice only: it changes no verdict,
receipt, limit or exit code (rule 13.2). It surfaces an outlier among the tests beside it; it does not measure how
complex a test is, and its figures may be revised as evidence comes in.

- **The rule.** A test is unusually slow compared with its peers when its time measured in this call is at least 5
  seconds and at least 10 times the median of the times measured in this call for the other tests of its file, and at
  least four tests of that file, it included, were measured in this call. The median of an even count is the mean of
  its two middle times.
- **When only a file's time is known.** The same rule applies to the files of one root: a file whose time measured in
  this call is at least 5 seconds and at least 10 times the median of the other files of that root measured in this
  call, with at least four files measured, it included. The line names the file (rule 13.6). Only files measured as
  whole runs take part, as the one judged and as its peers: a file whose tests have times of their own in this call
  is judged by the rule above, and its time is no peer here, since it is often one test run alone. A file's root is
  the root of its runner in `jin.toml` (`roots`, rule 2.8) whose folder holds the file; when roots nest, it is the
  deepest of them. That holds for every runner, a pytest or Swift file included, and changes no stored id.
- **The line.** `<test> is unusually slow compared with its peers: <time>, peer median <time>, <ratio> times`. When the
  peer median is 0, the ratio is not defined and the line ends after the median. The times are printed as the report
  prints durations, and the ratio to one decimal, rounded half up (`12.4 times`). Whether a test qualifies is decided
  on the exact numbers, never the rounded ones.
- **What it never uses.** No Ting, no load of the machine (rule 10.8), no stored duration and no time on its own: a
  test that is slow but not slow beside its peers gets no line. A test past its own limit is rule 10.6's slow test,
  not this one.

[Bob]

## 14. What was removed from earlier versions

14.1 From Jin 2.0 the rebuilt Jin keeps the body: the small crates and their contracts, the database store, one
identity per test, result ids, disputes and `forget`, the runners, and never falling back to running more, but on a
slower path a rule names (rule 1.6), such as a wide run when no Ting is installed (rule 7.8). From Jin 1 it keeps
levels, and reading a left-out file from the git index. [design, Bob]

14.2 Removed from Jin 2.0: the recording run and the refusal to work without one; selection by read set alone; the
Python environment fingerprint; tool-changed batches; lock-file and toolchain rows; whole-repository planning that
loads all history; the prove over a whole publication tip; and Jin's own import-depth graph. [design]

14.3 Removed for good: receipt files in the tree, the `.jin/` folder, hand-written covers, and any text naming the
version-control tool earlier versions were built around. [design]

14.4 Removed by the rulings: the `level` setting on a test root in `jin.toml` (the declaration replaces it); the
batch limits of 60 tests and 6 minutes; the refusal of a test written inside a product file; and the refusal of a
listed test Ting cannot place. [r17, r47, r19, r81]

14.5 Removed by house rule 3 (Bob, 18 December 2026: only a failing test or a failing build may stop work; rules
about form warn and count, and never refuse): the refusals of a test file for its level line. Those were a file with
no declaration (rule 3.5), a declared word not in `levels` (rule 3.6), a declared file in which the runner lists no
test (rule 3.7), and a zone level on a file in no zone (rule 3.10). [Bob]

14.6 Also removed by house rule 3: exit 3 and every refusal. What a verb refused before now warns and goes on (a
`jin.toml` with no `levels`, rule 2.6), is a stop (a root whose build fails, rule 11.6), or is a tool fault that
names its reason and its slower path (rule 13.1). No wait is without a deadline (rule 10.13), and no mark a dead
process left holds anything back (rule 10.14). [Bob]

## 15. What each zone promises the others

What a call into a zone guarantees, and what the zones above it may rely on. The names and signatures are Ting's to
show from the code (ADR 0064); only the promises are written here. A zone with no entry promises nothing beyond the
rules above.

15.1 **The procedure (core) to the program (cli).** A proof hands back what the call did together with how it ended,
on every ending, an error included, and a call the bound or a stop cut that ends with its line (rule 10.3): the tests
it launched and stopped, the roots whose whole listing the store took, and the faults it met, summed over every
attempt the proof made inside the call (a wide restart included). A listing counts only once the store has taken it:
one the store refused, a kept listing only read, and a `--plan` call count nothing. The program decides the bound
line, work left and no progress (rules 10.5 and 10.10) from what the call did, never from how it ended alone, so a
call that launched tests or saved a listing and then ended on an error still counts them. Each fault it hands back,
and each fault any other call into core hands back, `init`'s listing of the roots included, carries the moment the
call first met it, measured from the call's start on the call's clock, the earliest when the same tool and reason is
met again in any attempt, so the program writes the fault log from it (rule 13.5). Each ending it hands back says its
kind apart from its text: work cut by the bound, a signal or a limit, with which one; a stop, a failing test or build
(rule 9.1); or a tool fault, with its reason and slower path. The program decides the exit and the last line from
that kind, never from the text, and prints the text as given. Each stop it hands back also carries the moment the
call met it (rule 9.1), on the same clock. A call has one clock and one start: every moment, a fault's, a stop's or
a cut's, and the bound's deadline, which is that start plus `--within`, is measured from it. Each moment is taken
where the thing was met, in whichever zone met it, never by a later handler, and every zone hands it back with what
it met across its interface. Each failed root is handed back with its own line and its moment, and one whose listing
ended as a tool fault with that fault too. Core gives the program the one placement of a failed listing's stop among
the lines, and the program places none of its own; that stop still exits 1. [answer]

15.2 **The rows source (core) to the runners and the procedure.** What a result carries from declared `outside`
folders comes through the rows source, as rules 8.4, 8.5 and 12.2 say:

- **The shared walk.** The declared `outside` files and folders it gives are the call's one walk, the same answer for
  every result, until the source is told a build ran. It gives each declared path in its key form (rule 15.8), the
  one form every read is keyed in, so a read matches whichever form it arrived in, and each declared file once, under
  the one name
  rule 8.4 gives it. A member of a declared folder that is a special kind, or a link to one, is that one file,
  unreadable (rule 4.25); the folder's names stay whole, since its name was read.
- **A fresh look.** Asked for the folders as they are now, it looks at the disk again and gives that look to compare
  with the shared walk, to see a change while a run ran. The look never replaces the shared walk.
- **The reports through the settle window,** with a `[watch]` mode other than `"off"` (rule 2.8). It gives the
  reports taken before the call's one deadline (rule 12.2): each path for `"files"`, each folder for `"directories"`,
  and that the system lost reports when it says so. It answers once the deadline has passed. A watch the system will
  not give is `cannot-watch`. It never gives a late answer.
- **The reports through a run's end,** with `watch = true` (rule 2.8); by default it asks the system for no reports
  and gives none. Asked what came and went during a run, it answers only once the report of
  the run's closing mark has arrived (rule 12.2). It has two other answers, kept apart. When that report misses its
  deadline (rule 10.13), it answers that the reports came late: the run is not kept and the call exits 5. When Jin
  could not make or remove the mark, it answers that the mark failed, with the system's error: the run is not kept,
  and the call ends as `no-temp-folder`.
- **After a build.** Told that a build Jin ran has ended, it drops what that build may have rewritten, the shared
  walk included, so its next answer is a fresh walk. A build is a process whose work is making what the tests run
  from: a compile, a build script, or reading a package manifest by running its code, such as `Package.swift`; it has
  ended when that process exits, and each is told once. A process that only runs code already built, such as a test
  run or a listing that runs a built test program, is no build: what it changes is seen by the fresh look above.
- **A bound.** Given an instant, no walk it makes runs past it. A walk cut short gives no listing: what rests on it
  reads as not checked, never as a whole listing and never as unchanged. The instant is the check's deadline (rule
  10.13), and it never cuts the three readings that rule keeps out of the check: the shared walk of the declared
  `outside` files as they are now (rule 8.2), a failed listing's look for gone files (rule 11.6), and, under a
  `[watch]` mode (rule 2.8), the look for the folders links lead to from each root the call will list (rule 12.2).
- **What changed while a run ran.** The reports of writes and of names added or removed during a run (rule 12.2)
  name each path as the row that would hold it does: relative to the repository's top folder inside it, and in the
  form a declared `outside` row carries outside it, made by the one function that writes those rows, never a second
  one. Each gives the kind of what it names when the system gave one, and none otherwise.
- **The end look.** Asked whether a file the run read or a folder it listed changed during the run, or whether a
  path it read as absent still holds (rule 12.2), it is asked only of the run's inputs, paths inside the repository
  or declared `outside` (rule 8.1). It takes the run's own evidence from the trace: the names the run made, those
  it removed, and each rename as the name it went to and the name it came from. A rename that leaves a new name at
  its source, such as a Linux whiteout, also made that name, so it is among the names the run made, as any file the
  run created is. An untraced run gives no evidence,
  and then every listed folder whose names differ has changed, and no path read as absent is one the run made. The
  evidence explains a difference only as rule 12.2 says; the source
  never takes a name as the run's own for any other reason.
- **What the walk passes over.** It gives the one answer to whether a path, or any folder above it, is one the walk
  of a root's listing passes over (rule 11.6), so every zone that compares a folder's names (rule 4.25) passes over
  the same names.
- **A declaration it cannot resolve.** Its answer for the declared `outside` paths fails, naming the entry, when a
  declared `outside` entry cannot be resolved, such as a `~/` path with no home folder (rule 8.4). The caller ends the
  call as the tool fault that rule names. A verb asks for those paths when it first judges whether a stored result
  or receipt holds on this code, since their bytes are part of that (rule 8.3): `prove`, `proven`, and `forget` when
  something is stored for it to judge, whatever its keys turn out to be. A verb that judges nothing, or ends before it
  does, such as `forget` with nothing stored, never meets this fault. [answer]

15.3 **The launch permit (runners, with its guard joined by cli) to every launcher and the procedure.** One permit
per call answers whether a test process may start now, as rules 7.8, 10.3 and 10.4 say:

- **Guarded from the start.** The permit is made with the guard of rule 7.8, which says whether the store and Ting
  checks have passed. It answers no to every look and ask until they have. No permit exists without that guard, and
  every launcher holds this one permit.
- **A look.** Asked only to look, as the procedure does before it prepares or builds, it says whether a run of that
  need fits and commits nothing.
- **An ask.** Asked by a runner right before a test process starts, after any build and any listing of the test
  program, it checks and takes the time as one step: of asks made at once, only one can take the first launch.
- **No after the end.** Once the bound has passed or Jin was told to stop, it answers no to every look and ask.
- **Which end.** That no names which end came first, by rule 10.5: the bound when it passed first or at the same
  moment as the stop, the stop when Jin was told to stop strictly before the bound passed. The permit holds both
  moments on one clock (rule 15.4), and no other part decides this. The guard's no says only that the checks of rule
  7.8 have not passed, and names no end.
- **What counts.** A yes is never given back. A run counts as started only when its test process started: a yes
  followed by a process that could not start counts no run, and is the tool fault `tool-failed`, or `tool-missing`
  when the program is the runner's own test tool and it is not installed (rule 13.1). A build or listing cut before
  its test process started is no run started either; its tests are work left (rule 10.5). These are the test runs
  started that rule 10.5 counts. The runs Jin ended that rule 10.10 counts are wider: they take in builds, listings
  and calls to git and Ting, so a build the stop ended counts there and not here. A
  process that started stays started, whatever happens after: a wait on it that fails never makes it one that could
  not start. When Jin stopped it, for its own limit, the bound or a stop, before any wait on it failed, why Jin
  stopped it decides how it ended, and the failed wait adds nothing (rules 10.3 and 10.10). So does a failed wait Jin
  first sees at or after the moment the bound passed or Jin was told to stop: that end decides, and the run's
  unfinished tests are work left. A wait that failed strictly before Jin stopped the run is the run's first end
  (rule 10.10), so Jin did not stop it, whatever Jin did after. When Jin did not stop it, Jin cannot read how it ended, so it could not finish, never a pass: the tool fault
  `internal` (rule 13.1), never `tool-failed`, since the process started, naming the test program and the reason. It
  is met when Jin sees the failed wait, carried with that moment (rule 15.4), never as text alone, and ranked as rule
  9.1 says. A result the tool had already reported for one of the run's tests stands (rule 4.21); a test with none
  gets no result, never an error, since an error is the test's verdict and this is Jin's. It is named with the fault,
  and the next call runs it. Every fault a runner meets in a call is handed back, each with its moment, never only the
  first. Either way, everything the run started is ended as rule 10.10 says. [answer]

15.4 **The moment of the stop (runners) to the procedure.** Runners gives the moment Jin was first told to stop (rule
10.10), on the same clock as the call's bound (rule 10.3), so the procedure can tell which came first (rule 10.5,
where a signal at the same moment as the bound counts as after it):

- **Before a stop.** It gives no moment until Jin has been told to stop.
- **After a stop.** Once the stop is recorded, it gives a moment whenever runners says Jin has been told to stop, so
  the two answers agree from then on. Only while the stop is being recorded may one answer come before the other.
- **The first one.** A later signal never moves it.
- **When a fault was met.** Runners stamps each fault it hands back with the moment it met it, on the same clock as
  the call's bound and the moment of the stop, so rule 15.1's met time is when the runner met it, however late the
  procedure reads it. The moment is taken before runners waits on anything more: a process, the store, a lock or
  another root. A fault that ends the runner's call may be stamped as the call hands it back, since nothing is waited
  on in between. A fault the call carries while it goes on working, such as one root's fault while the call lists or
  runs others, is stamped where it was met. The procedure never stamps a fault runners hands back. [answer]

15.5 **The build chain of a case (runners) to the procedure.** Every runner answers, for a test case, the rows of the
chain rule 4.13 names, so the procedure can tell a result older than that kind of input (rule 4.13):

- **The rows it records.** The rows are the same rows the runner records for that case's build, made the same way,
  so a result recorded with them never lacks one.
- **No chain.** A runner whose tool has no such chain says so for itself; no runner is taken to have none by default.
- **An unknown.** A runner that cannot tell a case's chain says so, and the procedure counts that case's stored
  results as lacking a row of it: a pass is missing and runs fresh (rule 4.13, where an unknown counts as in).
- **The judging.** The procedure, never the runner, decides from the chain which stored results are older, in every
  verb that judges them. [answer]

15.6 **The stored history (store) to the procedure and the program.** Asked for the stored results of some tests,
every store answers each test and code with its whole history, as rules 4.20, 12.3 and 12.5 say:

- **What it gives.** Every record of that test and code that is not forgotten (rule 9.27), oldest first. Each record
  carries the time it was stored and the build of Jin its versions name, or none where they name none.
- **What it cannot read.** The store names each record of the history it cannot read and says what is wrong with it
  in plain words (rule 12.3). Beside those records it still gives the ones it could read. A record it cannot read
  never makes the history missing on the store's word: the newest record decides, as rule 12.3 orders them, so a
  history whose newest record cannot be read is missing, and one whose newest result can be read answers from it,
  passing over the older records it cannot read.
- **Who decides what cannot be read.** The store decides: a field, the versions, the inputs or the code. A record
  whose code cannot be read is in the history of every code of that test whose newest result is not newer, and of
  every code where the test has only skips. An equal time is not newer, and a record whose time cannot be read counts
  as newest (rule 12.3).
- **Who decides what answers.** The caller decides, never the store: the newest outcome, what holds, and whether this
  Jin can give the build a record names (rule 12.5).
- **Which runner's forms.** The store judges each kept row's skip forms (rule 4.23) by the kind `jin.toml` declares
  for that row's runner, given to it when it is opened, and judges a row it saves the same way, by its run's runner.
  That row's runner is the one its test's id names, the text before the id's first `:`, never a kind read from that
  name. A row whose runner `jin.toml` no longer declares gets no runner's form.
- **Every store alike.** The database and every stand-in give the same history for the same records, as the store's
  one contract suite proves. [answer]

15.7 **The call records Jin cannot read (store) to the program.** Asked once the call's store work is done, every
store hands back each call record and each hold it could not read during this call, as rule 12.5 says:

- **What it gives.** Each such record once, however often the call read it, with its kind (a call record or a hold),
  what names it, and every reason met at any read, each once, in plain words. The program names each one among the
  call's findings (rule 12.5).
- **What it leaves out.** A record the call never read, such as one removed only because it is no longer among the
  20 newest calls, is not handed back.
- **Never a fault.** Handing these back reads nothing more from the store: it gives what the call's own reads met,
  the prune's included, so no read deadline counts it, and a store past its window is still asked (rule 12.3). It
  cannot fail, and it never makes the store one Jin cannot use.
- **Every store alike.** A store that cannot hold such a record, as a stand-in kept in memory cannot, hands back none.
  The store's one contract suite proves both: the database's damaged rows come back, and a stand-in gives none.
  [answer]

15.8 **The plain form of a path (plain-path) to every zone that compares paths.** One crate gives the forms rule 8.1
judges paths in, and every zone that compares a path with the repository's takes them from it, never from a copy:

- **The plain form.** A verbatim path (`\\?\` or `\??\`) followed by a drive (`X:\`) gives that drive path, and one
  followed by `UNC\` gives `\\server\share\...`. Any other path, a volume GUID path included, is given back unchanged.
  It reads nothing and gives the same answer on every system.
- **Opening a path in its plain form.** A zone that keeps a path in its plain form may also open it in that form. On
  Windows the system's file calls add the verbatim prefix themselves to an absolute path past the old length limit,
  so the plain form opens the file the verbatim one names. A part ending in a dot or a space is the exception: Windows
  trims it from a path with no prefix, so a path holding such a part is opened in the form it was given.
- **The canonical form.** The path as the file system resolves it, given in its plain form. Where the file system
  cannot resolve the whole path because a part is missing, the named variant resolves the longest part that exists
  and keeps the missing parts as given.
- **The key form.** The path with every part but the last resolved as the canonical form resolves them, missing parts
  kept as given, and the last part kept as given when it is a name, so a link is keyed as itself; given in its plain
  form. A final `.` or `..`, or a trailing separator, is not a name: it names a folder reached by resolving, so the
  path is resolved through it. Every read
  and every declared entry is keyed in this one form, so a read and the entry it matches never differ by a link or a
  verbatim prefix. A program a run started is a read here: it is kept in the key form too.
- **Which file, and what is kept.** A question about which file a path reaches takes the canonical form: whether a
  program or a read is a file a build made, and what a write changed. So a write is named in the canonical form, and a
  write through a final link names the file the link reaches. A read is compared with those in the key form it is kept
  in and is never resolved again to compare it. So a read of a link's own name is never a read of a file the run made
  (rule 11.8), and the link stays an input as its target text.
- **A part that cannot be resolved.** Where a part cannot be resolved for an error rule 4.25 does not call absent,
  such as a reserved device name as a folder on Windows, the named variant gives the path resolved up to that part,
  then that part and every part after it as given, in plain form, and says it did not resolve. A traced read or a
  named read of such a path is kept under that form as unreadable (rule 4.25), and a write to it is named by it; it is
  never dropped, and never a read the trace lost (rule 11.5), since the trace saw it. A caller that is not reading a
  trace may still take the error instead. Inside or outside the repository is judged on the plain form first (rule
  8.1), so such a path outside it and not declared gives no row at all. A name the trace shows the run made, removed
  or renamed is kept the same way, under that form and saying it did not resolve, each side of a rename apart. Such
  a name is not the run's own in any folder, so it explains no folder's move at the end of the run (rule 12.2).
- **A relative path with no known folder.** A traced path that is relative, where the trace does not give the folder
  it was named in, is never resolved against Jin's own folder or any other. It is kept apart, and the run is one whose
  trace missed a read (rule 11.5): its result is inputs not known.
- **Every caller alike.** procio's tracer, the runners, the rows source and the program take the same functions, so
  two zones never disagree on whether a path is inside the repository. [answer]

15.9 **The file of a case (runners) to the procedure and the program.** Given a test case, the runners give the file
it belongs to, and every zone that names or matches a case's file takes it from them, never builds its own:

- **One form.** The file is written in rule 8.4's one form, so it reads back to the exact bytes and matches what a
  result carries.
- **A target as a folder.** A test placed by its target as a whole (rule 7.5) belongs to the target's folder, given
  with its trailing `/`.
- **A runner's own answer.** A runner that knows a case's file better gives its own; every other runner gives this
  one. [answer]
- **A file it cannot give.** When the runners cannot give a listed test's file, the root's listing cannot be read
  whole: it is the tool fault `listing-incomplete` (rule 11.6), naming the test and the runners' reason, and nothing
  of that listing is kept. Its tests are unknown, never absent, and no test is kept without its file. Told to stop
  while giving it, Jin ends as rule 10.10 says.

15.10 **What a path is, without waiting (read-regular) to every zone that reads a path's state.** One crate learns a
path's kind and reads it as rule 4.25 says, and every zone that reads a path for its state takes it from there, never
from a copy:

- **The look.** It says what a path is (a regular file, a folder, a special kind, absent or unreadable) without
  reading its bytes and without waiting, even when the path turns into a special kind while it looks, and, for a
  regular file, whether Jin may read its bytes. A caller that asks only whether a path is there takes the kind; a
  caller that asks whether a read would be denied takes the second answer.
- **The kind alone.** For a caller that needs only what a path is, a second look gives the kind (a regular file, a
  folder, a special kind, absent or unreadable) without ever opening the path, and says nothing of whether its bytes
  may be read. A caller that needs readability takes the look above.
- **The read.** It gives a regular file's bytes, and otherwise what the path is, the same way. A caller that needs the
  bytes asks for the read, never the look and then a read of its own.
- **One mapping.** Absent only where rule 4.25 says absent; every other error is unreadable. A link followed to what
  it reaches is absent when it reaches nothing, to both looks and the read. A runner that must judge a file it could
  not collect (rule 11.6) asks the look, never a read of its own. [answer]

15.11 **The listing of a root (runners) to the procedure.** A runner's listing of a root says one of two things, as
rule 11.6 says:

- **Listed.** The tests it found, and each file the tool could not collect, with what the tool printed for it and
  whether Jin's look (rule 15.10) finds it unreadable. A root with such files is still listed. A Cargo test binary
  whose listing is unknown is such a file, shown by its target's source file (rule 11.11). With them, the role rule
  3.4 gives each file the listing places a test in: a test file, or a product file that holds tests. A doc test is
  placed in the source file it is written in, so it gives that file its role like any other test. A test placed by
  its target as a whole (rule 7.5), such as a Swift test declared in more than one of its target's sources (rule
  7.6), is placed in the target's folder (rule 15.9). When the target is a test target (a Swift test target, or a
  Cargo target of any kind but a library or binary, such as one under `tests/`), that folder is a test file's, and
  every file under it takes that role for it. A library or binary target's folder takes no role from it: such a test
  is not known to be written inside product code, nor in a test module of its own (rule 7.5), so it makes no file
  under the folder a test file, and those files take only the roles their own placed tests give. A file the
  listing places no test in has no role. The procedure keeps the roles with the listing and reads which files are test
  files from them (rules 3.3, 3.12), never from a file's path.
- **Not listed.** Why the root could not be listed. Only such a root is left pending; a file the tool could not
  collect never makes its root so.

With either, the runner gives the moment the root's listing was met, which rule 9.1 ranks a listing stop by: when
the step that decided it ended. A build that failed is met at the build's end; a listing that failed after a build
that ended well, or with no build, at the listing's end; a listing that ended well at its end. A runner that keeps no moment gives
none, and the procedure ranks that stop by the moment it received the listing. A root left pending because the bound,
a stop or a limit cut its build or listing has no such moment, since no step decided it: it is no listing stop, and a
fault its build or listing met ranks by the moment that fault was met (rule 15.1), never by a listing moment. [answer]

15.12 **Feedback lines (runners) to the call's findings.** Each feedback line a runner notes, such as a folder Jin
could not remove or a cache it did not place (rule 11.10), is given to the call once, in the order it was noted, for
the call's findings (rule 13.2): never twice, never dropped, and never a fault. A line that names a path names it in
its key form (rule 15.8), so two names for one folder are one line. [answer]

15.13 **The base commit (the program) to the procedure and the runners.** The program resolves the call's base
(rules 9.2 and 9.3) to one commit, once per call, `--plan` included, since resolving reads and writes nothing (rule
9.5). It gives that commit to the procedure, whose scope takes the change against it (rule 6.3), and to every runner
that keys a cache by it (rule 11.10). Neither the procedure nor a runner resolves a revision itself, so the whole
call works from the same commit. A base that names no commit is
said once, by the program, as rule 13.1 says: a given `--base` as `usage`, a default base as `git`. [answer]

15.14 **What a fault at a launch ends (runners) to every launcher and the procedure.** Runners gives one answer, for
a failed build or a tool fault met at a launch, of what it ends, as rule 10.4 says. There are three answers:

- **Its root.** A failed build ends its own root's launches (rule 11.6).
- **Every launch.** A tool fault no launch can go around ends every launch: `no-temp-folder`, and a store that
  cannot take a result. That store is one that cannot be used (rule 7.8), or one that refused a write because Jin
  opened it read-only, whose reason is `internal` (rules 9.5 and 9.8). Every later save would meet the same refusal, so it
  also ends every later save in the call.
- **Its runner.** Any other tool fault ends that runner's launches.

Every launcher and the procedure take what a fault ends from this one answer, and no other part decides it. A fault
added to rule 13.1 that no launch can go around is added here in the same change. [answer]

Where the answer travels inside a fault's line, as a mark on a failed build's line, runners also give the one way to
read that line without its mark. Every zone that shows or compares such a line takes it from there, and none reads or
removes the mark itself. [answer]

15.15 **The listing notes (core) to the program.** Core keeps a note of each listing of a root: how it ended, and the
roles of its files (rule 15.11) when it ended well. The newest note of a root decides, whatever it holds:

- **A listing that failed** is noted with no roles, also when it is not kept as a failure (rule 11.6) and when its
  state cannot be read. Such a note never answers as a kept failure; it only stands as the newest. A listing past
  its own limit (`listing-timeout`) is such a listing. One the bound or a stop cut did not end, so it is not noted,
  and the note before it stays the newest. Under a `[watch]` mode other than `"off"`, a note settles with its
  listing, and goes with a listing not kept, so again the note before it stays the newest (rule 12.2).
- **A listing that ended well at a state that cannot be read** is noted with its roles, since they are the files'
  roles now, but never answers (rule 11.6).
- **No older note stands in** for a newest one that failed, holds no roles, or cannot be read: the roles `tests-for`
  reads are none there (rule 9.26), and a later listing carries forward roles only from the newest note.
- **The program reads notes only through core,** never their layout: the newest note's roles for `tests-for`, as
  stored, with no check of what changed since; and for `show` (rule 9.28), each configured root's listing answer as
  rule 11.6's "A listing answers only where what it read is the same" gives it now, a kept failure answering before a
  listing that ended well. [answer]

15.16 **How git is started (procio) to every zone that starts git.** procio, the one place that runs another
program, gives the one way to ready a git command, and every zone that starts git, in its code or in its tests, takes
it there, never from a copy:

- **What it removes.** The variables that tell git where a repository is (`GIT_DIR`, `GIT_WORK_TREE`,
  `GIT_COMMON_DIR`, `GIT_INDEX_FILE`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`,
  `GIT_CEILING_DIRECTORIES`, `GIT_DISCOVERY_ACROSS_FILESYSTEM`, `GIT_NAMESPACE`, `GIT_PREFIX`), the ones that change
  how it reads a path (`GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`, `GIT_NOGLOB_PATHSPECS`,
  `GIT_ICASE_PATHSPECS`), and the configuration a parent git passed down for one call (rule 11.8's git
  configuration paragraph). The config files the caller's git reads stay, as that paragraph says.
- **Its repository by name.** A git that Jin or a test starts names the folder it works in (`git -C <folder>`),
  so what it changes is never found from a variable the caller set.
- **Below every caller.** procio depends on no crate of Jin's above it, so the store, the edges, the program and
  their tests reach it with no dependency on the runners. [answer]

15.17 **The settlement (store) to the procedure.** Under a `[watch]` mode other than `"off"`, every store keeps what a
call hands it unsettled, and saves it only when the call settles it, as rule 12.2 says. This promise says only who
does what; rule 12.2 says what settles and when.

- **What it holds back.** Until the call settles them, a result, a root's listing, a build record and a listing note
  the call handed over replace nothing, answer no other call and are in no stored history (rule 15.6).
- **Who decides.** The procedure decides what is withdrawn and when the call settles. The store judges no report, and
  saves what is settled in the order rule 12.2 gives: by when each run ended, as measured.
- **What it never saves.** What a call never settled, because it was withdrawn or because the call was killed or told
  to stop. What a dead call left unsettled is removed as rule 10.14 says.
- **Every store alike.** The database and every stand-in hold back and settle the same, as the store's one contract
  suite proves. [answer]
