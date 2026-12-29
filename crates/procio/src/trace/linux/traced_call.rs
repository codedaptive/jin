#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TracedCall {
    Path { dirfd: Option<i32>, addr: u64 },
    Listing { fd: i32 },
    Remove { dirfd: Option<i32>, addr: u64 },
    Rename {
        from_dirfd: Option<i32>,
        from_addr: u64,
        to_dirfd: Option<i32>,
        to_addr: u64,
        effect: RenameEffect,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RenameEffect {
    Ordinary,
    Exchange,
    Whiteout,
}
