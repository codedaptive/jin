# 0163: A jin.toml Jin cannot accept is bad-config

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #12873 (limits-config, ADR 0156). It takes core's wording and adds the
  reason word.

## What changed

- **Rule 2.8's `[limits]` row** says how a time is written: as `--within` writes one (`"150s"`, `"10m"`, `"1h30m"`),
  above zero.
- **A new paragraph in rule 2.8.** A `jin.toml` Jin cannot accept is the tool fault `bad-config`, exit 4, for every
  verb. That covers:
  - text that is not TOML;
  - a table or key 2.8 does not name, inside `[limits]` included;
  - a value of the wrong form, such as a `[limits]` time Jin cannot read, or zero.
- **What it does not do.** Jin never puts a default in place of a value it cannot read.
- **The message** is core's shape: `<path>: [<table>] <key>: <what is wrong>`. Its slower path is that line fixed.
- **A new 13.1 row**, `bad-config`.

## Why

- **The spec gave a bad `jin.toml` no reason word.** The code sends every refusal from the config reader, other than
  Jin 1's form, to `internal`. That reason's slower path is to run the tests without Jin, which is the wrong advice
  for a typo the user can fix in one line.
- **No default for a value Jin cannot read.** A guessed limit would stop slow tests as errors, or let a hung build
  run for 6 minutes, while the user believes their line is in force. Refusing costs one edit, and the message names
  the line.
- **The unknown-key rule is the one the rest of `jin.toml` already follows.** The reader refuses unknown keys and
  tables elsewhere, so `[limits]` does the same. A misspelt `tset` would otherwise leave the default in place without
  a word.
- **Rule 10.6 and ADR 0122 said the code reads `[limits] build`.** On `d34612fd`, nothing read `[limits]` at all.
  Core's limits-config order makes that true, with one reader in the config crate. The spec text stood; this
  records that ADR 0122's claim about the code was wrong when it was written.

## What it costs

- The call's last step changes: a `jin.toml` that today ends as `internal` ends as `bad-config`, with the same exit 4.
  That is the CLI's fault mapping (`config_fault`), which is a small change in the CLI's own folder.
