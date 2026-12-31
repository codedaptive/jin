# 0260: A tracked link is its target text, whether or not it reaches anything

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Orc's decision request tracked-link-reaches-nothing (#35413, edges #35407); the
  sentence added on Kong's finding that rule 4.8 did not say it (#35468, edges #35463). Bob was away and may overturn
  it.

## What changed

- **Rule 4.25 gains a paragraph.** A link git tracks is its target text, whether or not anything is where it points;
  a link that reaches nothing is neither absent nor unreadable and never stops the call. What a test reads through it
  is a read of its own.

## Why

- **Rule 4.8 takes a zone's code as git sees it,** and git keeps a link as its target text, whatever is at the other
  end. Calling a dangling link absent or unreadable would differ from the committed state at every call, so the link
  would look changed for ever.
- **Reading the link itself succeeds.** Rule 4.25's unreadable is for errors reading a path, and its absent is for a
  path the system says cannot be there; the link is there.
- **Declared outside links differ on purpose.** Rule 8.2 compares an outside file by its bytes, with no git to say
  what it is, so an outside link that reaches nothing is absent there.

## What it costs

Nothing new: a tracked link that reaches something was already its target text. One call that failed now carries on.
