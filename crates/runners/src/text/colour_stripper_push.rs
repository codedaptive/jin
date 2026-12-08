//! `impl ColourStripper`: one character of text, stripped of colour.
//!
//! No sibling unit tests: proved through `strip_colour` by `strip_colour_tests.rs` and through
//! `RunLog::plain_lines` by `run_log_plain_lines_tests.rs`.

use super::colour_state::ColourState as State;
use super::colour_stripper::ColourStripper;

const ESC: char = '\u{1b}';
const BEL: char = '\u{07}';

impl ColourStripper {
    /// Adds to `out` what `c` adds to the text without colour: `c` itself in plain text, nothing inside a sequence,
    /// and a held ESC with `c` when `c` shows the ESC starts no sequence.
    pub(super) fn push(&mut self, c: char, out: &mut String) {
        self.state = step(self.state, c, out);
    }
}

/// The state after `c`, from `state`, with what `c` keeps pushed onto `out`.
fn step(state: State, c: char, out: &mut String) -> State {
    match state {
        State::Text => text(c, out),
        State::Escape => escape(c, out),
        State::ControlParameters if ('\u{30}'..='\u{3f}').contains(&c) => State::ControlParameters,
        State::ControlParameters | State::ControlIntermediates => control_end(c, out),
        State::OsCommand => os_command(c),
        State::OsCommandEscape if c == '\\' => State::Text,
        State::OsCommandEscape => os_command(c),
    }
}

fn text(c: char, out: &mut String) -> State {
    if c == ESC {
        return State::Escape;
    }
    out.push(c);
    State::Text
}

/// After ESC: `[` starts a control sequence, `]` an operating system command; any other character shows the ESC
/// was text, and is itself read as text.
fn escape(c: char, out: &mut String) -> State {
    match c {
        '[' => State::ControlParameters,
        ']' => State::OsCommand,
        _ => {
            out.push(ESC);
            text(c, out)
        }
    }
}

/// After a control sequence's parameters: intermediate bytes, then one final byte. A sequence cut short loses only
/// the bytes that fit its form; the character that broke it is read as text.
fn control_end(c: char, out: &mut String) -> State {
    match c {
        '\u{20}'..='\u{2f}' => State::ControlIntermediates,
        '\u{40}'..='\u{7e}' => State::Text,
        _ => text(c, out),
    }
}

/// Inside an operating system command, which ends at BEL or ESC `\`. One that never ends runs to the end of the
/// text, as a terminal would treat it.
fn os_command(c: char) -> State {
    match c {
        BEL => State::Text,
        ESC => State::OsCommandEscape,
        _ => State::OsCommand,
    }
}
