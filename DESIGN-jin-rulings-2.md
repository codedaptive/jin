# Jin design: rulings 2 (2026-12-15, after the k2 review)

Part of the design, after rulings 1. Where they differ from rulings 1, these win. Bob may overturn any.

17. **A test's level comes only from its declaration** (`codechi:test <level>`, read through Ting 1.0.1, now
    installed). The `level` setting on a root in `jin.toml` is removed. `jin.toml` keeps the ordered `levels` list
    and the zones.
18. **An undeclared test file is never run.** When the change reaches one, or one is new or edited, `prove` exits 3
    and names each file with the exact line to add. Undeclared test files the change does not reach are counted in
    one line and do not stop the run.
19. **A test written inside a product file is never run.** Jin reports the file once, with the fix: move the test
    to a test file that declares its level.
20. **Selection works from the change.** The changed files of a zone are: against its receipt, the files whose hash
    differs from the hash the receipt stored for them; with no receipt, the files that differ from `--base`. The
    tests to run in a node at a level are the tests of that node and level that Ting reaches from the changed
    files, plus those whose earlier recorded reads include a changed file, plus test files that are themselves new
    or changed. Nothing else runs.
21. **No result is not a reason to run.** A test with no stored result that the change does not reach is left
    alone: the code shipped under the earlier tests, and that state is trusted. Rulings 5 and 6 describe what makes
    a stored result stale; they do not make Jin collect a covered-file list per test.
22. **Only zones the change touches are visited.** A zone with no changed file is not looked at, receipt or not.
23. **A receipt stores the hash of each file of its node,** so the next run can name what changed without a base,
    and the hashes of the declared `outside` files its tests carry. A changed declared outside file makes the
    receipt stale even when the zone's code hash matches.
24. **A receipt is only ever a pass.** An error, a dispute or a blocked child writes no receipt.
25. **A declared `outside` file is compared by its bytes,** and a declaration wins over every exclusion, lock and
    toolchain files included: the repository asked for it.
26. **A file in no zone belongs to the repository node only.** It is nobody's unit. Jin gives the count of such
    files in one line.
27. **Ting's answer and its limits.** When Ting says its index is incomplete, stale for a file it could not catch
    up, cut short or not run, Jin refuses and prints Ting's own reason and the command that fixes it. Any other
    completeness note from Ting is printed as Ting gave it and the run goes on; tests Ting marks uncertain are run.
28. **The full run** is `prove --level <word> --full --because "<reason>"`: the procedure from the repository node
    over every zone, and here a test with no stored result does run. Nothing in Jin starts it.
