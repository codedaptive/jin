//! `is_option_like`: whether a user-given name would reach git as an option.

/// A name beginning with `-`: git would parse it as an option (`--output=<file>` makes `git diff` write a file).
/// Git refuses branch and tag names beginning with `-` and no revision expression begins with one, so refusing these
/// costs nothing a user can name (the fork's `isOptionLike`, 4fdda779 src/extensions/queries/blast/diff.ts:135-137).
pub(crate) fn is_option_like(name: &str) -> bool {
    name.starts_with('-')
}
