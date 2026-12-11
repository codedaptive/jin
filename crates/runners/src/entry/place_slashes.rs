//! `place_slashes`: a place's file path with `/` between its folders (the `tests` of a receipt).

/// `place` with each `\` turned into `/`. A runner's place is a file path with at most two `:digits` groups after
/// it (cargo and nextest `path:line:col`, go `name.go:line`, swift `path:line[:col]`, vitest `path:line:col`, junit
/// `file[:line]`); text before the path, such as a vitest stack frame's function name, holds no `\`; so swapping
/// every `\` changes the path alone; a drive letter stays (`C:\x\a.rs:5:9` gives `C:/x/a.rs:5:9`). It takes no
/// platform: the caller decides when a `\` is a separator.
pub(crate) fn place_slashes(place: &str) -> String {
    place.replace('\\', "/")
}
