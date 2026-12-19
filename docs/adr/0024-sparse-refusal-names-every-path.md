# 0024: A sparse folder's refusal names every path at once

- Date: 2026-12-08
- Decided by: the owner required the outcome on 2026-12-07, through creator: "a sparse folder reports every missing root
  file at once". Designer-Jin settled its form by message the same day, while the owner is away (answers to Coord-cli
  #6005, #6090 and #6141, and to Orc-Jin #6163). Kong's finding on the cli squash that built it asked for the spec
  line.

## What changed in the spec
- **Section 8, the sparse folder paragraph.** It now says:
  - what a check takes in: its cover as its receipts hash it (`covers`, `also`, the file `run` starts, the runner's
    pin files, less what `ignore` takes out where `also` does not name it), its check file and `validation/jin/`,
    but not its `results` file;
  - that one refusal names every path the folder leaves out, for all the selected checks, each once and sorted;
  - that a folder is named once where all of it is left out, and `validation/jin/` always on its own;
  - that one fix line covers every path where the tool takes several.

  It used to say only that a path under `covers` or `also` that is not checked out is refused.
- **Section 7, sparse folders,** names `ccjin learn` beside `ccjin run`, as section 8 did.
- **Section 9, exit 2,** names the refusal.

## Why
Tessera's parity lead found the missing root files one run at a time. Each run refused one file, the lead added it,
and the next run refused the next. Section 8 already said the run refuses "with the fix", and section 5 says every
reply ends with the step that makes the call go. A fix that leaves out a path the run still needs is not that step.

- **What is taken in.** It is the cover the receipt hashes, not only `covers` and `also`. A missing start file or
  pin file makes the run fail for the wrong reason just as a missing covered file does. A path `ignore` takes out is
  not hashed, so the run does not need it. The run writes the `results` file, so it need not be there before.
- **A folder named once.** A check with no `covers` takes in the whole repository, so a refusal that named files one
  by one would list thousands. A learning run already names a folder once where every file in it is left out
  (section 8). The refusal does the same, naming the topmost such folder.
- **`validation/jin/` on its own.** It is Jin's own folder, kept apart from every cover (sections 7 and 8). So it is
  never folded with a cover's folder beside it into their parent.
- **No cap on the list.** A cap would hide paths, and hidden paths are what the requirement removes.

## Also in this change
Section 6, `ccjin checks`: positions in `file:line:col` count from 1, and the column counts characters. This is how
`ccjin checks` has always worked; the line only says so.
