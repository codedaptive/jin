# 0181: Two readings are outside the check deadline

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #13268 (from omega-ff; Kong agreed the spec was silent). Item 1 takes core's
  pick. Item 2 does not.

## What changed

- **Rule 11.6** gains a bullet: a failed listing names the files that are gone. Jin looks through the listings it
  keeps for that root and names each test recorded as reading a file that is no longer there. The look asks only
  whether each file is there, and the check deadline never cuts it short.
- **The 10.13 row for checking stored results** now names two readings that are not part of that check: the declared
  `outside` files read as they are now, and a failed listing's look for gone files.

## Why

- **The gone-file look can decide the exit.** A gone file a test still reads is the repository's to fix, so it
  explains the failed listing. Without it the same failure reads as a tool fault. The 10.13 row says the deadline
  never changes the exit, and skipping a row there would change it. The look is small: it runs only after a listing
  has failed, over that one root's kept listings, and asks only whether each file is there.
- **The outside files are not a stored row being checked.** They are the current inputs that every check and every
  new result is compared against (rules 8.2 to 8.5). Cut short, they would leave every result that carries them
  unconfirmed, and no new result could be kept, because nothing would say what bytes it ran against. That would
  happen on every call, so a repository with a large declared folder would never keep a result. Charging the reading
  saves nothing durable. The cost of reading them is the cost of the declaration, which the repository asked for
  (rule 8.2).

## What it costs

A call with a very large declared `outside` folder spends that reading's time before the first launch, every call.
