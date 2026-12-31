# 0228: a declared outside folder is kept as its names

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #24863 (#24867), where the spec was silent.

## What changed

- **Rule 8.4.** A declared `outside` folder is kept as the names under it, at any depth, folders and links included.
  A name added or removed is a change: a file, an empty folder, or a new link to a file already there. A file
  reached more than one way still counts once: its bytes are one input, under the name reached through the fewest
  links, then the shortest. Jin walks each declared folder once per call, and every result that carries it uses that
  walk.
- **Rule 8.5** says the same for a result that carries the folder.

## Why

- **What a reader can open is what can change a test.** A test can depend on a folder existing, or open a file
  through a new link. An untraced result carries the whole declared folder, so only the names can show such a
  change. Counting it costs a rerun, never a false green.
- **Counting once is about bytes, not names.** A file reached directly and through a link is one input, so its
  bytes are not carried twice. A new link to it is still a new name in the folder.
- **One walk per call.** A walk per result made the cost grow with the number of results times the size of the
  folder. One walk shared by every result keeps it to the size of the folder (rule 10.9).

## What it costs

Adding an empty folder or a link under a declared `outside` folder reruns the tests whose results carry it.
