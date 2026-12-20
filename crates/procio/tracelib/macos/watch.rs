#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Watch {
    Traced,
    Arguments,
    Outside,
}
