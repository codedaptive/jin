# 0041: A line that says the run broke outranks how the run ended

- Date: 2026-12-10
- Decided by: Designer-Jin, while the owner is away. It answers Kong's findings on the runners squash rzvwpuso (#2, #4,
  #5), relayed by Orc-Jin (#8262). The first part was given to Coord-runners in #8201 (on #8200); this change writes
  it into the spec. It is on the owner's review list, and he may reverse it.

## What changed in the spec
- **Section 9, the `broken` row.** A run that printed a line that says it broke is `broken`, with that line as its
  reason. Such a line is one of its runner's phrases, the check's `broken_when` or a full disk's line (section 10).
  That holds whatever the run's exit code, and also where Jin stopped it as `hung` or something else killed it. So
  the readings of a program that could not be executed (exit 126, 127, cargo's could-not-execute), `hung` and
  `not available` are made only for a run that printed no such line.
- **Section 9, the `broken` row, go.** A go lookup that section 10 reads as the code's is not such a line, though it
  can hold one of go's phrases (`cannot find module providing package`). Those are section 10's two answers that are
  the code's: a module the source says is not there, and an import the repository's own `-mod=readonly` or
  `-mod=vendor` forbids go to look up. A run that printed one is read by how it ended,
  as any run that printed none.
- **Section 9, the `hung` and `not available` rows.** Each points to the `broken` row's exception.
- **Section 7, a run that never finished,** and **section 11, the limit.** A run Jin stopped is `hung`, or `broken`
  where it printed such a line.

## Why
- **The spec said it in two places, and the table did not.** Section 20, item 8: "A run that prints a broken phrase
  is `broken`, exit 5". Section 10 makes a run that prints a full disk's line `broken` "whatever its kind and its
  exit code". Section 9's rows read exit 126 and 127 with no exception, so the two disagreed.
- **The line names the cause; how the run ended names only a symptom.** A full disk can stop a program from being
  executed, and it can leave a run waiting with no output until Jin stops it. "Exit 126" or "no output and almost no
  CPU" sends the reader after the wrong fix. The line names the fix: free the disk, run again.
- **No answer changes.** `broken`, `hung` and `not available` never answer a later run. Between `broken` and `hung`
  only the reason changes, and both exit 5.
- **A go lookup that is the code's is not a broken line.** Section 10 reads it as the code failing, and `failed`
  answers later runs. A run that exited 126 or 127 did not run its check to its end (section 9, `failed`: "The check
  ran to its end and failed"), and a missing tool is `not available` with its own exit code (the team's product
  rules: a missing tool is "could not finish", with its own exit code). If the go line won there, a run that could not finish
  would leave a `failed` receipt answering for the code. Read by how it ended, it costs one more run: once the
  program is there, go's lookup fails again and the run is `failed` then. A cargo run whose tests failed and that
  exited 126 is read the same way, by its exit.

## The cost
- A machine that lacks a tool, and whose run also prints a broken line, writes a `broken` receipt where it would
  have written nothing (section 7). A full disk alone already does that (section 20, item 8). The fix comes first:
  free the disk, run again, and only then does Jin say what to install.
- A test whose own output prints a broken line before it hangs reads `broken` with that line, not `hung`. Section 10
  already accepts that cost for a test that prints a full disk's line (ADR 0040).

## Added later the same day: a log that cannot be read
- **Decided by:** Designer-Jin, while the owner is away, on Coord-runners' question from runners-req130 (#8299). It is on
  The owner's review list with the rest of this ADR.
- **What changed.** Section 9's `broken` row now lists a run's log that could not be read, however the run ended:
  a run Jin stopped as `hung` or over its limit, and one something else killed, are `broken` then too, with the
  read error as the reason. The `hung` row, section 7's run that never finished and section 11's limit say so.
- **Why.** The rule above reads `hung` only for a run that printed no line saying it broke. With no log to read, Jin
  cannot tell, so it cannot make that reading. The same holds for an exited run, whose reading needs its log too, so
  the row names the log beside "results that could not be read", and one rule holds for exited and stopped runs
  alike. No answer changes: both
  verdicts exit 5 and neither answers a later run.

## Also in this change
- **Section 6, the `ccjin show` row** now names what show prints of the cover beside `covers`: `also`, the file `run`
  starts and the runner's pin files. Orc-Jin ordered it from section 8's cover (#8198, creator #8197). The row now
  says it, on Kong's finding nkwzxztr #1. Decided by Designer-Jin, while the owner is away (#8262).
