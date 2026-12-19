# 0045: The tokens-saved line is off by default, a plain string, and always recorded

- **Date:** 2026-12-10
- **Decided by:** the owner, through creator (#8428, #8430, #8432, required), passed on by Orc-Jin (#8435); the spec lines
  are Designer-Jin's.

## What changed in the spec

Section 16, "The saving", "What is credited" and "The record of runs":

- The line is off by default. `savings_line = true` in `~/.config/ccjin/config.toml` or `CCJIN_TOKENS_SAVED=1` switches
  it on; `CCJIN_TOKENS_SAVED=0` keeps it off. `CODETEAM_SESSION` set still switches it on, so codeteam's teams see no
  change.
- The line is a plain output string. The ask to the agent that followed it, and any sign-off, are gone.
- The estimate is recorded in `savings.jsonl` and `saved` is given in `--json` for every call, whatever the switch.
  Where no session is set, the working folder stands for the session in the credit ledger.
- `ccjin stats` reports the tokens saved beside the time saved, with `--since` and `--json`, labelled an estimate and
  saying how it is counted.

## Why

The owner: four blind reviewers in two rounds called the "tell the user" text a dealbreaker. His order: "Off by default";
"Remove every instruction to the agent"; the tool "always records its tokens-saved estimates on the machine, whatever
the setting"; "The on/off setting only decides whether the savings line is printed in the output; it never stops the
recording"; the report "goes in the tool's 'stats' command".
