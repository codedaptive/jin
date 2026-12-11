# AI Start Here: Explain, Install and Use Code Chi Jin

You are an AI assistant meeting the Code Chi Jin (`ccjin`) repository for the first time. Either a user said
something like "this looks useful, can you explain it and set it up?", or you are deciding whether this tool helps
with the work you are doing.

Use this document before improvising.

## Read in this order

1. **This file.** What Jin is, whether it helps, the five-part path from install to a first receipt, and how to
   work with it as an agent.
2. **[`README.md`](README.md).** The same path for a person, then the reference: every command, the check file
   under "Adopting ccjin", and what a receipt answers for.
3. **[`crates/cli/JSON.md`](crates/cli/JSON.md).** Read this before you parse anything: every field of every verb's
   `--json` answer.
4. **[`SECURITY.md`](SECURITY.md).** Read this before you run ccjin in a repository the user does not trust: a
   `jin.toml` is code you run.
5. **[`CONTRIBUTING.md`](CONTRIBUTING.md).** Only when you are changing Jin itself.

[`llms.txt`](llms.txt) is the compact index of the same set. `ccjin help` is the program's own reference; where a
document and the program disagree, the program is right.

## Plain explanation

Use this when the user asks what Jin is:

Jin runs the checks a repository declares, such as its test suites, and keeps a receipt of each run in the
repository: what ran, on exactly which code, with which tools and platform, and the verdict. Asked again on the
same code, it answers from the receipt and runs nothing. It runs a check again only when the code that check
covers, the check itself, the tools or the platform changed. It never edits code, and it never decides what a
result blocks.

The short version:

- One check file, `jin.toml`: each check is a command you already run, the code it covers and a level.
- One command, `ccjin run`, where you would have run the tests. `ccjin status` asks without running anything.
- Receipts are plain JSON files under `validation/jin/`, committed with the change they prove, so
  `ccjin proven <commit>` answers in any clone.
- Text for a person, `--json` for a program, fixed exit codes, and a last line that says what to do next.
- A run that could not finish is never a pass.

## Does it help?

| The need | Answer |
|---|---|
| "Did the tests pass on this exact code?" in a repository with a `jin.toml` | Yes. `ccjin status` answers and runs nothing |
| "Run the tests", when another agent may have run them already | Yes. `ccjin run` answers from the receipt where one holds and runs the rest |
| "Run only what my change touches" | Yes. `ccjin run <path>` runs only the checks that cover that path |
| "Is this commit proven?" before a merge | Yes. `ccjin proven <commit>`, read from the commit alone, in any clone |
| "Check the result another agent reports" | Yes. `ccjin show <receipt>` prints it, and `ccjin reproduce <receipt>` runs it again in a clean checkout |
| "Does this check's receipt cover every file its tests read?" | Yes. `ccjin learn` |
| A repository with no `jin.toml` | `ccjin init` drafts one for Cargo and pytest; otherwise a check is five lines. `ccjin run -- <command>` works with no file at all |
| "Fix the failing test" | No. Jin names the test, its file and its line. You fix it |
| "Decide whether this merge is blocked" | No. Jin sets an exit code; the caller decides what it blocks |
| "Run this untrusted code safely" | No. A check's command runs as the user. Jin is not a sandbox |
| "Prove the tests passed to someone who does not trust the repository" | No. A receipt lets agents that work together skip a run already done on the same inputs; it is not an attestation, and anyone who can write to the repository can write one. `ccjin reproduce <receipt>` runs it again in a clean checkout |
| "Notice a change to an environment variable, a service or a file the check does not declare" | No. A receipt stands for the covered code and what the check declares. Set variables in `env`, name files in `also` or `outside`, and mark a check that depends on a service or the network `fresh`. The README's "What makes a check run again" lists each case |

If the repository has no check file, offer to draft one with the user. Do not invent a repository's checks for it
without saying what each one runs.

## What not to promise

Do not promise:

- that Jin fixes or edits anything;
- that any exit other than 0 was a pass. Exit 3, 4, 5, 6 and 7 each mean a check was not proven;
- that a flaky check is proven. It is not, unless the check sets `flaky_ok = true` or the call adds `--flaky-ok`;
- that a receipt made on another platform, with other tool versions, or by another build of ccjin answers
  `ccjin run`. `ccjin status` and `ccjin proven` count a receipt from any build; `ccjin run` runs the check once;
