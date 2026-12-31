# 0288: Stops, grace counts, builds and one path form

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin and Coord-runners (#39761, #39818, #39825, #39829, #39835, #39843, #39887, #39912, #39932, #39955, #39968, #40016, #40055). Bob was away and may overturn it.

## What changed

- **Rule 4.25** says "the ones below" for the reasons that make a path absent, which ADR 0287 made three.
- **Rule 8.4** says an exact `\xff` reads back, to a name that is not valid UTF-8, so the path is unreadable.
- **Rule 9.6** drops the refusal from exit 0's line, since rule 14.6 removed every refusal.
- **Rule 10.5** says a call a stop ended before the bound passed ends on its stop and names no `no-progress`.
- **Rule 10.10** counts a test run that ends in the grace only when it left a test unfinished, however it ended.
- **Rule 15.2** gives each declared path in its key form alone, and says what a build is and when it has ended.
- **Rule 15.6** says a row's runner is the one its test's id names.

## Why

Each answered a builder's question the text left open or read wrong, most of them asked more than once. Rule 15.2
still named two path forms after ADR 0279 made the key form the only one. "A build Jin ran" had no definition and
was read three ways in one afternoon. A stop and a bound together printed advice that could not help. Grace exits
were counted by how the process ended, not by whether work was left. Code read a runner's kind from its name.

## What it costs

Core drops `no-progress` after a stop and moves the grace count to where tests are judged; runners call the fresh walk
once at the end of each build process and nowhere else; store reads a row's runner from its id; cli drops the
`refusal` key in its conversion order. No code waits on this text.
