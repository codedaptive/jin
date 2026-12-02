# Code Chi Jin

Code Chi Jin (`ccjin`) runs what a repository declares as its checks-by-running and keeps a receipt for each run.
Tessera reads the pieces, Mortar sets them, Tao checks that they are true, and Jin shows what they hold under
load, and keeps the record. A repository declares its checks in `jin.toml`; the receipts are committed under
`validation/jin/`, and the local store is `.jin/`.

Spec: `docs/spec/SPEC-jin.md`. Mission: `~/dev_docs/forge-design/MISSION-tensile-2026-11-20.md`. Built by team-jin,
a codeteam-jj (v5.5) team.

A Cargo workspace, one crate per lane: `procio` (the one place that runs another program), `checks` (the check
file), `receipts`, `runners`, and `cli` (the binary `ccjin`).

## Adopting ccjin

The full rules are in `docs/spec/SPEC-jin.md` (section 4, the check file; section 6, the verbs; section 10, the
runners). This is the short way in.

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

Behind a launcher (`poetry run pytest`, or `pipenv`, `pdm`, `hatch`, `rye`; `yarn` and `bun` for JavaScript), ccjin
0.4.0 works the runner out by itself. Releases before 0.4.0 cannot: there, a Python check behind a launcher adds
`runner = "pytest"`, which does no harm later.

**A mixed repository:** each language's folder gets its own `jin.toml` as above. A test that crosses them is an
`integration` check in the top `jin.toml`, covering every folder it exercises. A command whose output no runner reads
(a shell script, a make target) is `kind = "command"`: its exit code is the verdict, and its report says no test
count was read.

**4. Check the file before it lands.** `ccjin checks` reads every tracked `jin.toml` and prints each problem as
`file:line:col  what  fix`; exit 0 means every file reads clean. Then `ccjin run --level unit` proves the first
receipts, and `ccjin status` shows what is proven on the code as it stands. Commit the receipts under
`validation/jin/` with the change they prove.
