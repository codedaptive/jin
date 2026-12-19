# 0030: show gives a measure's numbers, and a dispute with uncounted tests names no test

- Date: 2026-12-08
- Decided by: Designer-Jin, while the owner is away, answering cli's questions (#6726, ruled in #6727). Written into the
  spec for Kong's finding vvynnpvq#3 on cli, after the build landed in 5e3846a7.

## What changed in the spec
- **Section 6, `ccjin show`.** The facts it gives now include a `measure`'s numbers, each as `name=value unit`.
- **Section 9, `disputed`.** Where any receipt in the dispute did not count its tests (section 10), no test is
  named, and the report says the tests were not counted.

## Why
- **Show gives a receipt with the evidence for its verdict,** and a measure's evidence is its numbers (section 7's
  `numbers` part, section 15's plain `measure`). A measure's receipt shown without them would not show why it passed
  or failed.
- **A dispute names the tests that both passed and failed.** A receipt whose tests were not counted has no test
  entries (section 10), so no test is known to have passed or failed in it, and a dispute that holds one has no test
  to name. Section 10 already has the report say "not counted" on every line for that check; listing tests beside it
  would contradict that line.