- that a check's command is contained. It gets the caller's environment and can do anything the user can;
- that `ccjin learn` saw a whole run when it exits 3. On macOS it cannot watch a program under the system's own
  folders, such as `/bin/sh`;
- the tokens-saved line. It is off by default (section 2 says how to switch it on);
- an MCP server. The harness wiring is a skill file and nothing else.

## The path

The five parts below are the same text as in [`README.md`](README.md) and [`llms.txt`](llms.txt). Every block of
output is what ccjin printed on macOS.

## 1. Get it

You need git and the test tools your checks name (`cargo`, `pytest`, `swift`, `go`, `vitest`, or any command you
already run). `ccjin` is one binary for macOS (Apple silicon and Intel), Linux (x86_64 and arm64) and Windows (x64
and arm64): tested on macOS, Linux (Ubuntu 24.04, run under WSL) and Windows. The current release is 0.5.7.

**curl (macOS and Linux).**

```sh
curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh
```

The script downloads the release archive for your machine and installs nothing until its checks pass. The
archive's SHA-256 must be the one in the release's `checksums.txt`. The minisign signature on `checksums.txt` must
verify against the key built into the script, which is the key in `distribution/minisign.pub`. On macOS the binary
must be signed by Codedaptive and pass Gatekeeper. The signature check needs `minisign`; without it the script
stops and prints the command that installs it. The binary goes to `~/.ccjin/bin/ccjin` with a link at
`~/.local/bin/ccjin`. The script ends by printing `ccjin --version`, and tells you when `~/.local/bin` is not on
your PATH. Run the line again to upgrade. To pin a release, end the line with `| CCJIN_VERSION=v0.5.7 sh`.

**Homebrew (macOS and Linux).**

```sh
brew install codedaptive/codechi/ccjin
```

If Homebrew refuses the tap as untrusted, run `brew trust codedaptive/codechi` and install again.

**Windows (PowerShell).** Download the script, read it, then run it:

