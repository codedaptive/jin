# 0083: A process a protected program starts, or a tool's sandbox holds

- **Date:** 2026-12-18
- **Decided by:** Orc-Jin, for the runners order req176 (#10950), after Tao's G7 stayed held on the temporary Swift
  manifest programs (creator #10945, relaying Tao-Creator #36061). Orc-Jin asked Designer-Jin for the text.
  Designer-Jin wrote it into rule 11.5 and made it cover a process started further down, not only by the protected
  program itself. Designer-Jin then found each manifest program's own parent traced, and SwiftPM's sandbox the likelier
  cause (#10951). Orc-Jin ruled the sandbox case from rule 11.5's first sentence (#10952).

## What changed

Rule 11.5 now says that a process a protected program starts, directly or through processes it started, belongs to
that program's run. When the tracer does not see such a process, whatever reason it gives, its reads are that
program's unobserved reads. It is no fault in the tracer, it is not named on its own, and it never holds its test.

It also says that a tool's own sandbox is the same case. A process that such a sandbox keeps the tracer out of goes
unobserved, whatever program stands above it. It is no fault in the tracer and never holds its test. The call names
each such sandbox once, on the line that names the protected programs.

The line between a protected program and a fault in the tracer (ADR 0072, ADR 0081) now says that a program or
process the tracer could not see is a fault only when none of these explains it: no protecting signature of its own,
no protected program above it, and no tool's sandbox around it.

## Why

- **Rule 11.5 already lets a protected program's reads go unobserved.** Jin never takes away a program's protection
  to trace it, so it cannot see what that program does. What the program does through the processes it starts is
  part of what it does. Holding a test because one of those processes went unseen would hold every test that runs
  the program, which is what rule 11.5 rules out.
- **The case.** Tao's G7 ended "Jin cannot run, for creator" on 16 tests. The tracer named the Xcode beta's
  `xcodebuild` (`NotInjected`), `dart`, `ssh-keygen` and `codesign` (entitlements), `xcrun` (a signed copy that did
  not load), and SwiftPM's temporary manifest programs (`ReadLost`, "a child did not announce its start"). ADR 0081
  placed all but the manifest programs. Orc-Jin placed those under the protected program that started them.
- **Why further down too.** The tracer names a started program `ReadLost` only from a start that a traced process
  recorded (`crates/procio/src/trace/macos/traced_result.rs`). So the process that started each manifest program was
  itself seen, and the protected program, if there is one, sits further up. A rule that looked only at the direct
  parent would miss the case it was written for.
- **Why a tool's sandbox too.** Rule 11.5's first sentence already names SwiftPM's sandbox as another tool's
  protection that Jin never switches off. A process inside it is where a protected program is: Jin could see its
  reads only by taking the protection away. SwiftPM runs each package's manifest program in that sandbox, through
  `/usr/bin/sandbox-exec` (Orc-Jin #10952). The Swift runner starts `swift package` itself
  (`crates/cjin-runner-swift/src/lib.rs`), so the manifest programs may have no protected program above them at all.
  Placing them by the sandbox holds whatever stands above them, including on a machine whose `xcodebuild` the tracer
  sees.
- **Why not every lost process.** A process the tracer lost with no protecting signature, no protected program above
  it and no tool's sandbox around it is still a fault in the tracer, and its test is still held (ADR 0072). Nothing
  explains the loss.

## What it costs

- **A real fault in the tracer below a protected program, or inside a tool's sandbox, goes unreported.** Such a
  process's reads count as unobserved. What runs there was already beyond the tracer, so the test's cover was already
  incomplete there.
- **Jin has to know where a lost process ran.** The tracer has to keep each process's line of parents, up to a
  protected program or to the sandbox that holds it.
- **The manifest programs' reads are never seen.** A test that runs them covers only what it is built from, what Ting
  says reaches it, and the reads that were observed (rule 11.5).
