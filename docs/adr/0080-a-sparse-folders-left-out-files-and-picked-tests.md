# 0080: A sparse folder's left-out files, and picked tests it does not hold

- **Date:** 2026-12-18
- **Decided by:** Orc-Jin first, for the hotfix (core order sparse-left-out-picks, #10775). Jin's creator then set the
  rule for picked tests, after the owner's model of 2026-12-15 (creator #10790, Dan2x #357), and Orc-Jin asked for the text
  (#10792). Designer-Jin added a pending count that names no file, rule 6.8, and the receipt that never answers for a
  test it left out. Designer-Jin proposed the run that read a path the folder does not hold, and Orc-Jin took it
  (#10794, #10795).
- **Amended twice the same day,** before any of it reached develop:
  - First a picked test whose file the folder leaves out was refused: in a full run too, naming every file, so the
    caller could widen the folder (creator #10781 and #10782).
  - Then Jin's creator replaced the refusal: such a test is left out and named, and the receipt is partial
    (creator #10790).
- **Made plain the same day, after it reached develop** (creator #10916, Dan2x #386, Orc-Jin #10919): a read that
  fails counts. In Dan2x's sparse folder, `tests/program/test_land_history.py:33` reads `bin/codeteam-land`, which the
  folder leaves out. The failed open was not recorded as a read, so the test was run, failed, and its failure was
  stored for the code. Jin's creator ruled that rule 4.9 already meant such a read, and 4.9 now says so: a read is any
  of three (opening a file, a stat, listing a folder), and each counts whether it succeeded or failed. The runners
  lane found the two checks matched different kinds: launch matched all three, the known-inputs check before launch
  matched the file and the stat but not the listing (Coord-runners #10936, Orc-Jin #10950). The rule names all three
  for both. A folder is left out when it holds files git tracks and every one of them is left out; a folder that
  holds none is never left out, like any path git does not track (core #10958). Any of the three kinds counts on any
  left-out path: trying to list a left-out file is a read of it, since in the full folder that call meets a file and
  in the sparse folder nothing, and a program can act on the difference. One test for all three kinds, against
  left-out files and folders alike, is also simpler than one for each kind. Rule 11.8's absent path stays no input.
  - **The cost:** a listing of a folder the sparse folder holds only in part is not covered. It succeeds and reads
    no left-out path, so a test that lists such a folder runs and its result is stored, though it saw fewer names
    than the code holds.

## What changed

Rule 4.9 said only that a file a sparse checkout leaves out is its git index entry, unchanged, and never missing. It
now says four things more.

- **Ting calling such a file stale changes nothing.** When Ting names a left-out file as stale or pending, Jin does
  not refuse, and does not tell the caller to catch Ting up. Rule 7.8 says the same where it lists Ting's reasons to
  refuse.
  - A count of pending files that does not name them still counts.
- **A picked test whose inputs the folder does not hold is left out.** Its known inputs are its own file and the
  reads its stored result recorded. When the folder leaves one of them out, the test is neither run nor refused.
  - `prove` and `--plan` name each such test once, in text and `--json`, and say that this folder does not hold its
    inputs.
  - It counts as a test with no result. The receipt is partial (rule 4.6, which now names this case), and the test is
    not an error under rule 5.9.
  - The tests the folder holds run, and the exit follows their outcomes. A full run does the same.
  - It is never dropped as gone under rule 6.8.
- **A run that read a path the folder does not hold gives no result.** When Jin saw a run read a left-out path, no
  result from it is stored for any test it ran, failure or pass. Each of those tests is left out in the same way, named
  with the path it read. A run Jin does not trace is not covered.
- **A receipt never answers for a test it left out this way.** Wherever the same code is proved again, the test is
  picked again, though the receipt's hash matches. Rule 4.8 names this as its one exception.

The feedback table names the left-out tests. The refusal table has no row for them. Its Ting row says "stale for a
file the folder holds".

## Why

- **The stale count was real.** In Dan2x's sparse orc folder, a join was refused with "stale: 1021 files pending in
  Ting's index; still behind after asking Ting to catch up (ccting sync) for up to 30 s" (creator #10691, relaying
  Designer-Dan2x #287). The 1021 were files the sparse cut does not hold. No catch-up can bring them onto disk.
- **Rule 4.9 already answers what changed.** A left-out file is its index entry, unchanged. Whether Ting's copy of it
  matches the disk says nothing about the change Jin is asked to prove: the folder has no copy on disk. Ting's own spec
  (its rule 3) has a sparse folder answer for the paths it does not hold from its base, or leave them out, so neither
  should be pending. Jin no longer depends on that being right.
- **A count names no file.** Ting's freshness check (`ccting checkpoint`) gives a count of pending files, not their
  paths (`crates/cjin-ting-cli/src/catch_up.rs`). Jin cannot tell whether such a count is made of left-out files, and
  when it cannot decide, it refuses (rule 1.6).
  - Only an answer that names its stale files (Ting's `staleFiles`) can be read file by file.
  - The Dan2x refusal came from such a count. What clears it is Ting no longer counting left-out files, which is
    Ting's fix (Orc-Jin #10691), not this rule.
- **A test run without its inputs proves nothing.** A test that read `bin/codeteam-land`, which the folder did not
  hold, failed when it was run there (creator #10790). That failure was about the folder, not the code.
- **Why left out, not refused.** A sparse request folder proves what it holds. The tests it cannot hold run where
  their inputs are: in the zone's folder at its next proof, or at landing. A refusal stopped the proof of everything
  the folder does hold, and asked the caller to widen a folder made narrow on purpose.
- **Why the receipt must not answer for them.** Folders of one repository share one database (rule 12.1). The
  sparse folder's partial receipt and the zone folder's next proof meet the same code, so the hashes match. Until
  now a partial receipt that holds is trusted at a matching hash for every proof but a full run
  (`crates/cjin-procedure/src/prove.rs`, `decide`). Without this line, the zone folder would trust the sparse folder's
  receipt, and the tests it left out would never run where their inputs are.
- **Why a run that read a missing path stores nothing.** Known inputs are checked before launch, but a test with no
  stored result has no recorded reads yet. When it reads a path the folder leaves out, its outcome is about the
  folder, as the `bin/codeteam-land` failure was. Stored, such a failure would be for this code: rule 4.18 never runs
  the same code and the same failure again, rule 12.1 shares it with every folder of the repository, and `forget`
  does not clear a plain failure (rule 9.27). So it would fail the zone folder's proof too, until the code changed.
  Stored as nothing, the test runs fresh where the path is.
  - A pass is treated the same way. A test that passes because a file is not there has proven nothing about the code
    that holds it.
  - Reads are seen per process, and a file's tests run in one process (rule 10.4). So the run's every test is left
    out, not only the one that read the path. They run again where the path is, and a wrong result is never stored.
- **Never dropped under rule 6.8.** Rule 6.8 drops a picked id that no listing names when its file is there and did
  not change. A left-out file is there and unchanged by rule 4.9, but a runner lists nothing from a file that is not
  on disk. Dropped, a test the folder simply does not hold would count as removed, and the receipt could call itself
  complete.

## What it costs

- **A proof in a sparse folder can leave much unproven.** Every test whose inputs it does not hold waits for a folder
  that holds them. The output names each one.
- **A run can be spent for nothing.** A test with no recorded reads, which reads a path the folder leaves out, still
  runs there before Jin knows. Nothing is stored from that run, so the next proof in such a folder runs it again.
- **The siblings of such a test lose their results too.** Every test of the run is left out, and runs again where
  the path is.
- **An untraced run is not covered.** Jin sees none of its reads (rule 11.5), so a test that ran untraced in a folder
  missing one of its inputs is stored as it ended.
- **A Ting that counts left-out files as pending still stops a sparse folder,** at the catch-up step, until Ting stops
  counting them.
