//! The acceptance drive (SPEC-tensile s20): one case per acceptance item built so far (s20's 1 to 25 and 30, plus
//! item 31, the built id's shape, added to s20 on 2026-11-25), each on a throwaway git repository it makes under the
//! system temp folder and removes, running the built `ccjin` as a black box and appending one report line.
//! Every case is ignored, so the zone's own test runs skip it; `make accept` runs them with
//! `cargo test -p cli --test accept -- --ignored --test-threads=1` and prints the report, and the check file's accept
//! check runs them with `cargo test --manifest-path Cargo.toml --test accept -- --ignored --test-threads=1`. The pure
//! helpers' own tests are not ignored; the helper tests that start a program are.
//! The drive builds on every platform. Unix alone, each gated where it is: the cargo shim's mode 0755, item
//! 15's exec-bit check in `version_runs`, item 18's exec-bit step, item 17's symlinks of the runners' tools into the
//! world, and item 10's wait for the check ccjin's kill left behind (on Windows the job object ends it with ccjin).
mod cases;
mod support;
