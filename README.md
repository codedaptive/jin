<img src="docs/assets/jin-hero.png" alt="Code Chi Jin: skip tests that already passed on the same code. A receipt for every run, saved in your repo." width="100%">

<div align="center">

# Code Chi Jin

### Skip the test runs that already passed on the same inputs

**Test receipts for teams of coding agents**

[code-chi.ai/jin](https://code-chi.ai/jin) · [First run](#first-run) · [What it needs and what it touches](#what-it-needs-and-what-it-touches) · [What makes a check run again](#what-makes-a-check-run-again) · [Install](#install) · [Quick start](#quick-start) · [Commands](#commands) · [Adopting ccjin](#adopting-ccjin)

</div>

When several coding agents work on one repository, each one runs the same tests again to be sure: the agent that
wrote the code, the next agent, the reviewer and the step that merges the work. Code Chi Jin (`ccjin`) runs a
repository's test commands and writes a receipt of each run into the repository: what ran, on exactly which code,
with which tools, and the result. When the same check is asked for again and nothing it covers has changed, Jin
answers from the receipt and does not run it. When something it covers has changed, it runs.

**What a receipt is, and what it is not.** A receipt lets agents that work together skip a run already done on the
same inputs. It is not an attestation:

- It is a plain JSON file in the repository, and anyone who can write to the repository can write one. Each receipt
  also carries a check value, worked out from the receipt's text and the `ccjin` build that wrote it. Its one job is
  to catch a receipt that was edited by hand, damaged in a merge or copied from another build: Jin ignores a receipt
  whose check value does not match. It is not a secret and does not show who wrote the receipt. Anyone can work the
  value out, so a receipt made with care by someone who can write to the repository will pass it.
- It is only as right as what its check declares. An input the check does not name, such as an environment variable
  or a fixture outside its cover, can change without the check running again. The table in
  [What makes a check run again](#what-makes-a-check-run-again) lists each case and what to do about it.
- When an agent's word is not enough, `ccjin reproduce <receipt>` runs the check again on a clean checkout of the
  receipt's commit and says whether the verdict matches. `ccjin run --fresh` runs whatever the receipts say.

**Measured on one machine.** On the machine where Jin is built, which runs several agent teams, 4,679 of the 30,514
checks asked for in one week were answered from a receipt (15%). That is 74.8 hours of test runs that were not
repeated. Your share depends on how often your agents ask about code that has not changed. `ccjin stats --since 7d`
measures it on your machine ([What it saved](#what-it-saved)).

[![release](https://img.shields.io/github/v/release/codedaptive/jin?label=release&color=success)](https://github.com/codedaptive/jin/releases)
![platforms](https://img.shields.io/badge/tested%20on%20macOS-built%20for%20Linux%20and%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

## First run

Install (macOS or Linux; [Install](#install) has Homebrew, Windows and source):

```sh
curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh
```

Try it on a throwaway Rust library: run its tests, ask again, then edit a file and ask again. This is `ccjin` 0.5.5 on
macOS, and every line after a `ccjin` command is what it printed:

```console
$ cargo new --lib greet && cd greet
$ cargo generate-lockfile && git add -A && git commit -qm start
$ ccjin run -- cargo test
cargo test  test  proven  1 test  ran 13 s  (local)

1 check: 1 proven
next: nothing to do: every selected check is proven
$ ccjin run -- cargo test
cargo test  test  proven  1 test  receipt 0ca86f845ec7863f, macos-arm64; nothing it covers has changed; not run again  (local)

1 check: 1 proven
next: nothing to do: every selected check is proven
$ echo "// an edit" >> src/lib.rs
$ ccjin run -- cargo test
cargo test  test  proven  1 test  ran 6 s  (local)

1 check: 1 proven
next: nothing to do: every selected check is proven
```

The first call ran the tests. The second found nothing changed and answered from the receipt. After the edit it ran
again. With no check file, a check covers the whole repository and its receipt stays in `.jin/` on this machine:
that is what `(local)` means, and such a receipt proves nothing to anyone else. A check file makes receipts that are
committed and shared; [Quick start](#quick-start) writes one.

Commit `Cargo.lock` before the first run, as above. Without it, `cargo test` writes the lockfile during the run, the
code the check covers changes under it, and Jin reports the run `broken` (`covered code changed during the run`)
rather than proven. Running it again works, since the lockfile is then in place.

To remove everything the first run and the installer left:

```sh
rm -r .jin                     # the local store, in the repository you tried it in
curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh -s -- --uninstall
rm -r ~/.local/state/ccjin     # the record of runs that ccjin stats reads
```

## What it needs and what it touches

| | |
|---|---|
| **Platforms** | **Tested on macOS** (Apple silicon): the full test suite runs there before each release. **Built for** macOS on Intel, Linux (x86_64 and arm64) and Windows (x64 and arm64): the release workflow builds each binary and starts it (`ccjin --version`); it does not run the test suite on them |
| **Required** | git, and the test tools your checks name (`cargo`, `swift`, `pytest`, `go`, `vitest`, ...). The curl installer also needs `minisign`, to check the release's signed checksums |
| **Writes in your repository** | `jin.toml`, the check file (`ccjin init` drafts it; it never overwrites one). Receipts under `validation/jin/`, which you commit with your work. One line in `.gitattributes` (`ccjin init`). `.jin/`, the local store of logs and an index, which keeps itself out of git. Jin never edits code |
| **Writes in your home folder** | The binary: `~/.ccjin/bin/ccjin` with a link in `~/.local/bin` from the curl installer, or `~/.local/bin/ccjin` from `ccjin install`. A skill file for Claude Code, Codex or Cursor (`skills/ccjin/SKILL.md` under `~/.claude`, `~/.codex` or `~/.cursor`) only where `ccjin install` writes one. The local records below. It reads `~/.config/ccjin/config.toml` where there is one and never writes it |
| **Local records** | In `~/.local/state/ccjin/` (on Windows, `%LOCALAPPDATA%\ccjin`): `runs.jsonl`, one line for each `ccjin run` call, which `ccjin stats` reads (`stats = false` in the config file stops it); `savings.jsonl`, the tokens-saved estimates; `installed`, the list of what `ccjin install` placed. They hold local paths and are never sent anywhere |
| **Network** | `ccjin` makes no network call. The installer downloads the release from GitHub. The commands your checks run may use the network, as `cargo` does to fetch crates; Jin neither adds nor blocks that |
| **What it runs** | Only the commands your check files declare (or the one after `--`), as you, with your environment. Only `ccjin reproduce` runs with a limited environment and a scratch home folder. Jin is not a sandbox: see [`SECURITY.md`](SECURITY.md) |

## What makes a check run again

A receipt answers only for the same check definition and the same covered code, on the same platform, with the same
tool versions and the same build of `ccjin`. This is what Jin sees, what it does not, and what to do about each.

| What changed | What Jin does | What to do |
|---|---|---|
| A file the check covers (`covers`, `also`, the file its `run` starts), saved or not, tracked by git or not | Runs it again | Nothing |
| A tracked file the tests read that the cover leaves out, such as a fixture or a test script | Does not see it: the old receipt still answers | `ccjin learn` names each one with the `also` line that adds it ([step 5](#adopting-ccjin)) |
| A file git ignores, or a checkout beside the repository | Does not see it, unless the check names it in `outside`; then its content or its commit is recorded, and a change runs the check again | Name it in `outside` |
| An environment variable | A variable the check sets in its `env` is part of its definition, and a new value runs it again. A variable set only in your shell is not seen | Set what the tests depend on in `env`, or mark the check `fresh` |
| A service, a database, the network, the clock or the time zone | Does not see it | Mark the check `fresh` |
| Dependencies | The lockfiles each runner knows (`Cargo.lock`, `Package.resolved`, `requirements.txt`, `poetry.lock`, `uv.lock`, `Pipfile.lock`) are in every cover, so a change runs it again. So are local path dependencies of a `"package"` cover. A dependency that no file in the repository pins is not seen | Commit the lockfile, or name the file that pins it in `also` |
| The toolchain | Each tool's version is recorded, and a different version on this machine runs it again; so does a change to a pin file such as `rust-toolchain.toml` or `.python-version`. A tool whose version cannot be read runs every time | Nothing |
| The platform | A receipt answers only on the platform that made it. `--anywhere` widens one call | Name `platforms` to require a proof on each |
| A new build of `ccjin` | `ccjin run` answers only from receipts this build wrote, so each check runs once more | Nothing |
| A test that fails, then passes | Jin runs the failing test once more, alone. If it passes, the check is `flaky` (exit 7) with the test named, and it is not proven unless `flaky_ok = true` or `--flaky-ok` says so | Fix the test, or accept it with `flaky_ok` |
| A test that passed by chance | Jin cannot tell. A `proven` receipt answers until its inputs change | `ccjin reproduce <receipt>`, or mark the check `fresh` |
| The covered code, while the run goes on | The run is `broken` and its receipt answers nothing | Run it again |

**When to turn reuse off.** Mark a check `fresh = true` when its result depends on anything outside the repository:
a service, the network, the time, the state of the machine. Its receipts are then records with an age and never
answer. Use `ccjin run --fresh` for one call that must run whatever the receipts say, such as the last check before a
release, and `ccjin run --sealed` to run on a clean copy of exactly the code that was hashed, out of reach of anyone
editing the folder.

## Install

You need git and the test tools your checks name (`cargo`, `swift`, `pytest`, `go`, `vitest`, ...). `ccjin` itself is
one binary for macOS (Apple silicon and Intel), Linux (x86_64 and arm64) and Windows (x64 and arm64).

**curl** (macOS and Linux). The script checks the download against the release's signed `checksums.txt` and installs
to `~/.ccjin/bin`, linked into `~/.local/bin`; it needs `minisign` for the signature check:

```sh
curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh
```

**Homebrew** (macOS and Linux):

```sh
brew install codedaptive/codechi/ccjin
```

**Windows** (PowerShell). Download the script, review it, then run it; it installs to `%LOCALAPPDATA%\ccjin\bin` and
adds that folder to your PATH:

```powershell
irm https://raw.githubusercontent.com/codedaptive/jin/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Each prints the installed version at the end; `ccjin --version` shows it again. Setting `CCJIN_VERSION` to a release tag pins that
release. To remove it: `sh -s -- --uninstall` after the curl line, `brew uninstall ccjin`, or `-Uninstall` on the
Windows script.

**From source**, with a current stable Rust toolchain:

```sh
git clone https://github.com/codedaptive/jin
cd jin
cargo build --release -p cli
./target/release/ccjin install
```

`ccjin install` places `ccjin` in `~/.local/bin` and offers a skill file for coding agents (Claude Code, Codex,
Cursor); `ccjin uninstall` removes exactly what install placed and never touches a receipt.

## Quick start

This is a small Rust library, `invoice`, with three tests, in a git repository. Every line of output below is what
`ccjin` printed.

**1. Say what the checks are.** `ccjin init` proposes a check file from the build files:

```console
$ ccjin init
wrote jin.toml (cargo workspace): invoice-unit
made validation/jin/
added validation/jin/** -diff merge=binary to .gitattributes
next: git add jin.toml validation/jin .gitattributes, then: ccjin checks
```

The file it wrote holds one check: the command, the code it covers and its level.

```toml
[[check]]
id     = "invoice-unit"
run    = "cargo test --manifest-path Cargo.toml --lib"
covers = "package"
level  = "unit"
```

`ccjin checks` reads every `jin.toml` that git tracks and says whether each reads clean:

```console
$ git add jin.toml validation/jin .gitattributes
$ ccjin checks
invoice-unit  test  runner cargo; covers its package
next: every check file reads clean; to prove the checks: ccjin run
```

**2. Run, then ask again.** The first `ccjin run` runs the tests and writes a receipt. The second finds that nothing
the check covers has changed, and answers from the receipt without running anything.

![ccjin run runs three tests and writes a receipt; a second ccjin run answers from the receipt and does not run again](docs/assets/jin-run.svg)

```console
$ ccjin run
invoice-unit  test  proven  3 tests  ran 12 s
  receipt: validation/jin/invoice-unit/eb60a3d1b31a46e9.json

1 check: 1 proven
next: save the receipt files under validation/jin/ with your work
$ ccjin run
invoice-unit  test  proven  3 tests  receipt eb60a3d1b31a46e9, macos-arm64; nothing it covers has changed; not run again

1 check: 1 proven
next: nothing to do: every selected check is proven
```

**3. Commit the receipt, and ask about the commit.** The receipt is a file under `validation/jin/`, committed with
the change it proves. After that, `ccjin proven <commit>` answers in any clone from the commit alone, and
`ccjin show` prints what the receipt holds: the command, the exact code, the tools and the counts.

![ccjin proven HEAD answers proven from the commit's receipt; ccjin show prints the receipt's verdict, code hash, command, platform, tools and test counts](docs/assets/jin-proven.svg)

```console
$ ccjin proven HEAD
invoice-unit  test  proven  on this code  receipt eb60a3d1b31a46e9  (unit; macos-arm64)
next: nothing to do: every selected check is proven
$ ccjin show invoice-unit
receipt  eb60a3d1b31a46e9  in validation/jin/invoice-unit/
check    invoice-unit  test  level unit
verdict  proven  exit code 0
code     b1cf95b72a0b107cde3f276c0513e34705f475d7358d42ab724e37e9982d0eaf  commit c8bceae471550b40c0b9288813e02fa7246c6ffc  clean  not sealed
covers   package
command  cargo test --manifest-path Cargo.toml --lib
platform macos-arm64  machine 33874ca7ef37
tools    cargo 1.95.0, rustc 1.95.0
tests    3 passed, 0 failed, 0 skipped
log      496 characters
next: the whole output: ccjin show eb60a3d1b31a46e9 --log
```

A receipt is a record for agents that work together, not an attestation; anyone who can write to the repository can
write one. `ccjin reproduce <receipt>` runs the check again on a clean checkout of the receipt's commit and says
whether it gives the same verdict. The [top of this page](#code-chi-jin) says what a receipt is and is not.

**4. Change the code.** After an edit to `src/lib.rs`, `ccjin status` names the file that changed and the receipt
that no longer answers. The run then names the failing test by file and line, and its last line is the next step.

![ccjin status says src/lib.rs changed since the receipt; ccjin run reports one failed test at src/lib.rs:23 and the command to rerun it](docs/assets/jin-failed.svg)

```console
$ ccjin status
invoice-unit  test  unproven  src/lib.rs changed since receipt eb60a3d1b31a46e9 (proven)
next: ccjin run
$ ccjin run
invoice-unit  test  failed  3 tests, 1 failed  ran 5 s
  src/lib.rs:23:9  tests::tax_is_added
    assertion `left == right` failed
  left: 3000
 right: 1200
  receipt: validation/jin/invoice-unit/5110b59b3b8321ae.json

1 check: 1 failed
next: fix the 1 failing test above, then run: ccjin run invoice-unit --failed
```

With the code fixed, `--failed` runs only the test that failed:

```console
$ ccjin run invoice-unit --failed
invoice-unit  test  proven  1 test  ran 5 s

1 check: 1 proven
next: those tests pass; now the whole check: ccjin run invoice-unit
```

**5. Make sure each receipt covers everything its tests read.** `ccjin learn` runs a check once under Jin's own
tracer and names every tracked file the tests read that the check's cover leaves out, with the `also` line that adds
it, so a changed fixture does not leave a stale receipt standing. Right after `ccjin init` has built the library:

```console
$ ccjin learn
invoice-unit  test  proven  ran 3 s
next: nothing to add: every selected check's cover holds what its run read
```

Exit 0 means the whole run was seen and read nothing outside the cover. On macOS, after you edit code, the first
`ccjin learn` compiles again, and the linker (`/usr/bin/cc`) is a program Jin's tracer cannot watch: it says so and
exits 3. Run it again. With nothing left to build, nothing links, and the second run is seen whole
([step 5 of Adopting ccjin](#adopting-ccjin) has the other cases).

[Adopting ccjin](#adopting-ccjin) below has a check file for a Rust workspace, a Swift package and a Python
repository.

## What it is

Jin is a command-line tool, `ccjin`, for a repository that coding agents, people or both work in. The repository
says what its checks are in a file, `jin.toml`: each check is a command, the code it covers and a level such as
`unit` or `integration`. Jin runs them and keeps the receipts in the repository, under `validation/jin/`.

**It works with the tools you have now.** A check is the test command you already run: `cargo test`, `pytest`,
`swift test`, `go test`, `vitest`, or any other command. The repository stays plain git, a receipt is a plain JSON
file, and nothing else has to be installed.

Jin never edits code, and it never decides what a result blocks. That stays with whoever asked.

## What it takes off your hands

- **Tests that run again on code that has not changed.** Jin answers from the receipt. A check runs again when the
  code it covers, its own definition, the tools or the platform have changed; what it cannot see is in
  [What makes a check run again](#what-makes-a-check-run-again).
- **"The tests pass", with nothing to show for it.** A receipt names the command, the exact code, the tool
  versions, the platform, the counts and each failing test. `ccjin show` prints it, and `ccjin reproduce` runs it
  again at its commit in a clean checkout and compares.
- **A whole suite run for a one-file change.** Each check says what code it covers, so `ccjin run <path>` runs only
  the checks that cover that path, and a change outside a check's cover leaves its receipt standing.
- **A run that never finished, counted as a pass.** A missing tool, a hung run and a run that found no tests each
  get their own verdict and exit code. None of them is ever "proven".
- **A flaky test that sends the work back.** A failing test is run once more, alone. If it passes, the check is
  `flaky`, with the test named: on the record, and answered from the receipt later, so nobody loops waiting for a
  lucky pass. It counts as proven only where you say flaky is acceptable.
- **Results that stay on one machine.** Receipts are committed with the change they are about. `ccjin proven <commit>`
  answers in any clone from the commit alone, with no checkout and no run, so a merge step asks once.
- **Secrets and machine names in shared files.** A receipt is scrubbed before it is written: no path outside the
  repository, no host name, nothing that looks like a token or a key.
- **Pages of test output to read.** The answer is a few lines with the next step as the last one. `--json` gives a
  script the same facts.

## By hand, and with ccjin

| You want to | By hand | With ccjin |
|---|---|---|
| Run the tests | `cargo test`, `pytest`, ... | `ccjin run` |
| Know whether they passed on this exact code | Run them again | `ccjin status` |
| Run only what a change touches | Work out which suites it touches | `ccjin run <path>` |
| Run only the tests that failed | Copy their names into a filter | `ccjin run <check> --failed` |
| See why a check failed | Scroll back through the output | `ccjin show <check>` |
| Check a commit before merging it | Check it out and run everything, or find the CI log | `ccjin proven <commit>` |
| Check a result someone else reports | Take their word | `ccjin reproduce <receipt>` |

## Commands

| Verb | What it gives |
|---|---|
| `ccjin run [<check or path>...]` | Each selected check proven, failed or not: answered from a receipt where one holds, run where none does |
| `ccjin run -- <command>` | One command run as a check, with no check file |
| `ccjin status [<check or path>...]` | What is proven on the code as it stands, and what changed for the rest. Runs no check |
| `ccjin proven <commit>` | Whether a commit is proven, check by check, read from the commit's own receipts. Runs no check |
| `ccjin show <receipt or check>` | One receipt: verdict, code, command, platform, tools, each failing test |
| `ccjin reproduce <receipt>` | Runs the receipt's check again at its commit in a clean checkout and compares |
| `ccjin checks` | Reads and checks every `jin.toml`: each check and what it covers |
| `ccjin init` | Proposes a `jin.toml` from the build files, makes `validation/jin/`, adds its line to `.gitattributes` |
| `ccjin learn [<check or path>...]` | Runs each selected check once under Jin's own tracer and reports each tracked file it read that its cover leaves out. Writes no receipt |
| `ccjin stats` | What `ccjin run` did on this machine: calls, checks run and answered, time spent and saved |
| `ccjin clean` | Removes the store's old logs and moved results files; receipts are kept |

Output is plain text whose last line is the next step; `--json` gives the same facts as one object
(`crates/cli/JSON.md`). Every verb is safe to repeat. `ccjin help` is the full reference.

Runners read the output of `cargo test`, `swift test`, `pytest`, `go test`, `vitest` and JUnit XML; any other
command is a `kind = "command"` check, judged by its exit code.

## Exit codes

The first that applies wins.

| Code | Meaning |
|---|---|
| 2 | Usage error, a problem in a check file, no check matches, not a git repository, a commit that does not resolve |
| 1 | At least one check failed |
| 5 | A run hung or broke, or a check is disputed |
| 3 | A check's runner or tool is not available |
| 4 | A check ran no test |
| 7 | A check is flaky, and flaky does not count for it |
| 6 | A check is unproven: no receipt answers, or a `--failed` run passed, which does not prove the whole check |
| 0 | Every selected check is proven, or flaky where flaky counts for it |

`ccjin learn` has its own exits; `ccjin help` lists them.

## Receipts and the store

`validation/jin/<check>/<id>.json` is one receipt, tracked by git. A receipt's id is a hash of its own text, so two
branches never write different text to the same path and receipts merge without conflict. The directory is all
another machine needs: `ccjin proven <commit>` gives the same answer in every clone.

A receipt is never changed. A new run is a new receipt, and a run that is killed leaves no half receipt.

**Receipts in diffs and pull requests.** A call answered from a receipt writes nothing. A run writes one receipt
file and, where the runner counted tests, a small list of test names beside it. The first run of the throwaway
library above wrote a receipt of 2,480 bytes. In Jin's own repository, whose checks run suites of up to about 1,700
tests, the 22 receipts are 2 KB to 323 KB (median 141 KB), and in the last 60 commits, 45 carried receipts, 4.5
files each on average and 8 at most. A run on changed code replaces the receipts that no longer answer, so a
repository holds one standing receipt for each check and platform; git history keeps the older ones.

None of it needs reading in review:

- `ccjin init` marks the folder `-diff`, so a diff prints `Binary files /dev/null and b/validation/jin/... differ` for a receipt, `git diff --stat`
  prints `Bin 0 -> 2480 bytes`, and there are no lines to scroll.
- To leave the receipts out of a diff you read, give git a pathspec: `git diff main -- . ':!validation/jin'`.
- To fold them in the pull request on GitHub, add `validation/jin/** linguist-generated=true` to `.gitattributes`.
  GitHub collapses files marked generated and still counts them in the file list.
- A reviewer who wants the proof asks `ccjin proven <commit>`, or `ccjin show <check>` for one receipt, instead of
  reading the file.

`.jin/` at the top of the working folder is the local store: an index of the directory, the logs and each run's
full test list. It ignores itself in git. Delete it and no answer changes.

## Adopting ccjin

`ccjin help` lists every verb, option and exit code. This is the short way in.

**1. Draft.** `ccjin init` at the top of the repository proposes a `jin.toml` from a top `Cargo.toml` (a unit and
an integration check per package) and from pytest configuration (one `pytest` check), makes `validation/jin/` and
adds `validation/jin/** -diff merge=binary` to `.gitattributes`, in place of an earlier `validation/jin/** -diff`
line, so git never merges two receipts' text into one file. It never overwrites a `jin.toml`. Commit all three. One top
`jin.toml` works: `ccjin run <path>` and `ccjin status <path>` select the checks declared at or under the path and
the checks whose cover takes in a file at or under it. A check with no `covers` is selected by a path only when it
is declared at or under that path, so a narrow run never starts a whole suite. A `jin.toml` beside the code it tests
is the tidier shape for a large repository.

**2. One `[[check]]` per command and level.** `id` is unique across the repository. `run` is a command run from
the file's folder with no shell (write `sh -c '...'` where one is needed). `level` is a label, and a receipt of one
level never answers for another. Teams use:

| Level | What it runs |
|---|---|
| `unit` | The tests of one file or function: fast, nothing real outside the code |
| `zone` | The tests of one zone's parts working together |
| `integration` | The tests across zones |
| `validation` | A measure against its threshold, and the full drive of the product |

**3. Say what each check covers.** `covers` is the code its receipt stands for: a list of paths and globs from the
file's folder (`*` and `?`; `**` is refused, since a glob already reaches every depth), or `"package"` for a Cargo
package. `also` names what the run reads outside `covers`, such as fixtures and test scripts. Each runner adds its
own pin files to every cover by itself: `Cargo.lock` and `rust-toolchain.toml` for cargo; `Package.resolved` and
`.swift-version` for swift; `requirements.txt`, `poetry.lock`, `uv.lock`, `Pipfile.lock` and `.python-version`
for pytest. With no `covers`, a check covers the whole repository and runs again after any change.

**A Rust workspace:** one `jin.toml` beside each crate's `Cargo.toml`. `covers = "package"` is the package, the
packages it depends on by path, and the files at the top of the repository other than `.md` files and any
`jin.toml` (no cover takes in a `jin.toml`).

```toml
# crates/store/jin.toml
[[check]]
id     = "store-unit"
run    = "cargo test --manifest-path Cargo.toml --lib"
covers = "package"
level  = "unit"

[[check]]
id     = "store-zone"
run    = "cargo test --manifest-path Cargo.toml --test zone"
covers = "package"
level  = "zone"
```

**A Swift package tree:** `"package"` reads only Cargo, so a Swift package names its paths. One `jin.toml` beside
each `Package.swift`:

```toml
# apps/Viewer/jin.toml
[[check]]
id     = "viewer-unit"
run    = "swift test --filter ViewerTests"
covers = ["Package.swift", "Sources/", "Tests/ViewerTests/"]
level  = "unit"
```

A local package dependency (`.package(path: "../Core")`) is outside the folder: name it in `covers` (`"../Core/"`)
so a change there runs the check again.

**A Python repository:** one `jin.toml` per package folder, or one at the top when the repository is one package.

```toml
# search/jin.toml
[[check]]
id     = "search-unit"
run    = "pytest tests/unit"
covers = ["src/", "tests/unit/"]
also   = ["tests/conftest.py", "fixtures/"]
level  = "unit"
```

Behind a launcher (`poetry run pytest`, or `pipenv`, `pdm`, `hatch`, `rye`; `yarn` and `bun` for JavaScript), ccjin
works the runner out by itself.

**A mixed repository:** each language's folder gets its own `jin.toml` as above. A test that crosses them is an
`integration` check in the top `jin.toml`, covering every folder it exercises. A command whose output no runner reads
(a shell script, a make target) is `kind = "command"`: its exit code is the verdict. Where its output holds a tool's
test results, such as the lines of a `cargo test`, the receipt records the counts and the failing tests; where it
holds none, the receipt and every report say the tests were not counted, never 0.

**4. Check the file before it lands.** `ccjin checks` reads every tracked `jin.toml` and prints each problem as
`file:line:col  what  fix`; exit 0 means every file reads clean. Then `ccjin run --level unit` proves the first
receipts, and `ccjin status` shows what is proven on the code as it stands. Commit the receipts under
`validation/jin/` with the change they prove.

**5. Find what a check reads that its cover leaves out.** A receipt is only as right as its cover: a fixture the
tests read but `covers` and `also` do not name can change without the check running again. `ccjin learn [<check or
path>...]` runs each selected check once under Jin's own tracer and prints each tracked file the run read outside
its cover, with the `also` line that adds it. It writes no receipt. It exits 2 when it found such a file, 3 when part
of the run could not be watched, 5 when the run hung or broke, and 0 when the whole run was seen and read nothing
outside the cover. `ccjin init` makes a learning run of each check it proposes and writes what it finds into `also`;
`--no-learn` skips it.

**`ccjin learn` on macOS.** macOS does not let Jin's tracer watch a program under `/usr/bin`, `/bin`, `/sbin` or
`/System`, or anything such a program starts. A check that starts `/bin/sh` is one such run, and so is a
`cargo test` that has to link, because the Rust compiler starts `/usr/bin/cc`. `ccjin learn` never calls a cover
complete when it did not see the whole run: it names the program, exits 3, and `ccjin init` leaves that check as
drafted with a `note:`.

```console
$ ccjin learn
slug-cases  command  proven  ran 1 s
  note: /bin/sh was not watched, so what it read was not seen: start the tool by a path outside those folders or make the learning run on Linux
next: start the tool by a path outside those folders or make the learning run on Linux, then: ccjin learn slug-cases
```

What to do, by case:

- **A `cargo` check that had to link:** run `ccjin learn` once more. With nothing left to build, nothing links, and
  the whole run is seen. If `ccjin init` left a `note:` on a check for this reason, run `ccjin learn` after it in the
  same way and add the `also` lines it prints.
- **A tool you start from a system folder,** such as `/usr/bin/python3`: start one installed elsewhere, such as
  Homebrew's, by its path or ahead of the system one on `PATH`.
- **A check that must go through a system program,** such as a shell script run by `/bin/sh`: make the learning run
  on Linux, where Jin's tracer uses `ptrace` and sees every program. A Linux machine or container where `ptrace` is
  allowed will do. The `also` lines it gives name files in the repository, so they apply on macOS as well, unless
  the tests read different files on each platform.
- **Until then,** name what the unwatched program reads in `also` by hand. The receipt is only as right as that
  list.

## What a receipt answers for

A receipt answers `ccjin run` and `ccjin status` only for the same covered code, the same check definition, this
machine's platform and the tool versions this machine has now. A new compiler makes each check that uses it run
once again; the reply names the platform or tool that differs. `--anywhere` widens one call to a receipt from any
platform and tool versions, its code and definition still matching. `ccjin proven <commit>` reads only the commit,
so it counts a receipt from any platform unless asked with `--here`, and every clone gives it the same answer. A
check that must be proven on each platform names them in `platforms`.

**Flaky tests.** A check whose tests all passed in the end, but where one failed first and passed when run again,
is `flaky`, exit 7, with the test named. It is not proven unless the check sets `flaky_ok = true` or the call adds
`--flaky-ok`. A flaky receipt answers later runs like any other, so asking again starts nothing and never waits for
a lucky pass. Setting `flaky_ok` changes how the verdict counts, not what runs, so it runs nothing again.

**Side runs.** A second run of a `fresh` check, or a `--fresh` run, on the same code leaves the earlier receipt in
`validation/jin/` and names it in its `replaces`; answers come from the newer one, and `ccjin show <id>` still shows
the earlier one. After an edit to the covered code the next run leaves only its own receipt.

**Checks side by side.** One check runs at a time in a folder; a second caller waits and is answered by the first
run's receipt when it is for the same code. A check marked `parallel = true` does not wait for other checks in its
folder.

## What it saved

Every `ccjin run` adds a line to a record kept on the machine (never shared; `stats = false` in
`~/.config/ccjin/config.toml` stops it). `ccjin stats` reports, for the last 7 days or `--since <time>`, the calls,
the checks run, the checks answered from a receipt and the share answered, the time spent running and the time
saved, in total and for each repository. A check answered from the same receipt again in the same session or folder
counts once.

The time saved is the measured wall time of the runs whose receipts answered: what each of those runs took when it
ran. It is not a measurement of a run that did not happen.

Here is one week on one machine: the one where Jin is built, which runs several agent teams on their own
repositories. The command was run on 2026-12-10, and the report then lists each repository on its own line:

```console
$ ccjin stats --since 7d
ccjin run on this machine since 2026-12-03T23:49:39Z: 18370 calls, 25835 checks run, 4679 answered from a receipt (15% answered), 1560488 s running, 269177 s saved
```

269,177 seconds is 74.8 hours of test runs that were not repeated, because a receipt already answered for that code.
These figures come from one machine and one set of teams. They are not a benchmark. Your share depends on how often
your agents ask about code that has not changed since the last run. To measure your own, use Jin for a week, then
run `ccjin stats --since 7d` (or `--since 1d` for one day). The record stays on your machine.

## Part of Code Chi, works with MOOT

Jin is one of the [Code Chi](https://code-chi.ai) tools for teams of coding agents. Jin needs none of the others.
Of the rest, Xiu needs Ting and Dan needs Wuji.

| Tool | What it does |
|---|---|
| [Code Chi Dan](https://github.com/codedaptive/dan) (`codeteam2`; ccdan is coming) | Turns a git repository into a working team of coding agents and moves each change from a written task to tested code. Needs Wuji |
| [Code Chi Ting](https://github.com/codedaptive/ting) (`ccting`) | Reads a repository's source into an index and answers questions about the code from it |
| [Code Chi Tao](https://github.com/codedaptive/tao) (`cctao`) | Checks code against the rules a repository has chosen |
| **Code Chi Jin** (`ccjin`) | Skips tests that already passed on the same inputs, with a receipt for each run (this repository) |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) (`ccwuji`) | Writes git history for a team of agents; the repository stays plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) (`ccxiu`) | Edits code across files, checked before it writes. Needs Ting |
| [`ccvcslib`](https://github.com/codedaptive/ccvcslib) | The Rust library through which every Code Chi tool asks version control its questions. Jin builds against it |
| [MOOT](https://github.com/codedaptive/mootx01-ce) (`mootx01`) | The memory layer for coding agents: keeps what your agents learn from one session to the next |

Jin's MOOT-aware mode, which files flaky tests, reruns and receipts reused in MOOT, is planned.

Tao checks code against the rules a repository has chosen; Jin runs the repository's tests and keeps a receipt of
each run. Receipts are plain files in the repository, so whatever saves and
lands the work carries its proof along.

## What is in this repository

| Folder | What |
|---|---|
| `crates/procio/` | The one place that runs another program: limited environment, scratch home, time limit, kill |
| `crates/checks/` | The check file `jin.toml`: reading it, checking it, what each check covers |
| `crates/receipts/` | The receipt: hashes, the store, scrubbing, the answer from a receipt |
| `crates/runners/` | One runner per test tool: run it, keep what it printed, give the verdict |
| `crates/cli/` | The binary `ccjin`: verbs, output, exit codes; `JSON.md` is the `--json` reference |
| `validation/jin/` | The folder for this repository's own receipts |
| `rules/`, `tao.toml` | The rules `cctao check` holds this code to |
| `scripts/`, `Makefile` | The test and acceptance targets |

## Tests

```bash
make check
make test GROUP=unit
make test GROUP=integration
make accept
```

## Security

See [`SECURITY.md`](SECURITY.md) for what ccjin does on your machine and how to report a vulnerability privately.

## Contributing

Issues and pull requests are welcome; see [`CONTRIBUTING.md`](CONTRIBUTING.md). Changes are listed in
[`CHANGELOG.md`](CHANGELOG.md).

## License

MIT; see `LICENSE`. Third-party notices are in `NOTICE`.
