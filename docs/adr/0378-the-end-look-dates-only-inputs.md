# 0378: The end look dates only inputs, and a missing folder is dated by the nearest one above

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#45551, answered in #45553). It is a 2.0 correctness fix, which
  the freeze allows. Bob may overturn it.

## What changed

- **Rule 12.2, the end look.** It dates only the run's inputs: paths inside the repository and under a declared
  `outside` folder or file (rule 8.1). It never dates a file, folder or absent path outside the repository that
  `jin.toml` does not declare, or any folder above one.
- **Rule 12.2, a missing folder.** When the folder that would hold a path read as absent does not exist at the end,
  the look dates the nearest folder above it that does. It never goes above the repository's top folder, above the
  declared `outside` folder the path lies under, or above the folder that holds a declared `outside` file. When no
  such folder exists, the path is absent at the end and nothing is dated for it. The trace explains the dated
  folder's move by the rule ADR 0370 set, with each absent path judged where it lies.
- **Rule 15.2, the end look bullet.** It is asked only of inputs, and of that nearest folder.

## Why

Core found nearly every real run ending as exit 5. The end look was dating reads such as
`~/.config/conda-meta/history`, which lie outside the repository and are not declared. Busy folders like that move
during almost any run. Rule 8.1 already said a change to an undeclared file outside the repository is never a change
to a run's inputs while it runs. The end look had not been held to that.

A missing holder had no answer at all. Dating nothing would miss a folder made during the run under a folder the run
can still see. Treating every move of the nearest folder as a change, as core first proposed, would bring back the
trap ADR 0370 removed: a busy folder would almost never let a run be kept. So the nearest existing folder is dated,
and the rule that explains any other folder's move explains it. The cap at the repository's top and the declared
folder keeps the look inside what rule 8.1 counts as input.

## What it costs

- A change under an undeclared outside folder goes unseen during a run. Rule 8.1 already accepts that, between runs
  and during them.
- Core's change 21a35244, which counts a removed holder as a change whenever the run's own name is in the
  grandparent, is to be checked against this rule.
