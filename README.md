# Code Chi Jin

Code Chi Jin (`ccjin`) runs what a repository declares as its checks-by-running and keeps a receipt for each run.
Tessera reads the pieces, Wuji sets them, Tao checks that they are true, and Jin shows what they hold under
load, and keeps the record. A repository declares its checks in `jin.toml`; the receipts are committed under
`validation/jin/`, and the local store is `.jin/`.

Spec: `docs/spec/SPEC-jin.md`. Mission: `~/dev_docs/forge-design/MISSION-tensile-2026-11-20.md`. Built by team-jin,
a codeteam-jj (v5.5) team.

A Cargo workspace, one crate per lane: `procio` (the one place that runs another program), `checks` (the check
file), `receipts`, `runners`, and `cli` (the binary `ccjin`).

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

Each prints the installed version at the end; `ccjin --version` shows it again. `CCJIN_VERSION=v0.5.0` pins a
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

## Adopting ccjin

The full rules are in `docs/spec/SPEC-jin.md` (section 4, the check file; section 6, the verbs; section 10, the
runners). This is the short way in.

**1. Draft.** `ccjin init` at the top of the repository proposes a `jin.toml` from a top `Cargo.toml` (a unit and
an integration check per package) and from pytest configuration (one `pytest` check), makes `validation/jin/` and
adds `validation/jin/** -diff merge=binary` to `.gitattributes`, in place of an earlier `validation/jin/** -diff`
line, so git never merges two receipts' text into one file. It never overwrites a `jin.toml`. Commit all three. One top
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
0.5.0 works the runner out by itself. Releases before 0.5.0 cannot: there, a Python check behind a launcher adds
`runner = "pytest"`, which does no harm later.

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
of the run could not be watched (on macOS, a program under `/usr/bin` or `/bin` hides what it reads; make the
learning run on Linux for those), 5 when the run hung or broke, and 0 when the whole run was seen and read nothing
outside the cover. `ccjin init` makes a learning run of each check it proposes and writes what it finds into `also`;
`--no-learn` skips it.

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

## How it fits Code Chi

Code Chi is a family of tools for teams of coding agents. Each is useful alone; Jin needs none of the others.

| Tool | What it does |
|---|---|
| Code Chi Dan (`ccdan`) | Turns a git repository into a working team of coding agents and moves each change from a written task to tested code |
| Code Chi Ting (`ccting`) | Reads a repository's source into an index and answers questions about the code from it |
| [Code Chi Tao](https://github.com/codedaptive/tao) (`cctao`) | Checks code against the rules a repository has chosen |
| **Code Chi Jin** (`ccjin`) | Runs a repository's tests and builds and keeps a receipt of each run (this repository) |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) (`ccwuji`) | Writes git history for a team of agents; the repository stays plain git |
| Code Chi Xiu (`ccxiu`) | Changes source code by name: edits, renames, moves and deletes across files |
| [`ccvcslib`](https://github.com/codedaptive/ccvcslib) | The Rust library through which every Code Chi tool asks version control its questions. Jin builds against it |

Tao checks code without running it; Jin runs it. Receipts are plain files in the repository, so whatever saves and
lands the work carries its proof along.
