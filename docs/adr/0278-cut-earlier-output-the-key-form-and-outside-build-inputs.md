# 0278: An earlier row's cut output, the key form of a path, and outside build inputs

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin (#38241) and Coord-core (#38249, #38252). Bob was away and may overturn it.

## What changed

- **Rule 4.23** no longer says an earlier Jin's kept output is kept whole: such a row is judged from its kept output
  by the test's own name, and one whose output carries the cut marker stays an error, as rule 12.5 already says.
- **Rule 15.8** names a third form, the key form: every part but the last resolved, missing parts and the last part
  kept as given, in plain form. Every read and declared entry is keyed in it.
- **Rule 6.4** picks a fourth kind of test: one whose recorded build inputs include a changed declared `outside`
  file.

## Why

The store keeps an output over 65,536 characters cut (rule 12.5), and 12.5 already reads a cut error as an error;
4.23's "kept whole" said otherwise. Core keyed reads and declared entries with its own path function, a second
path form beside plain-path's that kept no verbatim prefix rule; 15.8 says every zone takes path forms from one crate.
A changed declared `outside` file a test is built from makes its result stale (rule 8.5), but Ting cannot reach it
and 6.4 picked only by reads, so nothing would ever run that test again.

## What it costs

The store's read judge already drops cut texts. Runners add the key form to plain-path; core's own key function is
removed and calls it.
