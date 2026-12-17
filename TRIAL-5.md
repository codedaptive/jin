# Trial 5 notes (cjin 0608e360, 2.0.11)
Raw outputs here: <repo>-init-N, *-undecl.*, *-plan-*.txt, *-run-*.txt, *-jin-*.toml. ms = moot-semantics, mc = moot-core.
Wrapper: cj (900 s cap), runloop.sh (--within 150s, repeat while exit 5, max 4, then once unchanged, pgrep swiftpm after each).
Clones in ~/devlop/jin-trial/clones (outside CARGO_TARGET_DIR). Load average 2-7 during the trial.

- ms: init 54.4 s, 6 zones, no merge; rerun 8.4 s identical. undeclared 9.1 s: 59 (3 zut, 47 zit, 9 rit); Ting 59.
  Default-base plan after commit: nothing, 0.5 s. Stemmer.swift edit plans: zut 0 files (0.4 s), zit 11 (0.5 s), rit 20 (0.7 s).
  zut: exit 0 1.1 s (no test), again 0.3 s. zit: exit 0 149.6 s, 76 ran (each test its own swift process: 76 runs, 123 s of
  test time; trial 4 ran 11 file runs, 73 s); again exit 0 0.4 s, 76 by receipt. No swiftpm process left.
  Split example still splits lattice-lib rust/src from rust/tests.
- mc: init 82.6 s, 16 zones, no merge; rerun 15.8 s identical. undeclared 18.4 s: 159 (58 zut, 53 zit, 48 rit), now incl.
  PassageViewsTests.swift (zut). Ting 159 declared + 11 by-path helpers. Default-base plan: nothing, 0.4 s.
  SelectionLayer.swift edit plans: zut 1 file, zit 4, rit 4 (no rit file reached), each <1 s.
  zut: exit 0 48.2 s, 3 ran; again 0.3 s, 3 by receipt.
  zit: call 1 exit 1 150.1 s, 20 ran (2 errors at 30 s limit), 4 remaining, 1 stopped by the bound; again exit 1 36.4 s,
  4 ran (1 error at 30 s); again exit 1 0.4 s, 27 answered. No swiftpm process left after any call.
  PassageViewsTests' 3 tests are left out on every run: "target's test files cannot give it a level: they declare
  different levels (zit, zut)" - though init's own line declared the file zut. PassageViews.swift edit: zut ran 3 others.
  Split example: ContextDistillLib Sources vs Tests.
  SubstrateKernel zone holds SubstrateLib/Tests/.../BitFieldTests.swift and SHA256Tests.swift (ruling 56 placement).
- dan: init 16.2 s (4 zones, dan+v2 merge advised with warning), applied exactly; rerun 13.0 s advised 12 paths; added;
  third run 13.6 s clean. Final: bin 51 files, dan 2741 (574 paths), share 14, 607 in no zone.
  undeclared 28.3 s: 940 (277 zut, 584 zit, 79 rit); Ting 940. Default-base plans after commit: zut/zit nothing 0.8 s,
  rit nothing 0.9 s. records.py: zut 10 files (~15 fns) 1.0 s; zit 90 (~468) 1.0 s; rit 93 (~530; 3 repo) 2.1 s. No crash.
- ting: Jin 1 refusal, steps followed exactly (worked). init 325.3 s, 51 zones, 2 merges (server-core+host, builder+process);
  rerun 108.9 s clean, 49 zones. Report 11,330 lines (250 test-file pairs). undeclared 477.0 s: 6916 (1807 zut, 2017 zit,
  3092 rit); extract/tests/extract named with a ccting grep command (ruling 89). My script put 32 after #![cfg]; moved.
  Default-base plan, nothing changed: zut 2.8 s, rit 3.1 s.
  is_js_whitespace.rs plans: zut 5 files 2.7 s; zit 12 3.1 s; rit 1048 (1036 repo) 5.6 s. No crash.
  zut --within 150s: exit 0 77.8 s, 32 ran; again exit 0 3.1 s, 32 by receipt.
  Edit then plan with no ccting sync: no refusal (ting and ms).
