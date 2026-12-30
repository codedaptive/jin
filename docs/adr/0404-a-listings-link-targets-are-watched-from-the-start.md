# 0404: A listing's link targets are watched from the start

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, on core's finding through Orc (#46499, core at f9952c85). Applies to 2.1.x. Bob may
  overturn it.

## What changed

- **Rule 12.2, which folders Jin takes reports for.** "Each folder a link the walk followed leads to" now names the
  walks: the call's walk and each root's listing, since rule 8.4 says every walk Jin makes of a worktree folder
  follows links. Before it starts taking reports, Jin finds each folder a link leads to from each root the call will
  list, by the listing's own rules, so the reports for it are taken from that start.
- **Rule 12.2, a link made after the start.** A link to a folder whose reports Jin is not taking, made after that
  start under a folder a listing walks, is a change to that listing, even when the listing's own build made it. The
  listing is not kept and its line names the link. The next call takes reports for that folder from its start.

## Why

A root's listing walks its folders afresh and follows links (rule 8.4), so it can reach a folder outside the top that
the call's walk never followed. Rule 12.2 took reports only for the folders the walk's links led to, so a change
behind such a link went unseen, which is what the reports exist to prevent.

Two ways were weighed. Registering a folder when a listing reaches it takes its reports only after that listing has
started, and a folder the system refuses would end the call as `cannot-watch` after runs had already finished; 12.2
takes reports before the first run or listing it judges and refuses a watch at the start. Finding the folders before
the start keeps one start and one refusal point. The one case it cannot see, a link made after the start, ends
visibly as a run not kept (exit 5), and a repeat helps, since the next call watches the folder.

The own-work excuse (rule 11.8) does not cover that link: it excuses a change Jin saw and can explain, and Jin saw
nothing of the folder behind the link.

## What it costs

A look at each listing root's links before the start, by the lister the listing already uses. A listing whose own
build makes a new link to an unwatched folder is not kept once; the next call watches that folder.
