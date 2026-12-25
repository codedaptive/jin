pub(super) fn needs_build(roots: &str) -> String {
    format!("{roots}: listing their tests needs a build, and a call that writes nothing builds nothing, so their tests are not yet known. Next: cjin prove.")
}
