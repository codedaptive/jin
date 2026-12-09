//! One launcher's row in the launcher table.

/// How one launcher's words lead to the program it starts: its program name, the subcommand that starts a program,
/// and the options that may stand before and after that subcommand. A row is data only: how strictly a reader takes
/// the lists (an unlisted option refused, or passed over as one word) is the reader's choice, not the table's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Launcher {
    /// The launcher's program base name, such as `poetry`.
    pub program: &'static str,
    /// The word that must come before the started program: `run`, or `x` for bun.
    pub subcommand: &'static str,
    /// Whether a word that is not one of the launcher's subcommands may itself be the started program, as in
    /// yarn's `yarn jest`.
    pub bare_name: bool,
    /// The one-word options that may stand before the subcommand.
    pub flags_before: &'static [&'static str],
    /// The options before the subcommand that take the next word as their value, or one word as `name=value`.
    pub valued_before: &'static [&'static str],
    /// The one-word options that may stand between the subcommand and the program, such as pipenv's `--system`.
    pub flags_after: &'static [&'static str],
    /// The options between the subcommand and the program that take the next word as their value, or one word as
    /// `name=value`.
    pub valued_after: &'static [&'static str],
    /// Whether `--` may stand right before the program, after the subcommand's options, as poetry allows.
    pub dash_dash: bool,
    /// Whether, after the subcommand, every word starting with `+` or `-` is one word, a selection, as hatch's
    /// `+py=3.10`.
    pub selections: bool,
}
