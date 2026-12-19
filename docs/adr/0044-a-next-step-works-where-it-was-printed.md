# 0044: A next step works where it was printed

- Date: 2026-12-10
- Decided by: Designer-Jin, while the owner is away. It answers Coord-cli (#8396) on cli-untracked-check-file, which Orc-Jin
  ordered (#8356) from the owner's newcomer-docs request, relayed by creator (#8350). Kong's check found the gap. It is on
  The owner's review list, and he may reverse it.

## What changed in the spec
- **Section 5, the next step.** A command in a reply's next step works when pasted in the folder where `ccjin` was
  run. A path in it is written as that command reads it from that folder, so for `git add` and for `ccjin` itself it
  is relative to that folder. A path the reply reports, as a receipt, a problem line or a reason names it, is still
  written from the repository's top (section 7).

## Why
- **The next step is there to be run.** Section 5 makes it the last line of every reply so that an agent or a person
  can run it as printed. Section 7 writes every path from the repository's top, and nothing said which base a
  command's path takes. So run from a subfolder, the step `git add sub/jin.toml` failed, because git reads `sub/`
  from the folder it is run in. `ccjin init`'s `git add jin.toml` has the same gap.
- **Two kinds of path, two bases.** A reported path is a fact about the repository and must read the same for every
  caller, so it stays from the top. A command's path is an instruction to one caller in one folder, so it takes the
  base the command reads. "As that command reads it" leaves room for a tool that reads its paths from the top, so
  such a step stays correct.
- **The cost.** The same step reads differently in different folders. That is the point: each copy works where it
  was printed.
