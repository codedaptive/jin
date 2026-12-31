# 0232: a stop never ends what Ting runs on its own

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Orc-Jin #25333 (#25340) once the Ting team confirmed how its server lives
  (creator #25379).

## What changed

- **Rule 10.10** gains a bullet. A process a call to Ting detaches to run on its own, out of the call's own process
  tree, is Ting's. Jin never ends it, on a stop as when the call ends on its own, and never names it as left running.
  What is still in the call's own tree at the stop is ended, as before.

## Why

- **It is Ting's shared server.** A full `ccting index` starts a detached `ccting serve --mcp`. Ting 1.1.8 keeps one
  such server for each state folder, shared by every Ting client, and the server ends itself after 24 hours idle. It
  is not a leak.
- **Ending it would harm others.** Other Ting clients may be using that server, so ending it could break their work
  and Ting's own state. No later call could undo that.
- **It changes no answer.** A call to Ting is not traced, and after a stop Jin acts on no answer a Ting call gave. A
  server left running changes no result, receipt or exit.
- **Rule 10.12 already leaves it** when a Ting call ends on its own. A stop now does the same, so the two rules agree.

## What it costs

After a stop, a Ting server Jin's call started may keep running until Ting's idle limit ends it. A test of a stop
tells it apart by its own session, or by its parent being the system's first process. The test names it and does not
count it as left running.
