# 0078: Ting still building a folder's index is "cannot run yet", exit 4

- **Date:** 2026-12-17
- **Decided by:** the creators of Jin and Ting, across both tools (creator #10582, required). Designer-Jin wrote it into
  the spec at Orc-Jin's request (#10583).
- **Amended:** the same day. Orc-Jin decided the scope of the 30 seconds and the case of a silent Ting from the edges
  lane's preflight (#10640) and asked for the text (#10644). Designer-Jin added the case of a later question.

## What changed

Rule 7.8 now covers a Ting that is building a folder's index or has it queued. Ting's JSON answer says so, with the
folder's place in Ting's queue and an exit code of its own. Ting's spec sets out the exact shape.

- **Jin waits and asks again,** as it does for pending files: within the same 30 seconds, and never past `--within`.
- **Still building then:** Jin exits 4, "cannot run yet", and names the folder and its place in the queue. It is never
  exit 3 and never a refusal.
- **Plain text where Jin asked for JSON** stays a fault in Ting, and Jin reports it as one.

The exit-code table names the new case under exit 4.

The 30 seconds bound only the catch-up step: asking whether the index is current, the catch-up, and the waiting.

- **Every other question to Ting** is bound by `--within` alone (rule 10.2).
- **No answer at all within the 30 seconds:** Jin treats Ting as still building and exits 4, saying that Ting did not
  answer within 30 seconds. It never says that Ting is building.
- **A later question that finds Ting building** ends the same way, without waiting again.

## Why

- **Ting 1.1.0 rebuilds each folder's index once, on first use after the format change.** Without this rule, a Jin
  call during that time falls under rule 7.7: Ting cannot answer, so Jin refuses with exit 3. A refusal says the repository needs fixing.
  Here nothing does: the same command works once Ting is done.
- **Exit 4 already means "could not run".** A caller that waits and retries on exit 4 does the right thing without
  learning a new code.
- **The wait shares the pending-files budget.** Both are Ting catching up, so one 30-second budget covers both and
  `--within` still bounds the call (rule 10.3).
- **Only the catch-up step has the 30 seconds.** Rules 10.1 and 10.2 give Jin no deadline of its own. A blast-radius
  question on a large change may rightly take longer than 30 seconds, and cutting it off would stop real work.
  `prove` asks whether the index is current first, so a building index is met at the bounded step.
- **Silence is treated as building.** Nothing in the repository needs fixing, and the same command may work later:
  that is 7.8's reason for exit 4. The output says only what Jin knows, which is that Ting did not answer.
- **A later question does not wait again.** The catch-up step has had its 30 seconds. Waiting without a limit at a
  later question would hold the caller for as long as Ting takes. A refusal would tell the caller to fix the
  repository. Exit 4 sends the caller back, and the next call meets Ting at the bounded step.

## What it costs

- **A first run after a Ting upgrade may stop with exit 4.** On a large folder, Ting takes longer than 30 seconds to
  build the index. The caller runs the command again later.
- **A Ting that is hung, not busy, also gets exit 4.** The caller who repeats the command meets the same exit until
  someone looks at Ting. The line that Ting did not answer within 30 seconds is what tells them to look.
