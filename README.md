<img src="docs/assets/jin-hero.png" alt="Code Chi Jin. Keep the test receipt." width="100%">

<div align="center">

# Code Chi Jin

### Run the tests a change needs, and trust the ones that already held.

[First success](#first-success-in-five-minutes) · [Install](#install) · [Moving from Jin 1](#moving-from-jin-1) ·
[Adding a test](#adding-a-test) · [Levels and zones](#levels-and-zones) · [Commands](#commands) ·
[Reading the result](#reading-the-result) · [For agents](AI_START_HERE.md) · [Specification](docs/spec/SPEC-jin.md)

macOS | Linux | Windows

[![release](https://img.shields.io/github/v/release/codedaptive/jin?label=release&color=success)](https://github.com/codedaptive/jin/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

</div>

Code Chi Jin (`cjin`) is a command you run in place of running tests, as you would run lint. Given a change and a
level, it runs the tests that change needs, says which tests it did not run and why, and points out tests that are
not earning their place. It reports what it found and exits with a code; what the result blocks is yours to decide.

## Why it exists

Coding agents rerun whole test suites because "only a run I made can be trusted", and they write tests that prove
nothing new. Both cost time and hide the tests that matter.

Jin keeps a **receipt** for each part of the repository that passed: these tests, at this level, passed on this
code. When the code has not been edited, the receipt answers and nothing runs. When it has, Jin asks
[Ting](https://github.com/codedaptive/ting) what the edit reaches and runs those tests, and no others. A new
compiler or package does not make a receipt stale; only an edit to the code or the test does.

Receipts and results live in one database per repository on each machine, shared by its clones and worktrees. The
state folder is `ccjin` under `$XDG_STATE_HOME` when that is an absolute path, else `~/.local/state/ccjin/`
(`%LOCALAPPDATA%\ccjin\` on Windows); set `CJIN_STATE_DIR` to use another. Jin's test builds live there too, apart
from the repository's own `target/` or `.build/`. Nothing Jin records is written into the repository.

## Install

The current release is 2.0.17. Its downloadable binaries cover Linux x86_64 and ARM64.
The macOS and Windows instructions below require a release with matching binaries.

Jin uses [Code Chi Ting](https://github.com/codedaptive/ting) 1.0.1 or later, with the repository indexed, to choose
the tests a change needs. `cjin init` cannot draft a zone map without it. When Ting is missing, too old or not
ready, `prove` still runs: it runs every test of the zones the change touches whose stored result does not hold,
and says `full set, Ting not used: <reason>`. Jin looks for `ccting` on the `PATH`, or where `CJIN_CCTING` points.

On macOS or Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh
cjin --version
```

`cjin --version` prints `cjin 2.0.17` and the commit it was built from. The script checks the download's checksum
and signature, installs `cjin` into `~/.cjin/bin` and links it into `~/.local/bin` (`CJIN_INSTALL_DIR` and
`CJIN_BIN_DIR` change them; `CJIN_VERSION` pins a release). Run it with `--uninstall` to remove it.

On Windows, download `install.ps1` from the same place, read it, then run it. Do not pipe it into PowerShell. It
installs `cjin.exe` into `%LOCALAPPDATA%\cjin\bin` and adds that folder to your `Path`; `.\install.ps1 -Uninstall`
removes it.

```powershell
.\install.ps1
cjin --version
```

## Moving from Jin 1

Jin does not read a `jin.toml` in Jin 1's form (`[[check]]` tables). It ends with the tool fault `old-config`
(exit 4) and prints these steps:

1. Keep the old file aside, where Jin never reads it: `git mv jin.toml jin1.toml`.
2. Write a new `jin.toml` with the level words, lowest first, and one `[[runner]]` table per test tool: its `name`,
   its `kind` (`cargo`, `pytest` or `swift`) and its `roots`, the folders it lists tests in. A folder of Cargo
   packages holds every package in it. The message prints a file to start from; keep the runners the repository
   uses.
3. Run `cjin init`. It drafts the zones and says how to finish them.
4. Run `cjin init --undeclared`. It prints the declaration line each test file needs.

Receipt files and the `.jin/` folder from Jin 1 are no longer read; delete them. The [changelog](CHANGELOG.md) lists
everything else to do differently.

## First success in five minutes

The example is a small Rust workspace, `bookshelf`, with two packages: `catalog` and `loans`. `loans` uses
`catalog`. Use your own repository in its place; Jin works with Cargo, pytest and Swift.

**1. Index the repository with Ting** (see Ting's README).

**2. Draft the zone map.**

```sh
cjin init
```

With no `jin.toml`, `init` creates one at the repository root. It lists the level words, lowest first, a
`[[runner]]` table for the test tool it found, and one zone per build unit:

```toml
levels = ["zut", "zit", "rit"]

[[runner]]
name = "rs"
kind = "cargo"
roots = ["."]

[[zone]]
name = "catalog"
paths = ["catalog"]

[[zone]]
name = "loans"
paths = ["loans"]
```

A `zut` tests one source file, a `zit` tests one zone's files working together, and a `rit` tests across zones.

`init` writes a runner table for each kind of project it finds at the repository root: a Cargo workspace or package
(`Cargo.toml`), a Python project (`pyproject.toml`, `setup.py`, `setup.cfg`, `pytest.ini` or `tox.ini`) and a Swift
package (`Package.swift`). A root is a folder the runner lists tests in; check each one.

- **A Swift package** gets a `swift` runner, and one zone per library target its `Package.swift` declares. A test
  target is not a zone: each of its test files is put in the zone of the library it was measured to use. `init` builds
  the package's tests to list them, so the package must build first. Every verb uses the `Package.swift` at the
  runner's root; a `Package.swift` nested below it is a package of its own only when you add its folder to `roots`.
- **A repository with several kinds of code**, such as a Cargo workspace and a Swift package at the same root, gets
  one runner table for each kind, and zones from each: Cargo packages, top-level Python packages and Swift library
  targets.
- **A project below the root**, such as a Swift package in `apple/`, is not found. Add its runner table by hand, with
  the project's folder as its root.

With no `jin.toml` and no such project at the root, `init` prints a file to start from and writes nothing. If `init`
ends in a tool fault (exit 4), or a root's build fails (exit 1), it writes nothing: no zones, no runner tables, no
levels line. Fix what it names and run it again. `init` needs Ting: when Ting has files pending, `init` asks it to
catch up and waits up to 30 seconds; when Ting still is not ready, or cannot answer at all, `init` ends as the tool
fault `ting-not-ready` or `no-ting`. On a large repository `init` says at the start how many files it will measure and
the most calls it will make to Ting, and prints a progress line at least every 30 seconds.

`init` then prints how much each zone uses the other, through which files, and what to do about each pair. Its
advice is one of two kinds.

- **Two zones use each other in both directions.** They cannot be tested apart, so `init` advises a merge. The line
  says how many files the merged zone would hold, and warns when that is more than a third of the repository. A
  merge is one zone holding both paths:

  ```toml
  [[zone]]
  name = "shelf"
  paths = ["catalog", "loans"]
  ```

- **One zone uses the other in one direction.** That is ordinary layering, and `init` advises no merge. Here
  `loans` uses `catalog`, so `init` names the test files of `loans` that use `catalog` and gives two fixes: declare
  the test at a level above the zones (`rit`), or test through a stand-in for `catalog`, so the test stays in its
  zone.

Merge only where `init` advises it. A merge for one-way use is never needed, and a zone that holds most of the
repository leaves little to test apart. To choose between the two fixes for one-way use, know what a `rit` costs
today (see [A level above the zones](#a-level-above-the-zones)): it is proved only when someone asks for
`--level rit`, and an edit anywhere in a zone it uses reruns it. If `init` names many test files, stand-ins keep them
proved at their own level.

A test file kept in a folder of its own, such as `loans/tests/`, goes in the zone of the one package it was measured
to use. When every file of a folder goes to the same zone, `init` writes the folder, not its files. A test file that
uses several zones is left outside them and proposed at a level above.

When `jin.toml` already has zones, `init` changes nothing. It prints the paths to add to each zone, one per line.
Run the command it prints to check the result. If `init` shows how a zone could be split, its example keeps each
folder of tests, with its fixtures and helpers, together with the code it tests.

**3. Declare each test file's level.** A test file says its level in a line of its own. A file without one still
runs, at every level its place allows (in a zone: that zone's lowest level and the lowest level above the zones),
and each run that selects it names it with the line to add. List the files that need one:

```sh
cjin init --undeclared
```

Each line is a path, a tab, and the line that file needs, for example:

```text
catalog/tests/search.rs	// codechi:test zut
```

The line goes on the first lines of the file, before any code. An attribute such as `#![cfg(unix)]` is code, so the
declaration goes above it:

```rust
// codechi:test zut
#![cfg(unix)]
```

A line placed after code is not read: the file counts as undeclared, and Jin names the line where the text sits and
says to move it above the code.

The list holds only files in which a test tool lists tests: never a helper, a fixture or a `conftest.py`, so a script
can apply it, as long as it puts each line at the top. The level proposed comes from what the test was measured to
use: one source file of its own zone gives `zut`, several give `zit`, and another zone gives `rit`. Where you chose a
stand-in in step 2, write the test's own level instead of `rit`.

A file whose line names a word not in `levels` is not listed: it already has a line. Each run that selects it names
the file, the word and the listed words, and runs it as an undeclared file; change the word, or add it to `levels`.

If a test tool's listing is incomplete, `init` ends as the tool fault `listing-incomplete` and names that listing
rather than guess from file names. Fix the listing and run it again. If a new or changed declared file turns out to
hold no test, `prove` names it with the usual causes; if the file is a helper, remove its declaration line.

A test Ting cannot place in a file does not stop the listing. When the build says which one file it is built from
(for Swift, the one source of its target where Ting has the test's name, or the target's only source), it belongs to
that file, and `init --undeclared` gives that file's line. Otherwise it is treated as part of its test target, and
`init --undeclared` says the test is left out until Ting's index places it and names the `ccting grep` command that
shows the gap. A file you declare by hand is never named as empty when the test tool lists such tests under its
target. Jin says once per run how many tests Ting could not place and that the cause is Ting's index, not your
repository.

Commit the declaration lines. Adding a declaration is not a change to a test, so committing them selects nothing:
the next `prove` does not run every test you declared.

**4. Prove a change.**

Jin runs tests when code or a test is edited. Edit a source file, say `catalog/src/search.rs`, then:

```sh
cjin prove --level zut
```

Jin asks Ting what the edit reaches and runs those tests, in the zones the edit touches, and no others. Before they
start, it says how many tests will run and the time earlier runs suggest; on a first run there are no earlier runs,
and a number not yet known is printed as "not yet known". When the tests pass, Jin writes a receipt for the zone at
`zut` and exits 0. Right after step 3, with nothing edited, `prove` runs nothing and exits 0.

Tests no change reaches are not run. To run every test once anyway, a person asks for a full run:

```sh
cjin prove --level zut --full --because "first receipts"
```

If a run is too long for one sitting, give it a time budget:

```sh
cjin prove --level zut --within 150s
```

Each call makes progress or says why not. The first test file of a call is launched even when its earlier durations
exceed the time left; after that, such a file is held back. Tests that finished are saved before the call ends, and
Jin exits 5 if work is left. Repeat the same command until it exits 0.

**5. Ask again.**

```sh
cjin prove --level zut
```

Nothing has been edited since the receipts were written. Jin answers from them, runs nothing, and exits 0; its last
line counts the tests the receipts hold as answered. Ask
without running anything at all:

```sh
cjin proven --level zut
```

If `prove` exits 4, it met a tool fault: something it could not go around that says nothing about your code. Its last
line reads `tool fault: <reason>; slower path: <what to do instead>`.

## Adding a test

Let Jin create the file, so it starts with its declaration:

```sh
cjin new-test loans/tests/renewals.rs --level zut
```

`new-test` writes the declaration line as the file's first line, in the language's comment form; keep it above any code
you add. It prints what is left to do and the `prove` command to run once the test is written. It creates nothing and
exits 4 if the file exists (`file-exists`), if the level is not in `levels` (`unknown-level`), or if the level needs a
zone and the path is in none (`no-zone`). Add `--print` to see the line and the placement check without creating
anything.

A test written inside a product file still runs. Jin prints one line per such file with what it costs (an edit to
the test makes every result that reaches the product file stale) and how to move it into its own test file. A test
module that has a file of its own, such as a Rust `tests.rs` or `*_tests.rs` mounted with `mod`, is a test file: it
needs its declaration line, and until it has one it runs as any undeclared test file does, named with the line to
add.

## Levels and zones

The repository is a tree: the repository, its **zones** (the kits and libraries `jin.toml` names), and the **units**
inside each zone, one source file each. Every test has a **level** and faces inward: a ZUT tests one unit, a ZIT tests
one zone's units together, and a test across zones sits at the level above. `--level zit` covers `zit` and every
level before it in `levels`.

At every level Jin does the same thing. If the node's receipt matches the code, it trusts it and looks no deeper. If
not, it checks each child the same way, stops at the first that fails, and when every child holds, runs only the
node's own tests the change reaches. Zones the change does not touch are not looked at.

A run covers the zones the change touches, or the one zone `--zone` names. The folder you run it from does not
choose a zone.

When a change reaches a zone's public interface, Jin says so and stops there. That is information: it never changes
the exit code. Running the level above is the caller's choice.

Ting's state never stops a proof. `prove` asks Ting once, at the start, whether its index of the folder is ready, and
waits at most 10 seconds. When Ting is missing, too old, still building or behind, the run is wide: in each zone the
change touches, every test up to the level asked whose stored result does not hold runs, and the size line and the
last line say `full set, Ting not used: <reason>`. A wide run proves what any run proves, over more tests.

### A level above the zones

A test above the zones should rerun only when the interface of a zone it uses changes, not on every edit inside that
zone. That needs Ting to say whether the test reaches the zone through its interface or around it, and Ting cannot
say that yet. Until it can, such a test covers the whole code of every zone it reaches: an edit anywhere in one of
those zones makes its result stale, and Jin prints `Ting cannot yet say whether <test> reaches <zone> through its
interface` each time.

So declare a test above the zones only when it really tests zones together. On a large repository where many tests
use a second zone, declaring them all at `rit` means one edit in a widely used zone reaches a great many `rit` files.
Testing through a stand-in keeps such a test in its own zone, at its own level.

## How it fits Code Chi

[Code Chi](https://code-chi.ai) is a family of small tools for people and coding agents, each with one job. Jin
stands on [Ting](https://github.com/codedaptive/ting): Ting reads the code; Jin asks it what a change reaches, which
files are tests and at what level, and whether code reaches another zone through its interface. Jin parses no source
code of its own. [Tao](https://github.com/codedaptive/tao) is where a rule such as "every test lives in its own file"
belongs; Jin does not enforce a layout.

## Commands

| Command | What it does |
| --- | --- |
| `cjin prove --level <word>` | Run the tests the change needs, up to that level, and write receipts. |
| `cjin prove --level <word> --plan` | Say what would run and why. Run and write nothing. |
| `cjin prove --level <word> --zone <name>` | The same, in one zone. |
| `cjin prove --level <word> --full --because "<reason>"` | Run everything at that level, for a person who asks. |
| `cjin prove --level <word> --include-ignored` | Pick the tests the tool marks ignored (Cargo's `#[ignore]`) as well. |
| `cjin proven --level <word>` | Say whether the receipts hold. Run, build and write nothing. |
| `cjin init` | Draft the zone map and print the steps to finish it. Never changes a map that exists. |
| `cjin init --undeclared` | List test files with no declaration, with the line each needs. |
| `cjin new-test <path> --level <word>` | Create a test file holding its declaration. |
| `cjin tests-for <file>... [--level <word>]` | List the tests with results recorded on each file's current content, for other tools. |
| `cjin forget <test> --because "<reason>"` | Clear an error or a dispute, so the next `prove` decides afresh. |
| `cjin show` | Print the findings Jin has stored. |

`cjin --help` lists every verb and option, and each verb answers `--help`. `prove`, `proven` and `tests-for` take
`--json` for the report as JSON. `--base <rev>` sets what a change is taken against where a zone has no receipt; the
default is the merge-base with the upstream branch, or `HEAD` when there is none. `--within <time>` and `--jobs <n>`
bound a run ([Bounding a run](#bounding-a-run)). The [specification](docs/spec/SPEC-jin.md) gives every option and
rule.

## jin.toml

`jin.toml` sits at the repository root. `cjin init` writes the first one.

| Key | What it holds |
| --- | --- |
| `levels` | The level words, lowest first. With none, Jin reads `zut`, `zit` and `rit` and prints the line to add. |
| `[[zone]]` | One table per zone: `name`, one word, and `paths`, the folders or files it holds. |
| `[[runner]]` | One table per test tool: `name`, `kind` (`cargo`, `pytest` or `swift`) and `roots`, the folders it lists tests in. |
| `outside` | Files and folders outside the repository whose bytes count toward a result. Nothing else outside does. |
| `caller_env` | The names of the caller's environment variables whose values count toward a result. |
| `[limits]` | `test`, the limit for one test (default 30 seconds), and `build`, the limit for one build or listing (default 6 minutes), each a time written as `--within` writes one, such as `"5m"` or `"20m"`. |
| `[feedback]` | `per_case`, test files whose tests each run in a process of their own; `recommendations`, whether feedback carries Jin's advice (default `true`). |

## Reading the result

Read the last lines of the output and the exit code.

| Exit | Meaning | What to do |
| --- | --- | --- |
| `0` | Everything asked for holds, from a run now or from a receipt, or the verb did what it was asked. | Carry on. |
| `1` | A stop: a test failed, ended in error or is disputed, a build failed, or (for `proven`) a node does not hold. | Fix the cause. Asking again on the same code gives the same answer. |
| `4` | A tool fault: something Jin could not go around that says nothing about the code. | Take the slower path its last line names: `tool fault: <reason>; slower path: <what to do instead>`. |
| `5` | The work stopped before it was done: `--within` ran out, Jin was told to stop (Ctrl-C, `SIGTERM`, `SIGHUP`), or a file a run read changed while it ran. | Repeat the same command. |

Jin never exits 3. What earlier versions refused now warns and goes on (an undeclared test file, a declared level not
in `levels`, a `jin.toml` with no `levels`), or is a tool fault. A stop outranks a tool fault, and both outrank exit
5. `--plan` exits 0 when it has said its plan, and 4 only for a tool fault in its own work.

A test whose stored result holds is never run again, pass or fail, and no option forces it. If the machine caused
an error or a dispute, clear it with `cjin forget` and prove again. A plain failure stays until the code or the test
changes.

## Bounding a run

Jin has no limit of its own on how many tests a run holds or how long it takes. The caller sets the bounds.

```sh
cjin prove --level zit --within 150s --jobs 4
```

`--within` counts from the start of the call. Once it has passed, Jin launches no more tests, and listing, Ting
calls and builds stop. A test that is running is given its own limit or the time the bound leaves, whichever is
less, so a call ends after its bound only by the time it takes to end what is running. A test the bound stops is not
an error; the next call runs it again.

A call under `--within` makes progress or says why not:

- A file whose recorded durations add up to more than the time left is passed over while another file that fits is
  waiting. A test with no recorded duration adds nothing. When no file fits, the call's first launch is still made if
  time remains.
- Tests that finished are saved before the call ends, as each run finishes.
- When work is left, Jin exits 5 with the same command to repeat. When the bound left no time to launch a test, or
  stopped every run before any test ended, Jin says so, with how many runs started, and ends as the tool fault
  `no-progress` (exit 4): repeating would stop at the same place, so give a larger `--within`, or none.

When Jin stops a test, for its own limit or for `--within`, it ends every process that test started before it
exits, whatever tool started it. Told to stop itself (Ctrl-C, `SIGTERM` or `SIGHUP`; on Windows Ctrl-C, Ctrl-Break or
closing its console), it ends every run it started within 2 seconds, keeps what finished, and exits 5.

`--jobs` sets how many test files run at once; the default is 1. Jin does not look at the machine's load or wait
for other `cjin` processes.

One test has a limit of 30 seconds, and a build or a listing has a limit of 6 minutes. A repository with slow tests
or long builds sets its own in `jin.toml`:

```toml
[limits]
test = "5m"
build = "20m"
```

A test past its limit is stored as its error, with feedback that names the limit and the `[limits] test` line that
would give it more. A build or listing past its limit is the tool fault `build-timeout` or `listing-timeout` for
that root, and the other roots go on. A value Jin cannot read, or one of zero, is the tool fault `bad-config`, never
replaced by a default.

Jin sends long lists to its database in batches, so the size of a repository does not make a call fail. A file's
tests run in one process; a test runs alone only when its file's run gave no clear result for it, or the file is
listed under `[feedback] per_case`. Jin hands the names to pytest in a file, to Swift in lists of 100, and to Cargo
on one command line; only a Cargo command line too long for the platform splits the file into the fewest runs that
fit. When a file's run has gone 30 seconds without ending, Jin says so on standard error, and again at each doubling.

## Languages

Jin runs Cargo, pytest and Swift tests. It builds only the packages of the selected tests. Where a tool must build
all its test targets, or cannot be traced as it normally runs (SwiftPM's sandbox), Jin runs it the normal way and
says so once. More languages are added one at a time, each as a complete runner.

Jin builds tests in build folders of its own, never in a folder's `target/` or `.build/` or the build output the
repository or the caller sets, so a product build and a test build never make each other build again. Under Cargo,
Jin clears any rustc wrapper such as sccache for its test builds, so it sees every compile. A folder's first build
starts from a cache kept per base commit, and says which commit's cache it started from.

A test marked `#[ignore]` under Cargo never runs unless asked: a run says how many there are, and
`cjin prove --level <word> --include-ignored` picks them as well. A test the tool reports as skipped did not run: Jin
counts it, and a skip is never a pass, a failure or an error.

## Platforms

Jin runs on macOS, Linux and Windows. On macOS, a program whose signature keeps a tracer out (system tools such as
`ssh-keygen` or `xcrun`, a hardened `xcodebuild`) runs untraced, as it normally runs, and so does SwiftPM inside its
own sandbox; its test's result is kept, and Jin names the program once. A shallow clone has no first commit to tell
the repository by, so a call that needs its store ends as the tool fault `shallow-clone`; `git fetch --unshallow`
fixes it.

## Project information

- [Specification](docs/spec/SPEC-jin.md) and [decision records](docs/adr)
- [Contributing](CONTRIBUTING.md)
- [Private security reports](SECURITY.md#reporting-a-vulnerability)
- [MIT license](LICENSE) and [third-party notices](NOTICES)
