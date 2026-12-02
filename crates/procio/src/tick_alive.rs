//! `Tick::alive`: the alive line, when one is due.
//!
//! No sibling unit tests: it writes stderr, which a unit test may not. The line itself is `alive_line`'s, which has
//! its own; it is proved with the watchers by their integration tests.

use std::io::{self, Write};
use std::time::Duration;

use crate::alive_line::alive_line;
use crate::run_spec::RunSpec;
use crate::tick::Tick;

impl Tick {
    /// Prints the alive line when one is due at `elapsed` (`spec.alive_every` since the last), and returns whether
    /// it printed. `len` gives the output's length, and is asked only when the line is due.
    pub(crate) fn alive(
        &mut self,
        spec: &RunSpec,
        program: &str,
        elapsed: Duration,
        len: impl FnOnce(&mut Self) -> u64,
    ) -> bool {
        if spec.alive_every.is_none_or(|every| elapsed - self.alive_at < every) {
            return false;
        }
        // Not `eprintln!`: it panics when stderr is closed (`ccjin ... 2>&1 | head` after head exits), and the
        // panic would leave the running tree unwatched and never stopped. A lost alive line costs nothing.
        let _ = writeln!(io::stderr(), "{}", alive_line(program, elapsed, len(self)));
        self.alive_at = elapsed;
        true
    }
}
