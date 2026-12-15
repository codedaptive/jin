# Jin design: rulings 1 (2026-12-15, after the k1 review)

These settle what the builder and the reviewer found open. They are part of the design. Bob may overturn any.

1. **Level order.** `jin.toml` lists the level words in order, lowest first (`levels = ["zut", "zit", "rit"]`).
   `--level <word>` covers that level and every level before it in the list. Ting stores a level as a word and
   knows no order.
2. **Zones are declared.** `jin.toml` names each zone and the paths it holds. Nothing is guessed from crates or
   folders. Jin reads no other tool's files to find zones.
3. **The tree, for now, has three tiers:** the repository, its zones, and each zone's units. A unit is one source
   file of a zone. More tiers can come later; nothing in the code may assume exactly three.
4. **A test belongs to the zone its file sits in,** at the level it declares. A test of a level above the zones
   belongs to the repository node.
5. **What a ZUT's result covers:** the test's own file, plus the files of its own zone that Ting says it reaches,
   plus the files of its own zone it was seen to read. A file it reaches or reads outside its zone is not covered
   and never makes it stale; Jin reports it (`<test> is declared zut but reads <path> in zone <zone>`).
6. **What a ZIT's result covers:** the same, across its whole zone.
7. **A zone's receipt:** the hash of the zone's code as git sees it (index entries, with worktree edits), and the
   fact that every test of the zone at that level and below holds. When that hash matches, nothing inside the zone
   is looked at.
8. **A test above the zones** covers its own file and, for each zone it reaches, that zone's interface when Ting
   says the reach goes through the interface. Until Ting can answer that, it covers the zone's whole code hash, and
   Jin says so each time (`Ting cannot yet say whether <test> reaches <zone> through its interface`).
9. **A run of part of a node.** Tests the change does not reach keep their stored results. The node's receipt is
   written when every one of its tests at that level holds, whether it ran now or earlier.
10. **Outside the repository.** A file outside the repository makes a result stale only when `jin.toml` declares it
    under `outside`. Tools, packages, compilers and other repositories' source never do: their own tests answer for
    them.
11. **`proven` stays,** read-only, and answers for a node at a level: step 1 of the procedure, with nothing run.
12. **`forget` clears only an error or a dispute.** It never reopens a pass or a plain failure.
13. **The batch limits stay as they are** (60 tests, 6 minutes, exit 5 to repeat).
14. **A file run with no clear result is still retried one test at a time.** That runs the same tests, not more.
15. **When Ting cannot answer** (no index, no declarations, an old Ting), Jin refuses and names the cause and the
    command that fixes it. The one exception is ruling 8.
16. **Jin names no owner.** Its output states facts; it never says who should act.
