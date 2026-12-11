# Contributing to Code Chi Jin

Thank you for your interest in Code Chi Jin. This document explains how to contribute.

The short version: **contributions are open.** Open an issue to report a problem or propose an idea, or open a pull
request to contribute code.

---

## Issues: tell us what you know

If you have found a bug, seen a wrong verdict, a receipt that answered when it should not have, or a test tool whose
output a runner misreads, **open an issue and tell us.** You do not need to have a fix in hand.

Good issues include: what you ran, what you expected, what `ccjin` printed, the output of `ccjin --version`, and,
for a runner problem, the test tool's raw output.

How the code moves is worth knowing when you file: development happens on the `develop` branch and lands on `main`
as each release is validated. `main` is the stable line; releases are tags on it.

---

## Build and test from a fresh clone

You need git, make and a current stable Rust toolchain. The first build fetches the crates `Cargo.lock` names, and
`ccvcslib` from GitHub by its tag.

```bash
git clone https://github.com/codedaptive/jin
cd jin
make check                    # type-check the whole workspace
make test GROUP=unit          # unit tests: 1,675 at v0.5.4
make test GROUP=integration   # integration tests
make accept                   # the acceptance drive, on throwaway repositories
```

Start with the smallest test that proves your change:

```bash
make test-one DIR=crates/checks                 # one crate's unit tests
make test-one DIR=crates/checks/src/<module>    # one module's unit tests
make test-one DIR=crates/cli/tests/<target>     # one integration test target
```

What each group runs:

| Group | What it runs |
|---|---|
| `unit` | Each crate's library tests, less its `integration` modules |
| `integration` | Each crate's `integration` modules, then every test target in its `tests/` folder except `validation` |
| `validation` | Each crate's `validation` test target, in release |

To build the binary, `cargo build --release --locked -p cli` gives `target/release/ccjin`.

### The repository proves itself with ccjin

Jin declares its own checks, one `jin.toml` at the top of the repository and one beside each crate, and commits
their receipts under `validation/jin/`. With `ccjin` installed:

```bash
ccjin proven HEAD                       # every check, read from the commit alone; runs nothing
ccjin checks                            # the checks and what each covers
ccjin run --level unit                  # the unit checks
ccjin run --level unit crates/checks    # only the unit checks that cover that crate
```

At v0.5.4, `ccjin proven HEAD` answers `proven` for all 18 checks. `ccjin run` answers only from receipts that the
same build of ccjin wrote, so your first `ccjin run --level unit` runs the six unit checks once and writes six
receipts; after that it answers from them until the code a check covers changes.

---

## Pull requests

Pull requests are open and welcome. Before you invest significant effort in a large change, open an issue first to
check the direction. Keep changes focused, include tests, and describe what the change does and why.

What a change is held to:

- One public symbol per file, with its tests in a sibling `<name>_tests.rs`; files stay small.
- A unit test is given a program's output; it does not run the program. A test that runs a real program runs it in
  a throwaway repository it made and removes. No test reaches the network.
- "Could not finish" is never a pass, and a receipt is never changed.
- Text output keeps the next step as its last line, and every fact in it is in `--json` too
  (`crates/cli/JSON.md`). Exit codes are fixed.
- A crate depends only on the crates below it: `procio`, `checks`, `receipts`, `runners`, `cli`.

Contributions are accepted under the MIT license in `LICENSE`.

---

## Reporting security issues

**Do not report security-sensitive issues in public.** See [`SECURITY.md`](SECURITY.md) for the private contact.

---

## A note on conduct

Engage in good faith, assume good faith in others, and keep discussion focused on the work. That covers it.
