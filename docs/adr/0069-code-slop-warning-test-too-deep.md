# 0069: The code slop warning for a test too deep

- **Date:** 2026-12-17
- **Decided by:** the owner, in two places:
  - his test clean-up brief for every team (2026-12-17), which says "`ccjin prove` prints 'code slop warning: test
    too deep' for every test that is too deep" and sets the target "no test deeper than 3 links";
  - Jin 2.0's draft 25 (approved 2026-12-13), which defined the warning.

  Jin's creator confirmed it for this spec in #10399, with the limits below. Designer-Jin wrote the text.

## What changed

- **Rule 13.4 is new.** A test whose depth is more than 3 links gets the warning, printed before any other feedback.
  The depth is the longest path of local library dependencies in what the test is built from: Cargo's unit graph,
  or SwiftPM's target graph. Draft 25 defined the start of that path, the nature line and the recommendation line;
  rule 13.4 takes all three from it.
- **`[feedback]` gains `programs` and `interfaces`.** Tests of a package or target listed in `programs` are
  end-to-end, so they get no finding. The recommendation names the first link on the path that is not listed in
  `interfaces`.
- **Python gets no line yet.** It gets a depth finding only once Ting can answer a test's import depth.

## Why

The waves of the test clean-up need a measure, and the owner's brief names this one. Jin 2.0.11 did not have it: it
dropped Jin 2.0's own import-depth graph (rule 14.2). Creator's limit keeps that removal in place. The depth comes
only from what the build tool says a test is built from, or from Ting, and never from Jin reading source.

## What it costs

- Python repositories, Dan among them, get no depth warning until Ting answers import depth. Their clean-up measures
  depth some other way until then.
- The limit is fixed at 3 links. Draft 25's `max_depth` key is not carried over. A repository that wants another
  limit needs a new decision.
