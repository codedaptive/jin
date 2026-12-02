<img src="docs/assets/jin-hero.png" alt="Code Chi Jin: never re-run a test that already passed. Proof of every run, saved in your repo." width="100%">

<div align="center">

# Code Chi Jin

### Run a repository's checks once, and keep the receipt.

</div>

An agent says "the tests pass". Which tests, on which code, with which tools? And when three agents and a landing
script each need the same answer, the same suite runs four times on code that has not changed.

Code Chi Jin (`ccjin`) runs the checks a repository declares and writes a receipt of each run into the repository.
The next question about the same code is answered from the receipt, with no second run; anyone who has the commit
can read the result, and can run it again to check it.

[![release](https://img.shields.io/github/v/release/codedaptive/jin?label=release&color=success)](https://github.com/codedaptive/jin/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20·%20Linux%20·%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

> **First public release in preparation.** The tag `v0.4.0` follows; until then, build from `main`.

## What it is

A repository declares its checks in `jin.toml`: a command, the code it covers and a level. The receipts are
committed under `validation/jin/`, and the local store is `.jin/`.

A receipt says what ran, against which code, with which tool versions, the verdict, and where the evidence is.
`ccjin` answers from a receipt only when nothing that could change the answer has changed: the covered code, the
check's definition, the platform and the tools. Otherwise it runs the check and writes a new receipt. It never
edits code, and it never decides what a verdict blocks: that is the caller's.

- "Could not finish" is never a pass. A missing tool, a hung run and a run with no tests each have their own exit
  code.
- A receipt is never changed. A new run is a new receipt, and a run that is killed leaves no half receipt.
- A receipt that is committed is scrubbed first: no path outside the repository, no host name, no secret.
- It needs nothing else installed: a plain git repository and the test tools its checks name.

## Install

You need macOS, Linux or Windows, git, a current stable Rust toolchain to build, and the test tools your checks
name (`cargo`, `swift`, `pytest`, `go`, `vitest`, ...).

```sh
git clone https://github.com/codedaptive/jin
cd jin
cargo build --release -p cli
./target/release/ccjin install
```

`ccjin install` places `ccjin` in `~/.local/bin` and offers a skill file for coding agents (Claude Code, Codex,
Cursor); `ccjin uninstall` removes exactly what install placed and never touches a receipt.

## Quick start

In a git repository:

```sh
ccjin init       # proposes jin.toml from the build files, makes validation/jin/
ccjin checks     # reads every jin.toml and prints each problem as file:line:col
ccjin run        # runs each check that no receipt answers, and writes its receipt
ccjin status     # what is proven on the code as it stands; runs nothing
```

Commit `jin.toml` and the receipts under `validation/jin/` with the change they prove. Run `ccjin run` again on
the same code and it answers from the receipts. [Adopting ccjin](#adopting-ccjin) below has a check file for a Rust
workspace, a Swift package and a Python repository.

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
| 6 | A check is unproven: no receipt answers, or a `--failed` run passed, which does not prove the whole check |
| 0 | Every selected check is proven |

## Receipts and the store

`validation/jin/<check>/<id>.json` is one receipt, tracked by git. A receipt's id is a hash of its own text, so two
branches never write different text to the same path and receipts merge without conflict. The directory is all
another machine needs: `ccjin proven <commit>` gives the same answer in every clone.

`.jin/` at the top of the working folder is the local store: an index of the directory, the logs and each run's
full test list. It ignores itself in git. Delete it and no answer changes.

## Adopting ccjin

`ccjin help` lists every verb, option and exit code. This is the short way in.

**1. Draft.** `ccjin init` at the top of the repository proposes a `jin.toml` from a top `Cargo.toml` (a unit and
an integration check per package) and from pytest configuration (one `pytest` check), makes `validation/jin/` and
adds `validation/jin/** -diff` to `.gitattributes`. It never overwrites a `jin.toml`. Commit all three. One top
`jin.toml` works: `ccjin run <path>` and `ccjin status <path>` select the checks declared at or under the path and
the checks whose cover takes in a file at or under it. A check with no `covers` is selected by a path only when it
is declared at or under that path, so a narrow run never starts a whole suite. A `jin.toml` beside the code it tests
is still the tidier shape for a large repository. Releases before 0.4.0 select only by where a check is declared.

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
packages it depends on by path, and the files at the top of the repository other than `.md` files and its
`jin.toml`.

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

Behind a Python launcher (`poetry run pytest`, or `pipenv`, `pdm`, `hatch`, `rye`), add `runner = "pytest"`: ccjin
does not work the runner out through one, and `ccjin checks` says so. With the runner named, the run is read as a
plain `pytest` run is: every test by name, and a failed test rerun alone. For JavaScript the runner is worked out
behind `npx`, `pnpm`, `yarn` and `bunx`; behind `bun x`, add `runner = "vitest"`.

**A mixed repository:** each language's folder gets its own `jin.toml` as above. A test that crosses them is an
`integration` check in the top `jin.toml`, covering every folder it exercises. A command whose output no runner reads
(a shell script, a make target) is `kind = "command"`: its exit code is the verdict, and its report says no test
count was read.

**4. Check the file before it lands.** `ccjin checks` reads every tracked `jin.toml` and prints each problem as
`file:line:col  what  fix`; exit 0 means every file reads clean. Then `ccjin run --level unit` proves the first
receipts, and `ccjin status` shows what is proven on the code as it stands. Commit the receipts under
`validation/jin/` with the change they prove.

## How it fits Code Chi

Code Chi is a family of tools for teams of coding agents. Each is useful alone; Jin needs none of the others.

| Tool | What it does |
|---|---|
| **Code Chi Dan** (`ccdan`) | Turns a git repository into a working team of coding agents and moves each change from a written task to tested code |
| **Code Chi Ting** (`ccting`) | Reads a repository's source into an index and answers questions about the code from it |
| **Code Chi Tao** (`cctao`) | Checks code against the rules a repository has chosen |
| **Code Chi Jin** (`ccjin`) | Runs a repository's tests and builds and keeps a receipt of each run. This repository |
| **Code Chi Wuji** (`ccwuji`) | Writes git history for a team of agents; the repository stays plain git |
| **Code Chi Xiu** (`ccxiu`) | Changes source code by name: edits, renames, moves and deletes across files |
| **ccvcslib** | The Rust library through which every Code Chi tool asks version control its questions. Jin builds against it |

Tao checks code without running it; Jin runs it. Receipts are plain files in the repository, so whatever saves and
lands the work carries its proof along.

## What is in this repository

| Folder | What |
|---|---|
| `crates/procio/` | The one place that runs another program: limited environment, scratch home, time limit, kill |
| `crates/checks/` | The check file `jin.toml`: reading it, checking it, what each check covers |
| `crates/receipts/` | The receipt: hashes, the store, scrubbing, the answer from a receipt |
| `crates/runners/` | One runner per test tool: run it, keep what it printed, give the verdict |
| `crates/cli/` | The binary `ccjin`: verbs, output, exit codes; `JSON.md` is the `--json` reference |
| `validation/jin/` | This repository's own receipts |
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
