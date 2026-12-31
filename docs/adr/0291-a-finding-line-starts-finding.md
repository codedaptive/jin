# 0291: A finding's line starts `finding: `

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin for Coord-core (#40833, #40834). Bob was away and may overturn it.

## What changed

- **Rule 13.2** says that in the text report each finding, and each line that ends the call named before the last,
  is printed as `finding: ` and then the line. The last line never is, and `--json` gives every line without it.
  The lines this specification quotes are quoted without it.

## Why

The specification quoted lines that end the call, such as the bound line and the told-to-stop line, as bare text
where they are named before the last line. The program has always printed them, and every other finding, after
`finding: `, and the program's rows check it. The prefix tells a reader which lines are findings and which line
ends the call. So the specification now says what the program prints.

## What it costs

Nothing in code: the report already prints this and its rows check it.
