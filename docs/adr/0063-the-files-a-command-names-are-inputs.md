# 0063: The files a check's command names are inputs of its key

- **Date:** 2026-12-11
- **Decided by:** Designer-Jin, on creator #9649 (from Orc-Ting, through Orc-Jin #9652): "count the files named on
  the command line (and the script a shell is given) as inputs, so --fresh is never needed for that". The owner's rule 16
  (2026-12-11) runs every test through Jin, so a receipt that answers must mean nothing the run reads has changed.

## What changed in the spec

- Section 4, "Rules for the file": every word of the command after the first that names an existing file or folder,
  from the folder the command runs in or as an absolute path, is covered: in the repository and not ignored, as an
  `also` entry; an ignored file or a file outside the repository, as an `outside` entry. An ignored or outside folder
  is not hashed. A word holding a name inside it, and `sh -c`'s string, name nothing. The first word, the program,
  is covered only where it is in the repository, as before.
- Section 8, "Inputs outside the repository": points at it.
- Section 20: acceptance item 45.

## Why

`ccjin run -- sh install.sh` was answered from a receipt made before `install.sh` changed. A check whose command
names a file reads that file, whatever its `covers` says, and a narrow `covers` or an ignored or outside script left
it out of the key. Taking every word that names an existing path needs no list of shells and interpreters: the
script a shell or `python` is given is the word after it, and `pytest tests/unit` covers its folder the same way. A
word that happens to name a file the command does not read costs a run when that file changes, never a wrong answer.

Outside folders are left out because a word such as `/` or a home folder could name anything; a check that reads
one says so in `outside`, as before. The program is a tool, matched by its version (section 8), so hashing
`/usr/bin/python3` would only repeat that.

Where `install.sh` was tracked, not ignored and at the top of the repository, the ad hoc check's whole-repository
cover already hashed it, so that case is a code fault to find, not this gap; the order should start from Orc-Ting's
folder and receipt.

## What it costs

A check whose command names a large ignored file hashes it on every call. Adding words to a cover changes keys, so
each such check runs once more after the build that brings this.
