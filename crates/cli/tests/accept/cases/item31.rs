//! Item 31: the binary is built from a git checkout, so its id is the commit plus a 12-hex dirty hash when the tree
//! had changes, never `src+`. A `src+` id means build.rs found no git HEAD at its root and nothing packaged: here, a
//! wrong root. Nothing here tests the packaged CCJIN_BUILD_COMMIT branch; it is left to the release step.
use crate::support::{checkout_build_id, run_case, tn};

#[test]
#[ignore = "acceptance: make accept"]
fn item_31_tn_version_names_a_checkout_build() {
    run_case(31, |w, c| {
        let version = tn(w, &w.root, &["--version"]);
        c.check(version.code == Some(0), &format!("tn --version exits 0, saw {}", version.shown()));
        c.check(
            version.stdout.lines().next().is_some_and(checkout_build_id),
            &format!("tn --version names a checkout build, saw {}", version.shown()),
        );
    });
}
