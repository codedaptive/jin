# 0076: Reads of a dependency's build output are attributed; a changed file no runner covers is refused

- **Date:** 2026-12-17
- **Decided by:** Jin's creator, with the owner's go, as a hotfix (creator #10542, from Dan-Creator). Written into the spec
  by Designer-Jin at Orc-Jin's request (#10545). Both faults stopped landings in moot, Tao and Ting.

## What changed

- **Rule 11.8 (new): a read in Cargo's build folder is attributed to the unit that made the file.** The reader takes
  in that unit's inputs.
  - This now holds for another package's build-script output folder (`OUT_DIR`), which a dependent learns through
    `DEP_*` links. A read under a path package's output folder is attributed to that package's build script.
  - A read under the output folder of a package from a registry or a git source is dropped. That package's source
    and its build output are pinned by the lock file (rule 8.1). This was added after runners built the rule
    (Orc-Jin #10553, runners #10552, req173).
  - Neither kind of read is ever an unattributed read, and neither is refused.
  - A path package may have more than one build-script unit in one build. When Cargo does not say which unit made the
    folder, the read is attributed to all of them and takes in all their inputs. This was added after Kong's review of
    req173 (Orc-Jin #10558, runners #10556).
  - Rule 4.13 points to it.
- **Rule 11.9 (new): a changed Rust, Python or Swift file that no runner covers makes `prove` and `--plan` refuse**
  (exit 3). The refusal names the files, says no runner lists tests for them, and gives the fix.
  - A runner covers the files under its roots. A pytest runner also covers every Python file. Any runner covers the
    files from which Ting reaches a test it lists, and the files its tests' stored results were built from or read.
  - Rule 5.8 now says a level never holds with no tests while such a file is in it.
  - The refusal is added to section 13's table.

## Why

- **The build tracer refused a correct build.** Moot's G7 failed with `.../build/sqlcipher/<hash>/out/
  build_script_build reads target files Cargo did not attribute`. SQLCipher's build script reads the OpenSSL headers
  that `openssl-sys`'s build script installed under its own `OUT_DIR`, and Cargo hands that path to dependents
  through `DEP_OPENSSL_INCLUDE`.
  - The tracer accepted reads under a unit's own package's output folder only
    (`crates/cjin-runner-cargo/src/build_files.rs:89-101`).
  - A file that a path package's build script made is the same as any file a compiled unit made. Its producer is
    known, so the reader is built from that producer's inputs.
  - `openssl-sys` itself comes from a registry. Jin traces no unit of a package outside the repository, so there are
    no inputs to take in. Its output changes only when the lock file changes its source, and rule 8.1 already says
    such a package never makes a result stale. So the read is dropped, as a read of the package's source is.
- **When the producer cannot be told, the read is attributed to every unit that may have made the folder.** Cargo's
  `build-script-executed` message does not name the unit that ran, and the script's binary does not sit beside its
  output folder. Jin had three choices:
  - Pick one unit. That can leave out a real input, so a stale result could answer. That is the one thing Jin must
    never do.
  - Refuse. That would stop a build Cargo runs, and rule 11.8 says never refused.
  - Take in the inputs of every build-script unit of that package. That can only make a result stale sooner, and the
    units share their package's build script, so the cost is small.

  The spec already takes the wider cover where Jin cannot split what it saw (rules 4.12 and 4.22). Rule 1.6 is not
  against it: rule 1.6 is about which tests run, and this is about what a result covers.
- **A pass with no tests was a false pass.** Moot's Swift requests got green receipts with 0 tests (Orc-Moot #78547),
  because moot's `jin.toml` declared no Swift runner.
  - With no runner, no Swift file is a test file (rule 3.3). The zone then looked like a level with no tests, and
    rule 5.8 let it hold.
  - Rule 11.6 already says that tests which cannot be listed are unknown, never absent. A file no runner covers is the
    same case before any listing: Jin cannot know its tests, so it refuses (rule 1.6).

## How "covers" was read

The order said "a changed file that no runner covers". The spec had no such term, so Designer-Jin defined it narrowly
enough that only the fault is refused:

- **By root, not by test.** A runner covers what it can list tests for or build.
  - Cargo and Swift roots are packages or workspaces, so the files under them count.
  - pytest's roots say only where tests are collected, and pytest imports code from anywhere, so a pytest runner covers
    every Python file.
  - Files outside every root still count when a listed test reaches them through Ting, was built from them, or read
    them. This covers a path dependency that is not itself a root.
- **Untested code is not refused.** A changed file under a runner's root that no test reaches still holds as before
  (rules 5.8 and 6.7). Refusing that would turn Jin into a coverage gate, which the order did not ask for.
- **Only Rust, Python and Swift files.** Those are the languages Jin's runners test (rule 11.1). Documents, data files,
  shell scripts and other languages are never refused by this rule. Without that limit every README and shell hook
  outside a root would be refused.
- **Decided before anything is built.** Jin uses the roots, Ting's reach and the stored results, so `--plan` and
  `prove` give the same answer (rule 9.4).

## What it costs

- **Receipts already written stand.** Moot's 0-test receipts match their code and keep answering until that code
  changes (rule 5.1). Once a runner covers those files, `prove --full --zone <zone>` (rule 5.6) runs their tests.
- **Some changes now refuse that used to pass.** A new Rust file in a crate under no root that no test reaches yet is
  refused until its crate is a root or a test reaches it. In Jin's own `jin.toml` on develop, several crates are not
  roots.
- **Other languages still pass with no tests.** A changed file in a language Jin has no runner for (TypeScript, a
  shell script) holds with no tests, as before.
