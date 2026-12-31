<img src="docs/assets/jin-hero.png" alt="Code Chi Jin. Rerun only affected tests." width="100%">

<div align="center">

# Code Chi Jin

### Run the tests a change needs, and trust the ones that already held.

[First proof](#first-proof) · [Install](#install) · [Reading the result](#reading-the-result) ·
[When Ting is not ready](#when-ting-is-not-ready) · [Commands](#commands) · [Designing zones](#designing-zones) ·
[For agents](AI_START_HERE.md) · [Specification](docs/spec/SPEC-jin.md)

macOS | Linux | Windows

[![release](https://img.shields.io/github/v/release/codedaptive/jin?label=release&color=success)](https://github.com/codedaptive/jin/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

</div>

Code Chi Jin (`cjin`) is a command you run in place of running tests, as you would run lint. Given a change and a
level, it runs the tests that change needs, answers the rest from what it already proved, says which tests it did
not run and why, and exits with a code. What the result blocks is yours to decide.

## Why it exists

Coding agents rerun whole test suites because "only a run I made can be trusted", and they write tests that prove
nothing new. Both cost time and hide the tests that matter.

Jin keeps a **receipt** for each part of the repository that passed: these tests, at this level, passed on this
code. When nothing a receipt covers has been edited, the receipt answers and nothing runs. When something has, Jin
runs the tests the edit reaches, and no others.

Every proof ends in one of three ways:

- **Ran.** Jin ran the tests the change needs, and they passed: it writes receipts and exits 0.
- **Held from a receipt.** Nothing those tests cover changed since they passed: Jin runs nothing, exits 0, and its
  last line counts the tests the receipts hold as answered. A test that held is as proven as one run now.
- **Not proven.** A test failed (exit 1), Jin met something it could not go around (a tool fault, exit 4), or the
  work stopped before it was done (exit 5). The last line says which, and what to do next.

## First proof

This is the shortest path to a first proof and a second call that reuses it. [Designing zones](#designing-zones)
explains how to shape the zone map once it works.

1. **Install Jin and [Code Chi Ting](https://github.com/codedaptive/ting)** ([Install](#install)).
2. **Index the checkout with Ting** (see Ting's README). Index each checkout you prove in: a new worktree or clone
   is a checkout of its own, so run `ccting sync <checkout>` there once before its first proof.
3. **Write `jin.toml`:**

   ```sh
   cjin init
   ```

   With no `jin.toml`, `init` writes one at the repository root: the level words, a runner table for each Cargo,
   Python or Swift project it finds at the root, and one zone per build unit. Check what it wrote.
4. **Edit one source file**, then prove the change:

   ```sh
   cjin prove --level zut
   ```

   Jin says how many tests will run, runs those the edit reaches, writes a receipt for each zone that passed, and
   exits 0. That is **ran**.
5. **Ask again**, with nothing edited:

   ```sh
   cjin prove --level zut
   ```

   Jin runs nothing and exits 0, counting the tests the receipts hold as answered. That is **held from a receipt**.
   To ask without running or writing anything at all: `cjin proven --level zut`.

If a step ends **not proven**, read the last line before doing anything else. The common cases, side by side with
what to do:

| Last line or exit | What to do |
| --- | --- |
| Exit 1, a test or build failed | Fix the code or the test. Asking again on the same code gives the same answer. |
| `Ting not ready, nothing run`, tool fault `ting-not-ready` | Let Ting finish (`ccting sync <checkout>`), then run the same command. See [When Ting is not ready](#when-ting-is-not-ready). |
| `store not ready, nothing run`, tool fault `store-not-ready` | Follow the step the reason names. See [The cache](#the-cache). |
| Exit 5, work left | Run the same command again. |
| Tool fault `no-progress` | Give a larger `--within`, or none. |
| Any other tool fault | Take the slower path the last line names. |

## Install

**Signed releases.** Codedaptive signs Jin's macOS binaries with Apple Developer ID and its Windows binaries
with Microsoft Authenticode. Apple also notarizes the macOS binaries. On macOS, Windows and Linux, you can
verify the Minisign signature on `checksums.txt` with [Codedaptive's public key](distribution/minisign.pub),
then compare your download's SHA-256 hash with the signed list.

Jin runs on macOS on Apple Silicon (arm64), on Linux (arm64 and x86_64) and on Windows.

On macOS or Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh
cjin --version
```

`cjin --version` prints the installed version and the commit it was built from. The script checks the download's
checksum and signature, installs `cjin` into `~/.cjin/bin` and links it into `~/.local/bin` (`CJIN_INSTALL_DIR` and
`CJIN_BIN_DIR` change them; `CJIN_VERSION` pins a release). Run it with `--uninstall` to remove it.

On Windows, download `install.ps1` from the same place, read it, then run it. Do not pipe it into PowerShell. It
installs `cjin.exe` into `%LOCALAPPDATA%\cjin\bin` and adds that folder to your `Path`; `.\install.ps1 -Uninstall`
removes it.

```powershell
.\install.ps1
cjin --version
```

Jin uses [Code Chi Ting](https://github.com/codedaptive/ting) to choose the tests a change needs, and looks for
`ccting` on the `PATH`, or where `CJIN_CCTING` points. Without Ting installed at all, Jin still proves changes, more
widely ([When Ting is not ready](#when-ting-is-not-ready)). A Ting too old for this Jin is named as the reason when
Jin stops.

## Reading the result

Read the last lines of the output and the exit code.

| Exit | Meaning | What to do |
| --- | --- | --- |
| `0` | Everything asked for holds, from a run now or from a receipt, or the verb did what it was asked. | Carry on. |
| `1` | A stop: a test failed, ended in error or is disputed, a build failed, or (for `proven`) a node does not hold. | Fix the cause. Asking again on the same code gives the same answer. |
| `4` | A tool fault: something Jin could not go around that says nothing about the code. Its last line reads `tool fault: <reason>; slower path: <what to do instead>`. | Take the slower path it names. |
| `5` | The work stopped before it was done, with what finished saved: `--within` ran out, Jin was told to stop (Ctrl-C, `SIGTERM`, `SIGHUP`), or a file a run read changed while it ran. | Run the same command again. |

When to run the same command again, and when not:

- **Exit 5** means progress was saved and work is left: the same command picks up where it stopped.
- **The tool fault `no-progress`** (exit 4) means the bound left no time to make progress: the same command would stop
  at the same place. Give a larger `--within`, or none.
- **Any other exit 1 or 4** will not change by repeating. Fix what it names first.

A stop outranks a tool fault, and both outrank exit 5. Jin never exits 3.

`cjin prove --plan` says what would run and why, and runs and writes nothing. It exits 0 when it has said its plan,
whatever the plan foresees, so a plan is not a pass: tests it cannot know without building are printed as "not yet
known", never as 0.

A test whose stored result holds is never run again, pass or fail, and no option forces it. If the machine caused
an error or a dispute, clear it with `cjin forget <test> --because "<reason>"` and prove again. A plain failure stays
until the code or the test changes.

## When Ting is not ready

Ting tells Jin what an edit reaches. `prove` asks Ting at the start whether its index of the checkout is ready, and
asks it to catch up when it is behind. It never widens a proof because Ting is behind.

- **Ting not installed** (no `ccting` to start): the proof runs wide. In each zone the change touches, every test up to
  the level asked whose stored result does not hold runs, and the size line and the last line say `full set, Ting not
  installed`. A wide run proves what any run proves, over more tests. It is not a full run.
- **Ting installed but not ready** (too old, not indexed, still building, behind): Jin waits for Ting within one
  wait, bounded by `--within`. If Ting is still not ready, the call runs nothing, writes nothing, and ends as the
  tool fault `ting-not-ready` (exit 4) with the line `Ting not ready, nothing run: <reason>`. Some answers end the
  wait at once, such as a Ting too old for Jin, or one that is idle with its index still incomplete. Run the same
  command once Ting is ready.
- **`cjin init`** needs Ting and has no wider fallback. It waits a shorter while for Ting to catch up, then ends as
  `ting-not-ready`, or as `no-ting` when Ting cannot answer at all, and writes nothing.

The waits and their limits are in the [specification](docs/spec/SPEC-jin.md), rules 7.7 and 7.8.

## What a change is

A change is what differs from a zone's receipt. A zone with no receipt is compared with a base commit:

- `--base <rev>` names it.
- Without `--base`, it is the merge-base with the upstream branch.
- With no upstream, it is the fork point from `develop` (or `origin/develop`), so the branch's committed work is part
  of the change. The size line says `no upstream: taken against the fork point from develop (<commit>); give --base
  <rev> to take another`, and so does the report's end.
- With neither, it is `HEAD`, and committed work is no change. A zone with no receipt whose edits are all committed
  is then not visited, so the run can look complete while that zone was never proven. Jin says `no upstream and no
  develop: taken against HEAD; give --base <rev> to prove committed work`. When you see it, prove again with
  `--base <rev>` naming the commit your work started from.

## What runs, and what is reused

- **What a change reaches.** Jin picks the tests that Ting reaches from a changed file, in the zones the change
  touches (or the one `--zone` names), up to the level asked. What a test was seen to read on earlier runs adds to
  that, such as a data file or fixture: an edit to it picks the test too.
- **What is reused.** A test whose stored result still holds for what it covers is answered, not run. A record Jin
  cannot read counts as missing, and its tests run fresh.
- **What a full run is.** `--full` includes every zone up to the level you request. Jin still reuses valid results.

### Who decides when a toolchain change requires retesting? You do.

Jin does not automatically invalidate test results when a compiler, tool or package changes. You and your agent
can assess whether the change affects the code you're testing. As the person running the team, you decide
whether to trust previous results. Jin shouldn't turn a 10-second check into a 10-hour run without your say-so.

For a complete retest, start with a fresh Jin database and request a full run at your repository's highest test
level. If that level is `rit`, you can use a new, empty state directory on macOS or Linux.

```sh
state_dir=$(mktemp -d) && CJIN_STATE_DIR="$state_dir" cjin prove --level rit --full --because "Compiler upgrade"
```

If your team wants automatic retesting today, you can change that behavior in Jin's source. We plan to make
it configurable as agent workflows evolve.

## The cache

Jin keeps its results and receipts in one database per repository on each machine, shared by the repository's
clones and worktrees. The state folder is `ccjin` under `$XDG_STATE_HOME` when that is an absolute path, else
`~/.local/state/ccjin/` (`%LOCALAPPDATA%\ccjin\` on Windows); set `CJIN_STATE_DIR` to use another. Jin's test builds
live there too, apart from the repository's own `target/` or `.build/`. Nothing Jin records is written into the
repository.

The store is a cache of runs. Jin never converts it:

- **A store an earlier Jin wrote** is set aside or refused, never migrated. Its results are rebuilt by running tests.
- **An empty store** is not a fault: the tests run and fill it.
- **A store Jin cannot use** (it cannot open it, a newer Jin wrote it, or reads of it ran past their deadline) ends
  the call as the tool fault `store-not-ready`, with nothing run. The reason says what to do: for a store too old to
  open, it names the store's path and says to move it aside, then run the same command. Follow the step the reason
  names. Never delete the state folder wholesale: it holds every repository's results.

## Commands

| Command | What it does |
| --- | --- |
| `cjin prove --level <word>` | Run the tests the change needs, up to that level, and write receipts. |
| `cjin prove --level <word> --plan` | Say what would run and why. Run and write nothing. |
| `cjin prove --level <word> --zone <name>` | The same, in one zone. |
| `cjin prove --level <word> --base <rev>` | Take the change against `<rev>` where a zone has no receipt. |
| `cjin prove --level <word> --full --because "<reason>"` | Widen the scope to every zone, for a person who asks. |
| `cjin prove --level <word> --include-ignored` | Pick the tests the tool marks ignored (Cargo's `#[ignore]`) as well. |
| `cjin proven --level <word>` | Say whether the receipts hold. Run, build and write nothing. |
| `cjin init` | Draft the zone map and print the steps to finish it. Never changes a map that exists. |
| `cjin init --undeclared` | List test files with no declaration, with the line each needs. |
| `cjin new-test <path> --level <word>` | Create a test file holding its declaration. |
| `cjin tests-for <file>... [--level <word>]` | List the tests with results recorded on each file's current content, for other tools. |
| `cjin forget <test> --because "<reason>"` | Clear an error or a dispute, so the next `prove` decides afresh. |
| `cjin show` | Print the findings Jin has stored. |

`cjin --help` lists every verb and option, and each verb answers `--help`. `prove`, `proven` and `tests-for` take
`--json` for the report as JSON. `--within <time>` and `--jobs <n>` bound a run ([Bounding a run](#bounding-a-run)).
The [specification](docs/spec/SPEC-jin.md) gives every option and rule.

## jin.toml

`jin.toml` sits at the repository root. `cjin init` writes the first one.

| Key | What it holds |
| --- | --- |
| `levels` | The level words, lowest first. With none, Jin reads `zut`, `zit` and `rit` and prints the line to add. |
| `[[zone]]` | One table per zone: `name`, one word, and `paths`, the folders or files it holds. |
| `[[runner]]` | One table per test tool: `name`, `kind` (`cargo`, `pytest` or `swift`) and `roots`, the folders it lists tests in. |
| `outside` | Files and folders outside the repository whose bytes count toward a result. Nothing else outside does. |
| `caller_env` | The names of the caller's environment variables whose values count toward a result. |
| `[limits]` | `test`, the limit for one test, and `build`, the limit for one build or listing, each a time written as `--within` writes one, such as `"5m"` or `"20m"`. |
| `watch` | Opt in with `true` to have Jin also follow the system's reports of changes while each run runs. By default Jin judges each run by a look at its end. |
| `[feedback]` | `per_case`, test files whose tests each run in a process of their own; `recommendations`, whether feedback carries Jin's advice. |

The [specification](docs/spec/SPEC-jin.md), rule 2.8, gives each key's defaults and every value it takes.

## Bounding a run

Jin has no limit of its own on how many tests a run holds or how long it takes. The caller sets the bounds.

```sh
cjin prove --level zit --within 150s --jobs 4
```

`--within` counts from the start of the call. Once it has passed, Jin launches no more tests, and listing, Ting
calls and builds stop. A test that is running is given its own limit or the time the bound leaves, whichever is
less. A test the bound stops is not an error; the next call runs it again.

A call under `--within` makes progress or says why not. The call's first test file is launched even when its earlier
durations exceed the time left; after that, such a file is held back while another that fits is waiting. Tests that
finished are saved as each run finishes. When work is left, Jin exits 5 with the same command to repeat. When the
bound left no time to make progress, the call ends as `no-progress` ([Reading the result](#reading-the-result)).

When Jin stops a test, for its own limit or for `--within`, it ends every process that test started before it
exits, whatever tool started it. Told to stop itself (Ctrl-C, `SIGTERM` or `SIGHUP`; on Windows Ctrl-C, Ctrl-Break or
closing its console), it ends every run it started, keeps what finished, and exits 5.

`--jobs` sets how many test files run at once. Jin does not look at the machine's load or wait for other `cjin`
processes.

One test, and one build or listing, each have a default limit. A repository with slow tests or long builds sets its
own in `jin.toml`:

```toml
[limits]
test = "5m"
build = "20m"
```

A test past its limit is stored as its error, with feedback that names the limit and the `[limits] test` line that
would give it more. A build or listing past its limit is the tool fault `build-timeout` or `listing-timeout` for
that root, and the other roots go on.

## Designing zones

The repository is a tree: the repository, its **zones** (the kits and libraries `jin.toml` names), and the **units**
inside each zone, one source file each. Every test has a **level** and faces inward: a `zut` tests one source file,
a `zit` tests one zone's files working together, and a `rit` tests across zones. `--level zit` covers `zit` and
every level before it in `levels`.

At every level Jin does the same thing. If the node's receipt matches the code, it trusts it and looks no deeper. If
not, it checks each child the same way, stops at the first that fails, and when every child holds, runs only the
node's own tests the change reaches. Zones the change does not touch are not looked at. The folder you run `cjin`
from does not choose a zone.

When a change reaches a zone's public interface, Jin says so and stops there. That is information: it never changes
the exit code. Running the level above is the caller's choice.

### Drafting the map

The example is a small Rust workspace, `bookshelf`, with two packages: `catalog` and `loans`. `loans` uses
`catalog`. With no `jin.toml`, `cjin init` writes:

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
ends in a tool fault (exit 4), or a root's build fails (exit 1), it writes nothing. Fix what it names and run it
again. On a large repository `init` says at the start how many files it will measure and the most calls it will make
to Ting, and prints a progress line at least every 30 seconds.

`init` then prints how much each zone uses the other, through which files, and what to do about each pair:

- **Two zones use each other in both directions.** They cannot be tested apart, so `init` advises a merge, and warns
  when the merged zone would hold more than a third of the repository. A merge is one zone holding both paths.
- **One zone uses the other in one direction.** That is ordinary layering, and `init` advises no merge. Here `loans`
  uses `catalog`, so `init` names the test files of `loans` that use `catalog` and gives two fixes: declare the test
  at a level above the zones (`rit`), or test through a stand-in for `catalog`, so the test stays in its zone.

Merge only where `init` advises it. A test file kept in a folder of its own, such as `loans/tests/`, goes in the zone
of the one package it was measured to use; when every file of a folder goes to the same zone, `init` writes the
folder. A test file that uses several zones is left outside them and proposed at a level above. When `jin.toml`
already has zones, `init` changes nothing: it prints the paths to add to each zone.

### Declaring each test file's level

A test file says its level in a line of its own, on its first lines, before any code. An attribute such as
`#![cfg(unix)]` is code, so the declaration goes above it:

```rust
// codechi:test zut
#![cfg(unix)]
```

A file without one still runs, at every level its place allows, and each run that selects it names it with the line
to add. List the files that need one:

```sh
cjin init --undeclared
```

Each line is a path, a tab, and the line that file needs. The list holds only files in which a test tool lists tests,
never a helper, a fixture or a `conftest.py`, so a script can apply it. The level proposed comes from what the test
was measured to use; where you chose a stand-in, write the test's own level instead of `rit`. A line placed after
code is not read, and Jin says where it sits and to move it up. Commit the declaration lines: adding a declaration is
not a change to a test, so committing them selects nothing.

A test Ting cannot place in a file does not stop the listing. It is treated as part of its test target, and
`init --undeclared` says so and names the `ccting grep` command that shows the gap in Ting's index.

### Adding a test

Let Jin create the file, so it starts with its declaration:

```sh
cjin new-test loans/tests/renewals.rs --level zut
```

`new-test` prints what is left to do and the `prove` command to run once the test is written. It creates nothing
and exits 4 if the file exists (`file-exists`), if the level is not in `levels` (`unknown-level`), or if the level
needs a zone and the path is in none (`no-zone`). Add `--print` to see the line without creating anything.

A test written inside a product file still runs. Jin prints one line per such file with what it costs (an edit to
the test makes every result that reaches the product file stale) and how to move it into its own test file. A Rust
`tests.rs` or `*_tests.rs` mounted with `mod` is a test file and needs its declaration line.

### A level above the zones

Jin treats a test above the zones as covering the whole code of every zone it reaches: an edit anywhere in one of
those zones makes its result stale, and Jin prints `Ting cannot yet say whether <test> reaches <zone> through its
interface` each time. So declare a test above the zones only when it really tests zones together. Testing through a
stand-in keeps a test in its own zone, at its own level.

## Languages

Jin runs Cargo, pytest and Swift tests. It builds only the packages of the selected tests. Where a tool must build
all its test targets, or cannot be traced as it normally runs (SwiftPM's sandbox), Jin runs it the normal way and
says so once.

Jin builds tests in build folders of its own, never in a folder's `target/` or `.build/` or the build output the
repository or the caller sets, so a product build and a test build never make each other build again. Under Cargo,
Jin clears any rustc wrapper such as sccache for its test builds, so it sees every compile. A folder's first build
starts from a cache kept per base commit, and says which commit's cache it started from.

A test marked `#[ignore]` under Cargo never runs unless asked with `--include-ignored`. A test the tool reports as
skipped did not run: Jin counts it, and a skip is never a pass, a failure or an error.

## Platforms

Jin runs on macOS, Linux and Windows. On macOS, a program whose signature keeps a tracer out (system tools such as
`ssh-keygen` or `xcrun`, a hardened `xcodebuild`) runs untraced, as it normally runs, and so does SwiftPM inside its
own sandbox; its test's result is kept, and Jin names the program once. A shallow clone has no first commit to tell
the repository by, so a call that needs its store ends as the tool fault `shallow-clone`; `git fetch --unshallow`
fixes it.

## Moving from Jin 1

Jin does not read a `jin.toml` in Jin 1's form (`[[check]]` tables). It ends with the tool fault `old-config`
(exit 4) and prints these steps:

1. Keep the old file aside, where Jin never reads it: `git mv jin.toml jin1.toml`.
2. Write a new `jin.toml` with the level words, lowest first, and one `[[runner]]` table per test tool. The message
   prints a file to start from; keep the runners the repository uses.
3. Run `cjin init`. It drafts the zones and says how to finish them.
4. Run `cjin init --undeclared`. It prints the declaration line each test file needs.

Receipt files and the `.jin/` folder from Jin 1 are no longer read; delete them. The [changelog](CHANGELOG.md) lists
everything else to do differently.

## Part of Code Chi, works with MOOT

Jin is one of the [Code Chi](https://code-chi.ai) tools for teams of coding agents.

| Tool | Program | What it does |
|---|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | `ccting` | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks the code for lint against standards |
| **Code Chi Jin** | `cjin` | Runs the tests a change needs, with a receipt for each part that passed |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | `ccxiu` | Edits code across files, checked before it writes |
| [Code Chi Dan](https://github.com/codedaptive/dan) | `codeteam2` | Runs a standing team of agents |
| [`ccvcslib`](https://github.com/codedaptive/ccvcslib) | a library | The git library |

Works with [MOOT](https://github.com/codedaptive/mootx01-ce).

Xiu needs Ting, and Dan needs Wuji. Jin needs none of the others to run: with Ting installed it picks tests more
narrowly, and Tao is where a rule such as "every test lives in its own file" belongs.

## Project information

- [Specification](docs/spec/SPEC-jin.md) and [decision records](docs/adr)
- [Changes](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Private security reports](SECURITY.md#reporting-a-vulnerability)
- [MIT license](LICENSE) and [third-party notices](NOTICES)
