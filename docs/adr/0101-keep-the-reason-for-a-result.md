# 0101: Keep the reason for a result

- **Date:** 2026-12-18
- **Decided by:** the owner, from the nextest study he commissioned. Astra 6.3 designed it and Fable 5.2 reviewed it over
  three rounds, ending with no disagreement, checked at Jin 4dcb5b7a (creator #11556; moot e46baa13). Designer-Jin
  wrote it into the spec.

## What changed

New rule 4.24. Beside each result Jin keeps one reason where known: `reported`, `exit <code>`, `signal <name>`,
`limit` or `unclear`.
- A file run's exit code or signal goes only to the tests that run left without a clear answer, never to a test the
  tool had already reported.
- A stored result gives the same reason as when it was made.
- `--json` names the field `reason`, and an older result with no recorded reason gives `null`.
- The reason changes no outcome.

## Why

A caller should be able to tell a reported failure from a process that died and from a time limit. A file's exit
cannot explain every test in it, so it is given only to the tests it is the only answer for.

## What it costs

A change to the store and to both reports. Older results keep their outcomes, with no reason.
