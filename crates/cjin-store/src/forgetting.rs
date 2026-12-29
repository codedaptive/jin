mod all;
mod every;
mod forgets;
mod forgets_unkept;
#[cfg(test)]
mod forgetting_tests;
mod leaves_unread;
mod replacing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forgetting<'a> {
    kept: &'a [String],
    only_passes: bool,
    leaves_unread: bool,
}
