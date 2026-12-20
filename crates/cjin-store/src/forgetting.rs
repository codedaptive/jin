mod all;
mod forgets;
mod replacing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forgetting<'a> {
    kept: &'a [String],
    only_passes: bool,
}