```powershell
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/jin/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

It checks the minisign signature on `checksums.txt` first (it fetches a hash-pinned copy of minisign when you have
none), then the zip's SHA-256, then that `ccjin.exe` carries a valid Authenticode signature. It installs
`%LOCALAPPDATA%\ccjin\bin\ccjin.exe` and adds that folder to your user PATH; open a new terminal to use it.
`-ExecutionPolicy Bypass` applies to that one run. `-Version v0.5.7` pins a release.

**By hand, the Windows zip included.** Each release at
[github.com/codedaptive/jin/releases](https://github.com/codedaptive/jin/releases) holds
`ccjin-<version>-macos-arm64.tar.gz`, `-macos-x86_64.tar.gz`, `-linux-x86_64.tar.gz`, `-linux-arm64.tar.gz`,
`-windows-x64.zip` and `-windows-arm64.zip`, with `checksums.txt` and `checksums.txt.minisig`. Download your
archive and those two files into one folder, then check the signature and the checksum yourself.

The signature, on any system that has `minisign` (on Windows, `winget install minisign`, `scoop install minisign`
or `choco install minisign`):

```sh
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
```

It must print `Signature and comment signature verified`. The key is the second line of
`distribution/minisign.pub`, key id `BC4D1E6ABCB5B788`.

The checksum:

```sh
shasum -a 256 -c --ignore-missing checksums.txt       # macOS
sha256sum -c --ignore-missing checksums.txt           # Linux
```

It must print your archive's name and `OK`. On Windows, compare the two hashes these print:

```powershell
(Get-FileHash .\ccjin-v0.5.7-windows-x64.zip -Algorithm SHA256).Hash.ToLower()
Select-String ccjin-v0.5.7-windows-x64.zip .\checksums.txt
```

Then unpack. A tarball holds `ccjin`, `LICENSE` and `README.md`: `tar -xzf` it and put `ccjin` in a folder on your
PATH. A zip holds `ccjin.exe`, `LICENSE` and `README.md`: `Expand-Archive` it into a folder of its own and add that
folder to your PATH.

**For a coding agent.** `ccjin install --no-place --target claude` writes the ccjin skill to
`~/.claude/skills/ccjin/SKILL.md` when `~/.claude` is there. `codex` and `cursor` are the other two targets, and
the binary stays where your installer put it.

**Remove it.**

- curl: `curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh -s -- --uninstall`
  removes the binary and its link.
- Homebrew: `brew uninstall ccjin`.
- Windows script: `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall` removes `ccjin.exe`, its
  folder when that leaves it empty, and the PATH entry.
- By hand: delete the folder you unpacked into, and its PATH entry.
- `ccjin uninstall` removes exactly what `ccjin install` placed: the skill files, the folders it made for them, its
  own record, and the binary where `ccjin install` copied one.

None of these touches a repository. Your `jin.toml` and the receipts under `validation/jin/` are your files and
stay. So do each repository's local store, `.jin/`, and the record of runs in `~/.local/state/ccjin/` (on Windows,
`%LOCALAPPDATA%\ccjin`); delete those two yourself if you want them gone.

## 2. First success in five minutes

These commands work in any git repository. The output is what ccjin printed on macOS in a small Cargo
workspace: one crate, `invoice`, with three tests, one of which reads `fixtures/rates.csv`. Your ids will differ,
and times such as `ran 1 s` vary from run to run.

**Say what the checks are.**

```console
$ ccjin init --no-learn
wrote jin.toml (cargo workspace): invoice-unit
made validation/jin/
added validation/jin/** -diff merge=binary to .gitattributes
next: git add jin.toml validation/jin .gitattributes, then: ccjin checks
```

A check is a command, the code it covers and a level. This is the one it wrote:

```toml
[[check]]
id     = "invoice-unit"
run    = "cargo test --manifest-path crates/invoice/Cargo.toml --lib"
covers = "package"
level  = "unit"
```

ccjin reads only the check files git tracks, so add them, then let `ccjin checks` read them:

```console
$ git add jin.toml validation/jin .gitattributes
$ ccjin checks
invoice-unit  test  runner cargo; covers its package
next: every check file reads clean; to prove the checks: ccjin run
```

**Run, then ask again.**

```console
$ ccjin run
invoice-unit  test  proven  3 tests  ran 1 s
  receipt: validation/jin/invoice-unit/188aa71d0742c89f.json

1 check: 1 proven
next: save the receipt files under validation/jin/ with your work
$ ccjin run
invoice-unit  test  proven  3 tests  receipt 188aa71d0742c89f, macos-arm64; nothing it covers has changed; not run again

1 check: 1 proven
next: nothing to do: every selected check is proven
```

The first call ran the tests and wrote a receipt. The second started nothing: the receipt answered.

**Let `ccjin learn` check the cover.** A receipt stands until something its check covers changes, so it is only as
right as the cover. `ccjin learn` runs each check once under Jin's own tracer and names every tracked file the run
read that the cover leaves out. It writes no receipt.

```console
$ ccjin learn
jin.toml:8:10  check invoice-unit read fixtures, which its cover leaves out  add "fixtures" to also
invoice-unit  test  proven  ran 1 s
next: add "fixtures" to also
```

It exits 2: it found one. A test reads `fixtures/rates.csv`, which lies outside the package the check covers.
Without that folder in the cover, an edit to the rates leaves the receipt answering `proven` for tests that would
now fail. Add the line it names, under `covers`:

```toml
also   = ["fixtures"]
```

Ask again, then run. The check's definition changed, so it runs once more, and the new receipt replaces the first:

```console
$ ccjin learn
invoice-unit  test  proven  ran 1 s
next: nothing to add: every selected check's cover holds what its run read
$ ccjin run
invoice-unit  test  proven  3 tests  ran 2 s
  receipt: validation/jin/invoice-unit/7e6a0cfa5203a3a5.json

1 check: 1 proven
next: save the receipt files under validation/jin/ with your work
```

**Commit the proof.** The receipt is a file. Commit it with the change it proves, and any clone can answer for the
commit with no checkout and no run:

```console
$ git add jin.toml validation/jin
$ git commit -q -m "Add ccjin checks and the first receipt"
$ ccjin proven HEAD
invoice-unit  test  proven  on this code  receipt 7e6a0cfa5203a3a5  (unit; macos-arm64)
next: nothing to do: every selected check is proven
```

Plain `ccjin init`, without `--no-learn`, makes that learning run itself for every check it drafts and writes what
it finds into `also`. Where it could not watch a whole run, it leaves the check as drafted and says why in a
`note:` line. The path spells the step out because it is the one that stops a receipt answering after a file its tests read, and its cover left out, has changed: run `ccjin learn`
on every new check, and again when its tests start reading new files.

**On your repository.** `ccjin init` reads the top of the repository and never overwrites a `jin.toml`.

| The top of the repository has | `ccjin init` prints | What it wrote |
|---|---|---|
| A `Cargo.toml` | `wrote jin.toml (cargo workspace): invoice-unit` | For each package, a `<name>-unit` check for its library and binary tests and a `<name>-integration` check for its `tests/` targets, each covering the package |
| pytest configuration | `wrote jin.toml (pytest): pytest` | One check, `pytest`, that covers the whole repository |

With neither, it says what it looked for and leaves the check file to you:

```console
$ ccjin init
wrote no jin.toml: no Cargo.toml and no pytest configuration (pyproject.toml [tool.pytest.ini_options], pytest.ini, setup.cfg [tool:pytest], tox.ini [pytest] or conftest.py) at the top of the repository
made validation/jin/
added validation/jin/** -diff merge=binary to .gitattributes
next: write jin.toml by hand
```

By hand, a check is five lines. This one runs a shell script:

```toml
[[check]]
id     = "slug-cases"
kind   = "command"
run    = "sh tests/run.sh"
covers = ["bin/", "tests/"]
```

`kind = "command"` takes the command's exit code as the verdict. Leave `kind` out for `cargo test`, `swift test`,
`pytest`, `go test` or `vitest`, and ccjin reads the tool's output and names each failing test. Then the same
commands: `git add jin.toml`, `ccjin checks`, `ccjin run`.

```console
$ ccjin run
slug-cases  command  proven  not counted  ran 1 s
  receipt: validation/jin/slug-cases/d75772934f4a7459.json

1 check: 1 proven
next: save the receipt files under validation/jin/ with your work
```

With no check file at all, `ccjin run -- <command>` runs one command as a check. Its receipt stays in the local
store, so it saves the second run on this machine and proves nothing to anyone else:

```console
$ ccjin run -- sh tests/run.sh
sh tests/run.sh  command  proven  not counted  ran 1 s  (local)

1 check: 1 proven
next: nothing to do: every selected check is proven
```

**The tokens-saved line.** Off by default. Switched on, `ccjin run` opens with one more line: an estimate of the
tokens this short answer saved against the raw output of the runs behind it. `savings_line = true` in
`~/.config/ccjin/config.toml` switches it on; `CCJIN_TOKENS_SAVED=1` switches it on for one call and
`CCJIN_TOKENS_SAVED=0` off, whatever the file says. Where a codeteam harness sets `CODETEAM_SESSION`, it is on unless
one of those says off. The line is plain output and asks nothing of the reader:

```text
[ccjin] tokens saved ≈ 56 (53%) — this output ≈ 48 tok vs the raw output of 1 run(s) ≈ 104 tok (estimate)
```

The estimate is recorded on the machine whether the line is on or off. `ccjin stats` (last 7 days, or `--since`;
`--json` too) adds it up beside the time saved, ending its first line with `≈ N tokens saved (estimate)`, and says how
it is counted: characters / 4 of the raw output the answered and run checks would have shown, less ccjin's output.

## 3. When it fails

The last line of every answer is `next:`, the step to take. The exit code says which kind of answer it is. Only
exit 0 means proven.

| Exit | What it means | Its last line |
|---|---|---|
| 0 | Every selected check is proven, or flaky where flaky counts for it | `next: save the receipt files under validation/jin/ with your work` when the call wrote a receipt, else `next: nothing to do: every selected check is proven` |
| 1 | At least one check failed. Each failing test is listed with its file and line | `next: fix the 1 failing test above, then run: ccjin run invoice-unit --failed` |
| 2 | Nothing ran: a usage error, a problem in a check file, no check file, no check of that name, not a git repository, or a commit that does not resolve | The fix, for example `next: no check matches: see ccjin checks` |
| 3 | A tool the check needs is not installed | `next: install nosuchlinter` |
| 4 | The check ran no test | `next: this check ran no test: see its command` |
| 5 | The run hung or broke, or two receipts for the same code disagree | `next: the run broke: the run passed the check's limit; run again`, or `next: the receipts disagree: settle it with a new whole run: ccjin run <check> --fresh` |
| 6 | Unproven: no receipt answers for this code, or a `--failed` run passed, which does not prove the whole check | `next: ccjin run`, or `next: those tests pass; now the whole check: ccjin run invoice-unit` |
| 7 | A check is flaky, and flaky does not count for it | `next: a test passed only when run again: see ccjin show invoice-unit; fix it, or count it with --flaky-ok` |

When more than one applies, the first of 2, 1, 5, 3, 4, 7, 6, 0 wins.

**Exit 1, a failing test.** With the rate in `fixtures/rates.csv` changed from 20 to 21, `ccjin status` names the
file and runs nothing (exit 6), and the run names the test:

```console
$ ccjin status
invoice-unit  test  unproven  fixtures/rates.csv changed since receipt 7e6a0cfa5203a3a5 (proven)
next: ccjin run
$ ccjin run
invoice-unit  test  failed  3 tests, 1 failed  ran 1 s
  crates/invoice/src/lib.rs:46:9  tests::rate_reads_the_fixture
    assertion `left == right` failed
  left: Some(21)
 right: Some(20)
  receipt: validation/jin/invoice-unit/f29a03db4a5aaa83.json

1 check: 1 failed
next: fix the 1 failing test above, then run: ccjin run invoice-unit --failed
```

After the fix, `--failed` runs only the test that failed. That exits 6, because one test does not prove the check;
its last line is the whole run:

```console
$ ccjin run invoice-unit --failed
invoice-unit  test  proven  1 test  ran 1 s

1 check: 1 proven
next: those tests pass; now the whole check: ccjin run invoice-unit
```

**Exit 2, nothing ran.** The three a newcomer meets:

```console
$ ccjin run
ccjin: no jin.toml here
next: add a jin.toml, or run one command: ccjin run -- <command>
$ ccjin run invoice-units
next: no check matches: see ccjin checks
$ ccjin checks
jin.toml:23:1  unknown field `cover`  remove it, or use one of: id, run, kind, runner, covers, package, also, outside, ignore, env, tools, platforms, level, fresh, flaky_ok, limit, idle, parallel, results, broken_when, numbers
next: remove it, or use one of: id, run, kind, runner, covers, package, also, outside, ignore, env, tools, platforms, level, fresh, flaky_ok, limit, idle, parallel, results, broken_when, numbers
```

`no jin.toml here` is also the answer when you wrote a `jin.toml` and git does not track it yet: `git add jin.toml`.
A problem in a check file prints as `file:line:col  what  fix`.

**Exit 3, a missing tool.** Never a pass, and never a failure of your code:

```console
$ ccjin run lint
lint  command  not available  nosuchlinter

1 check: 1 not available
next: install nosuchlinter
```

**Flaky tests.** A check whose tests all passed in the end, but where one failed first and passed when run again,
is `flaky`, exit 7, with the test named. It is not proven unless the check sets `flaky_ok = true` or the call adds
`--flaky-ok`. A flaky receipt answers later runs like any other, so asking again starts nothing and never waits for
a lucky pass. Setting `flaky_ok` changes how the verdict counts, not what runs, so it runs nothing again.

**`ccjin learn` has its own exits.** It judges the cover, not the tests, so a run whose tests failed still exits 0
when everything it read is covered.

| Exit | What it means | Its last line |
|---|---|---|
| 0 | The whole run was seen, and it read nothing its cover leaves out | `next: nothing to add: every selected check's cover holds what its run read` |
| 2 | A check read a tracked path its cover leaves out, or no check matches | `next: add "fixtures" to also` |
| 5 | A learning run hung or broke, or its reads cannot be sorted | `next: the run broke: <reason>; run again: ccjin learn <check>` |
| 3 | Part of a run could not be watched, or a check's tool is not installed | `next: start the tool by a path outside /usr/bin, /bin, /sbin and /System, or make the learning run on Linux, then: ccjin learn slug-cases` |

The first of 2, 5, 3, 0 that applies wins. Exit 3 is `ccjin learn` refusing to call a cover complete when it did
not see the whole run. On macOS the system does not let Jin watch a program under `/usr/bin`, `/bin`, `/sbin` or
`/System`. A check that starts `/bin/sh` is one such run, and `ccjin init` then leaves the check as drafted, with a
`note:` naming the program.

```console
$ ccjin learn
slug-cases  command  proven  ran 1 s
  note: /bin/sh was not watched, so what it read was not seen: start the tool by a path outside /usr/bin, /bin, /sbin and /System, or make the learning run on Linux
next: start the tool by a path outside /usr/bin, /bin, /sbin and /System, or make the learning run on Linux, then: ccjin learn slug-cases
```

For a shell script, do what the line says and make the learning run on Linux. A `cargo test` that compiles starts
`/usr/bin/cc` to link, so when a learning run of a `cargo` check compiled and missed such a program, `ccjin learn`
and `ccjin init` make the run once more by themselves: with nothing left to build, nothing links, and the second run
is the one judged. Only if that run compiled again does the note say to make the learning run on Linux.

## 4. Why try it

**In one week, on one machine, ccjin answered 4,679 checks from a receipt: 74.8 hours of test runs that were not
repeated.** That is the 7 days to 2026-12-10 on the machine where the Code Chi agent teams build the Code Chi tools:
18,370 calls, 25,835 checks run, 4,679 answered from a receipt (15%), 269,177 s saved. It is one machine and one set
of teams, not a benchmark: the share depends on how often agents ask about code that has not changed. The time saved
is the measured wall time of the runs whose receipts answered. A check answered from the same receipt again counts
once for each session, so an agent that asks twice adds nothing to the figure.

Source: the headline line of `ccjin stats --since 7d`, run on that machine on 2026-12-10:

```text
ccjin run on this machine since 2026-12-03T23:49:39Z: 18370 calls, 25835 checks run, 4679 answered from a receipt (15% answered), 1560488 s running, 269177 s saved
```

Your own figure is one command away: use ccjin for a week, then run `ccjin stats --since 7d`. It reads a record that
stays on your machine.

**MOOT-aware mode: built.** With `moot = true` in `~/.config/ccjin/config.toml`, Jin files its flaky tests, broken
runs, reruns and receipt reuse into [MOOT](https://github.com/codedaptive/mootx01-ce).

## 5. Contributing

Jin is built with the tool it ships. From a fresh clone, with git, make and a current stable Rust toolchain:

```sh
git clone https://github.com/codedaptive/jin
cd jin
make check                    # type-check the whole workspace
make test GROUP=unit          # the unit tests
make test GROUP=integration   # the integration tests
make accept                   # the acceptance drive, on throwaway repositories
```

The first build fetches the crates `Cargo.lock` names, and `ccvcslib` from GitHub by its tag. For one crate at a
time, `make test-one DIR=crates/checks`. To build the binary, `cargo build --release --locked -p cli` gives
`target/release/ccjin`, and `./target/release/ccjin install` copies it to `~/.local/bin`.

The repository declares its own checks, one `jin.toml` at the top and one beside each crate, and commits their
receipts. So a clone can ask before it builds anything:

```sh
ccjin proven HEAD             # every check, read from the commit alone
ccjin run --level unit        # the unit checks
```

The repository declares 19 checks, six of them `unit`. `ccjin proven HEAD` reads each one's receipt from the
commit. `ccjin run` answers only from receipts that the same build of ccjin wrote, so your first
`ccjin run --level unit` runs the six unit checks once and writes six receipts. The second answers from them and
runs nothing.

To send a change: open an issue first when the change is large, keep the pull request to one thing, include its
tests, and say what it does and why. [`CONTRIBUTING.md`](CONTRIBUTING.md) lists what a change is held to.
Contributions are accepted under the MIT license in [`LICENSE`](LICENSE).

## Using it in your own work

1. **Ask first.** `ccjin status` runs no check and says what is proven on the code as it stands, and which file
   changed for the rest. `ccjin checks` lists the checks and what each covers.
2. **Run where you would have run the tests.** `ccjin run`, or `ccjin run <path>` for only the checks that cover
   what you touched. Add `--json` when a program reads the answer.
3. **Read the exit code, then the last line.** The last line is the next step in the program's own words; `next`
   carries it under `--json`.
4. **Fix the code yourself.** Jin never edits it. `ccjin run <check> --failed` runs only the tests that failed;
   then run the check whole, because a `--failed` pass does not prove it.
5. **Commit the receipts with your change.** The files under `validation/jin/` are the proof the next agent reads.
   Do not write, edit or delete them by hand.
6. **Run `ccjin learn` on every new check,** and again when its tests start reading new files. Add each `also`
   line it names.
7. **Report what you saw.** Quote the summary line and the exit code. A flaky check is reported as flaky, with the
   test it names; do not run it again hoping for a pass, since the receipt answers and nothing would run.

## Safety rules

Follow these strictly:

- **A `jin.toml` is code you run.** `ccjin run` and `ccjin learn` start the commands the check files declare, as
  the user. In a repository the user does not trust, read the check files and ask before you run them.
  `ccjin status`, `ccjin proven`, `ccjin show` and `ccjin checks` start no check; `ccjin status` only asks each
  tool for its version.
- **Do not weaken a check to get a pass.** Do not narrow `covers`, add `ignore`, set `flaky_ok`, or pass
  `--flaky-ok` or `--anywhere`, unless the user asked for that change.
- **Do not treat "could not finish" as a pass.** Say which check, which exit code and what the last line said.
- **Ask before you install.** `ccjin install` writes a skill file into the user's agent harness folders. Name the
  harnesses with `--target`, and only the ones the user agreed to.
- **Do not use `sudo`.** Nothing here needs it.
- **Do not edit shell startup files without approval,** for example to put `~/.local/bin` on `PATH`.
- **Do not claim success you did not see.**

## Troubleshooting

| What you see | What it means | What to do |
|---|---|---|
| `ccjin: command not found` | The folder the installer used is not on `PATH` | Run it by its path (`~/.local/bin/ccjin` after the curl script), and tell the user |
| `ccjin: no jin.toml here` | No check file, or one git does not track yet | `git add jin.toml`, or `ccjin init`, or `ccjin run -- <command>` |
| `wrote no jin.toml: ...` from `ccjin init` | No `Cargo.toml` and no pytest configuration at the top | Write the five-line check by hand ([part 2](#2-first-success-in-five-minutes)) |
| `next: no check matches: see ccjin checks` | The name or path you gave selects no check | `ccjin checks` lists the ids |
| `<program> was not watched` from `ccjin learn` or `ccjin init` | The tracer could not follow that program, so the cover is not confirmed | Follow its last line. For cargo on macOS, `ccjin learn` already made a second run; its note says what is left |
| `kept <path>/.local/bin/ccjin: it was not placed by ccjin install; move it away and run ccjin install again` | The curl script's link is already there | Nothing is wrong, and nothing needs moving. Use `ccjin install --no-place --target <harness>` to add only the skill |
| `ccjin: commit <id> has no jin.toml: nothing to prove` from `ccjin reproduce` | The receipt was made before its check file was committed | `ccjin reproduce <receipt> --at <commit>`, naming a commit that holds the check file and the same code |
| Every check runs once after an upgrade | `ccjin run` answers only from receipts its own build wrote | Let it run; the next call answers from the new receipts |
| A document and the program disagree | The document is stale | Trust `ccjin help` and the command's own output, and tell the user which you followed |

## Completion checklist

Before you say Jin is set up:

- `ccjin --version` ran and printed a version.
- `ccjin checks` ran in the user's repository and read clean, or you told the user there is no check file yet.
- One `ccjin run` wrote a receipt, and a second answered from it.
- `ccjin learn` exited 0, or you told the user which files it named or which program it could not watch.
- The user knows which files are new in their repository (`jin.toml`, `validation/jin/`, the `.gitattributes`
  line) and that the receipts are meant to be committed.
- You reported the last exit code and summary line as the program printed them.
- You wired no skill and changed no check without the user's agreement.

## License

Jin is MIT licensed ([`LICENSE`](LICENSE)). If the user asks whether they may use it at work, point them to that
file rather than giving legal advice.
