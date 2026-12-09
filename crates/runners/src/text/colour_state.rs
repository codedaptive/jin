//! `ColourState`: which part of the text a `ColourStripper` is in.
//!
//! No sibling unit tests: it holds no logic.

/// Which part of the text the last character left a `ColourStripper` in.
#[derive(Default, Clone, Copy)]
pub(super) enum ColourState {
    /// Plain text, kept as it is.
    #[default]
    Text,
    /// An ESC whose next character, which decides whether a sequence starts, is not yet seen.
    Escape,
    /// A control sequence's parameter bytes, after ESC `[`.
    ControlParameters,
    /// A control sequence's intermediate bytes, after its parameters.
    ControlIntermediates,
    /// An operating system command, after ESC `]`.
    OsCommand,
    /// An ESC inside an operating system command, which ends it if `\` follows.
    OsCommandEscape,
}
