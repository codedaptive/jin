# 0058: Install offers Grok Build in place of Cursor

- **Date:** 2026-12-11
- **Decided by:** the owner, through creator #9295: "drop Cursor from the harnesses the installer offers, and add Grok Build,
  desktop and CLI"; the installer "asks per harness and changes nothing without a yes". The details below are
  Designer-Jin's, while the owner is away.

## What changed in the spec

- Section 16, install: the skill is offered to Claude Code (`.claude`), Codex (`.codex`) and Grok Build (`.grok`), as
  `<folder>/skills/ccjin/SKILL.md`, named `claude`, `codex` and `grok` in `--target`. Install changes nothing for a
  harness without a yes. Cursor is not offered, `--target cursor` is refused as an unknown name, and install never
  writes `.cursor`. Uninstall still removes a skill an earlier install placed in `.cursor`, as the record names it.
- Section 20: acceptance item 15 gains the Grok and Cursor cases.

## Why

Grok Build keeps its skills in `~/.grok/skills/<name>/SKILL.md`, the same layout and front matter the other harnesses
use. On this Mac `~/.grok/skills/mootx01-memory/SKILL.md` is there today. The desktop app, `/Applications/Grok
Build.app`, runs Grok's own agent host. That host's code in the bundle
(`extensions/cursor-agent-host/dist/agent-host-daemon/dist/bin/daemon.cjs`) joins the home folder with `".grok"` and
reads `".grok","skills"`, so one skill under `~/.grok` serves the desktop app and the CLI (`~/.local/bin/grok`, grok
2.0.15). That is why Grok is one harness, not two. The bundle still carries Cursor's name, but its agent reads `~/.grok`, so
install has no reason to write `.cursor`, and creator's order says not to.

ccjin has no MCP server, so `grok mcp add` and `~/.grok/config.toml` play no part. Install writes only the skill file,
as for the other harnesses.

## What it costs

A user who wired the Cursor skill keeps it until `ccjin uninstall`; a new install does not offer Cursor again.
