//! The acceptance drive (SPEC-tensile s20): one case per acceptance item built so far (s20's 1 to 25 and 30, plus
//! item 31, the built id's shape, not yet in s20), each on a throwaway git repository it makes under the system temp
//! folder and removes, running the built `tn` as a black box and appending one report line.
//! Every case is ignored, so the zone's own test runs skip it; `make accept` runs them with
//! `cargo test -p cli --test accept -- --ignored --test-threads=1` and prints the report, and the check file's accept
//! check runs them with `cargo test --manifest-path Cargo.toml --test accept -- --ignored --test-threads=1`. The pure
//! helpers' own tests are not ignored; the helper tests that start a program are.
//! Unix alone: the cases run the built `tn`'s run and reproduce, which answer on unix alone in this build, on sh
//! scripts with exec bits.
#[cfg(unix)]
mod cases;
#[cfg(unix)]
mod support;
