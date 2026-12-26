# 0255: Windows paths compare in plain form

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin. Coord-runners found core's evaluator dropping traced reads on Windows (#35011). Orc
  asked where the shared helper lives (#35012, answered #35014), and Coord-runners asked for the spec wording with
  Kong's follow-ups (#35134). Bob was away and may overturn it.

## What changed

- **Rule 8.1 gains a paragraph.** Inside or outside the repository is judged on a path's plain form. On Windows a
  verbatim path (`\\?\C:\...`, `\\?\UNC\server\share\...`) is judged and recorded as its plain form. A path with no
  plain form, such as a volume GUID path, is kept as named.
- **Section 15 gains rule 15.8, from plain-path to every zone that compares paths.** One crate gives the plain form
  and the canonical form, with a named variant that keeps missing parts, and every zone takes them from it.

## Why

- **A read was lost for the form it was named in.** The file system gives back the repository's top in verbatim
  form, while a path whose folder is gone falls back to its plain form. The two never matched, so the read was
  dropped without a word, and a test that read a changed file could be spared.
- **One home, below every caller.** procio's tracer, the runners, the rows source and the program all compare paths.
  Two copies would disagree sooner or later on whether a path is inside the repository. The rows source may not depend
  on procio, which runs programs, so the functions sit in a leaf crate that depends on nothing.
- **A path with no plain form stays as it is.** Stripping the prefix from a volume GUID path would turn it into a
  relative path, which names a different place.

## What it costs

procio, which depended on nothing, now depends on one leaf crate that itself depends on nothing. The canonical form
reads the file system, so its callers read files directly, as they did before; moving them behind a files interface
is a planned conversion under the house design rule, not part of this change.
