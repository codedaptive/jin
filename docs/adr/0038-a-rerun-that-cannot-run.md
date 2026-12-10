# 0038: A rerun that cannot run leaves the check failed, and says why

- Date: 2026-12-09
- Decided by: Designer-Jin, while Bob is away. It closes Kong's finding kzlytssp#1 and answers Coord-runners'
  question (#7952). It is on Bob's review list, and he may reverse it.

## What changed in the spec
- **Section 11, a flaky test is rerun once.** Some reruns of failing tests do not run them to an end Jin can read:
  - the rerun broke;
  - its program could not be executed;
  - it found a tool missing;
  - it hung, or was killed.

  Such a rerun lists none of the tests, so each keeps its first-run entry and the check stays `failed`. The
  receipt's reason adds one clause saying the rerun could not run. The clause gives the reason Jin read for it, or
  says the rerun did not finish.

## Why
- **The verdict was already in section 11.** "A test missing from the rerun ... keeps its first-run entry and is not
  listed as flaky", so a rerun that ran none of the tests leaves every failure standing. The new sentence names
  this case so nobody has to work it out.
- **`failed`, not `broken`.** The first run reached its end, and its failures are real (section 9: `failed` says
  something about the code). The rerun only asks whether a failure goes away when run again. A rerun that could not
  run answers nothing either way. Section 11 already leaves a test `failed` when the runner cannot narrow to its name.
- **The clause.** Without it, the receipt reads as if the one rerun had confirmed the failures. There is never a
  second rerun, so the receipt is the only place to learn that the check went unchecked. The rerun's own output
  stays in the log. ccjin's next step after a failure does not read the reason, so the clause changes no exit code
  and no next step.
