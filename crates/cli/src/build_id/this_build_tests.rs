use super::this_build;

fn hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The four shapes: a clean commit, a dirty commit, the packager's `CCJIN_BUILD_COMMIT` (the same variable the build
/// script read, seen here at compile time), or the sources' hash. Which inputs give which id is build_id_at's test.
#[test]
fn this_build_has_one_of_the_four_shapes() {
    let id = this_build();
    let packaged = option_env!("CCJIN_BUILD_COMMIT").filter(|value| !value.is_empty());
    let shaped = match id.split_once('+') {
        None => hex(id, 40),
        Some(("src", h12)) => hex(h12, 12),
        Some((head, h12)) => hex(head, 40) && hex(h12, 12),
    };
    assert!(shaped || packaged == Some(id), "{id}");
}
