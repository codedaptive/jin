# 0047: ccjin install keeps a link to itself that it did not place

- **Date:** 2026-12-10
- **Decided by:** Designer-Jin, confirming Coord-cli's picks (#8458 and #8459; #8492 and #8493) for wo-cli-143 and
  143b, at Kong's request that this decision have an ADR.

## What changed in the spec

Section 16, "Install": when the bin folder already holds a link named `ccjin`, the install record decides.

- A link the record names as ccjin's own is replaced on reinstall, as any file install placed.
- A link the record does not name that resolves to this same `ccjin` is kept. That is the curl installer's link in
  `~/.local/bin` to `~/.ccjin/bin/ccjin`. Install says it kept the link and still wires the skill.
- `ccjin uninstall` removes only what the record names, so it leaves such a link in place.

The same change writes into the spec the other picks Coord-cli's leads built to on 2026-12-10, each confirmed by
message first:

- Section 9: exit 2's next step for a selector that matches no check, for `run`, `learn` and `status` (#8458, #8459).
- Section 14: the step names `--at HEAD` only where `HEAD` holds a `jin.toml`, and never repeats the command that
  just failed (#8458, #8459); a receipt whose commit holds no check file exits 6, and 5 stays for a reproduce that
  could not be made (#8492, #8493).
- Section 16, the saving: `CCJIN_TOKENS_SAVED` decides its call both ways; `savings.jsonl` gets at most one line per
  call, only for a call with a saving; an ignored config leaves `savings_line` off and `stats` on; only an exit 2 with
  no check run or answered prints, credits and records nothing (#8442, #8443).
- Section 16, the MOOT-aware mode: `ccjin learn`'s cover-gap exit 2 files its events; events come only from checks
  that ran; a day's summary counts only lines stamped in that UTC day; only a filing that timed out pauses the mode
  (#8462, #8463).

## Why

The curl installer puts the binary in `~/.ccjin/bin` and links it into `~/.local/bin`. A user who then ran
`ccjin install` to get the agent skill met a `ccjin` in the bin folder that install had not placed. Section 16 said
only that install places a plain file there; it named no case for a link that was already there. Refusing would
leave the user without the skill, and replacing would remove something install does not own. The link already runs
this `ccjin`. Keeping it, saying so and wiring the skill gives the user what they asked for and removes
nothing they did not ask to remove. The install record already names what install placed; it is the one source for
what install may replace.

The other picks were answers to questions the leads raised while building. Each was confirmed by message and built
first; this change makes the spec say what was built.
