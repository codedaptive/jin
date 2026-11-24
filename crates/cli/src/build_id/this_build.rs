//! this_build: the id of the build this binary was made from.

/// The build id `build.rs` set at compile time (`build_id_at`): what receipt writing records and signs with, what
/// `tn run` answers only from, and what `tn --version` prints.
pub fn this_build() -> &'static str {
    env!("CCJIN_BUILD")
}
