# 0303: A listing belongs to the deepest root that holds it

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#41365, Kong on plan-no-listing-kept; #41433, corrected the same
  night). Bob may overturn it.

## What changed

- **Rule 11.6:** a listing's own root is the deepest configured root of its runner that holds the path it listed. A
  listing of a folder inside a root that is no configured root of its own, such as one zone's part of the root, is
  that root's listing. Within its root it answers only for the folder it listed. A failed one answers for any later
  listing of that root that would hold that folder, the whole root or another zone's part around it, and for no
  folder it did not list.

## Why

Rule 11.6 said both that a failed listing's root is the configured root that could not be listed, never the folder a
walk was in, and that a kept listing answers for its own root alone, never for a root nested in it or around it.
Configured roots are the only boundaries between roots: a nested configured root is its own, and a folder inside a
root that is no root is part of it. So a zone's failed listing of its part of a root belongs to that root, and a
later listing that would read that part, the whole root or a zone around it, fails the same way.

A listing answers only for what it read (rule 11.6, a listing answers only where what it read is the same). A zone's
part of a root does not read the part beside it, which the walk lists on its own. So a failed listing of one part
never makes another part unlistable, and a kept listing of one part never stands in for the part beside it, which
still gets its own line when no listing of it is kept. A first version of this record said a failed part answers for
the whole root in every case. That would have marked a part beside it as unlistable though nothing that part's
listing reads had failed.

## What it costs

Core maps each kept listing to the deepest configured root holding its path, and answers within that root only for
a listing whose folder holds the kept listing's folder. It no longer matches by path nesting across configured roots.
