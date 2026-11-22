# Tensile rulings

Bob's rulings for Tensile, newest last. Decisions made without Bob are MOOT facts, not lines here.

- 2026-11-20: the proving tool is Tensile; a team of its own, team-tensile, on codeteam-jj (creator #7261). Defaults
  taken at the start: command `tn`; Tensile carries its own procio; zone-tool hands its records to tn only after tn's
  Done.
- 2026-11-20: a sealed run (`tn run --sealed`) writes out every file git sees in the folder, saved and unsaved, so a
  narrow cover keeps its build files; the hash covers only the cover. Spec s8 amended to match (Orc-Tensile #143;
  Bob in chat with Designer-Tensile).
- 2026-11-21 (Bob, in chat with Designer-Tensile: "go on the picks and all of your recommendations"):
  1. codeteam-jj's Stage 5 may start on milestone 1's accept (17 items green at integration 25e42115); it does not
     wait for all 24.
  2. A `measure` check's `numbers` and their limits are a row of the check file (s4) and part of the check's
     definition (s8): loosening a limit makes the check run again (#451).
  3. A receipt records the names of its skipped tests (s7), so a dispute names exactly the tests that both passed
     and failed (#535).
  4. Scrubbing takes out values of 8+ characters, and the values of USER, LOGNAME and HOME whatever their length
     (s7, #89).
  5. A loop inside one test is one entry; `tn show --tests` and the docs say so once, in general (s10, #121).
  6. A sealed run copies clean nested repositories, refuses one with uncommitted changes, and records an absent or
     empty declared submodule at its pin (s8, #243).
  7. `tn show <check>` shows the receipt answering for the check's code now, in milestone 2; `tn show` exits with the
     shown receipt's verdict code, 2 for no such receipt, 0 with a next step when `--log` finds no local log
     (s6, #395).
