# WAR-0106: `tests-for` asks nothing and runs nothing
- **Date:** 2026-12-18. **Was:** ADR 0106. **Decided by:** Designer-Jin, on Coord-cli's two questions (#11570).

## What it works around, and why
`tests-for` names the tests for a file.
Rule 9.26 says it asks Ting nothing and starts no program but git.
A test's file comes from what is stored.
The rule says: "A test whose file is not stored is left out and counted once."
So the list can be shorter than what `prove` would place.

## What could go wrong while it stays in
The ADR's own cost: "`tests-for` can miss tests that `prove` would place, until a `prove` stores their files. The count says how many."
Kong's reading of rule 9.26: "`tests-for` gives a short list with exit 0. Advisory tool, but the wrong answer is concrete."
The user, or a script, takes the list as every test for the file and runs only those.
The exit is 0, so only the count line says the list is short.
WAR 0164 and WAR 0179 loosen the same answer further.

## The proper fix, and its owner
Store a target-wide placement when a listing is made, so `tests-for` can name every test.
Or answer "not known until a prove has listed".
Owner: cli, with runners for storing a target-wide placement at listing.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin/src/verbs/tests_for.rs`: a test with no stored place is passed over and counted; the lines "1 test left out: its file is not known until a prove stores it." and "{n} tests left out: their files are not known until a prove stores them."; the answer always exits 0.
- `crates/cjin/src/verbs/stored_place.rs`: reads a test's stored file and product.
- `crates/cjin-runner-cargo/src/stored_file.rs`: the stored file of a Cargo test.
