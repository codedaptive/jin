# 0186: A build-folder file that no unit made

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13344 (92dcd58a, #13218; `artifacts.rs:107`, Tao's
  `libserde_derive` library). Q1 takes neither of the options as asked. Q2 takes runners' pick and adds to it.

## What changed

- **Rule 11.8** gains a paragraph on a file under the build folder that no unit of the build made.
  - A build step reading it: no input. It is never named and never refused, and the build, its results and its
    listing are kept.
  - A test reading it while it runs: the result is kept and the file is named once. It covers what rule 11.5's
    program whose inputs nothing tells covers.

## Why

- **Q1 is neither a trace gap nor an input.** The trace saw the read, so nothing is missing from the trace. The file
  is not an input of this build either. Cargo reports every unit of a build, the ones it found already built included
  (the code reads `fresh` from those reports), and every file one of them made is attributed. A file no unit made was
  left by an earlier build. rustc's crate search reads every candidate in the dependencies folder and passes over the
  ones whose hash does not match, so a leftover library is read and not used. The one rustc links is the one Cargo
  reports, and that is attributed. Treating the leftover as a gap would make Tao's listing serve only its own call,
  every call, for a file the build never used.
- **Q2 is a real use.** A test that opens or runs such a file at run time used it, and nothing says what it was built
  from. Refusing the run is wrong, because a gap is never a refusal (rule 11.5). Keeping the result with only what was
  seen is wrong too, because the file's real inputs would never make it stale. Rule 11.5 already has the answer for
  unknown inputs: keep the result and let it cover every tracked file until a build Jin sees makes the file.

## What it costs

- Q1: nothing. Fewer listings are made afresh.
- Q2: such a result goes stale on any change until the file is rebuilt where Jin sees it.
