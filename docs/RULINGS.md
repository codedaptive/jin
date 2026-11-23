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
- 2026-11-22 (Bob, #1007, sent by his chat session; his word stands where he says otherwise): the second
  next-review list, all seven. Spec amended to match.
  1. s8's definition names `also` and the file the command starts (`starts`) beside `numbers` (#642).
  2. s9: a run of only expected failures is `no tests` (S-92).
  3. s6: `tn status` and `tn proven` start no check; `--here` asks each tool its version (#756).
  4. s14: a claim with no unit takes the unit the check printed; one that writes a unit is compared with it (S-95).
  5. Swift: native build system only in the first build, a listed gap; output the runner cannot read is `broken`
     with the reason and the fix (`--build-system native`), never `proven` or `no tests` (#714).
  6. Disputes are only between receipts of the same platform. Across platforms each platform's newest receipt
     stands, and a `failed` one on any platform that counts makes the check `failed`, naming the platform, never
     `proven`. S-86 is reversed. s4, s8, s9, s12 changed; item 19 stands (#876).
  7. Launchers are supported after Milestone 2: yarn and bun; poetry, pipenv, pdm, hatch and rye, each checked
     against the real tool once installed (creator asked for the installs). `py` waits for a Windows target. An
     unknown launcher runs the check whole and says it could not narrow (s10, #798).
- 2026-11-22 (Bob, #1025, T-swift-build; replaces item 5 of #1007, whose premise was wrong): the swift runner reads
  `swift test` output from either build system (Swift Build is the default on Swift 6.4.2; native is deprecated). A
  run that exits 0 with none of the lines the reader knows is `broken`, never `no tests` or `proven`, and its reason
  says what was not recognised. The native-only gap and the `--build-system native` fix are out of s10.
- 2026-11-23 (Bob, via creator #1615, on questions-for-bob-2026-11-23.md: "I agree with the list"). All thirteen, as
  the designer recommended. Spec amended to match.
  1. Milestone 4 order: `--reach` first, then drive, measure, model; done when each is accepted with its own cases.
  2. The launchers (#1007 item 7) are milestone 5.
  3. `tn show <check>` exits 6 when a platform the check names is still owed a proof; a receipt named by its id
     keeps its verdict code (s6).
  4. `tn reproduce <receipt> --at <commit>` reproduces at a commit whose covered code is what ran (s14).
  5. `covers` takes globs (s4).
  6. Write-back restores a stored `--reach` receipt for the same base and code (s7).
  7. The repository goes public later, on Bob's word.
  8. s9's exit-6 next step names the owed platforms; `tn show` on a dispute with nothing answering gives 5 (s6, s9).
  9. s20 item 8: an earlier pass does not answer "on the same code" (S-115).
  10. `tn init`'s exit codes: 0 written, kept or no shape; 2 id clash, unresolvable build file, not a repository;
      5 disk failure (s9).
  11. s7's merge line: keep the newer, or call a dispute, only on the same platform.
  12. s7: a declared tool whose version cannot be read is recorded as `(unreadable)`.
  13. tn's `--json` members are listed in a cli zone doc, not the spec.
- 2026-11-23 (Bob, via creator #1620, on signing): set up minisign, and store the key in a platform-independent way:
  "this is a rust program that has to work on PCs and Linux as well as Mac." The Keychain design is out. tn signs as
  well as verifies, in pure Rust, with no OS key store required. The secret key is kept password-encrypted in the
  user's config folder, and its password comes from the landing service's environment or a terminal prompt (s6, s7
  guard 4; the designer's mechanics are in D-signing-tn.md).
