/// The earlier results files moved out of a run's way (spec s10): one folder per move, named by the move time in ms
/// since the Unix epoch (`<millis>`, or `<millis>-<n>` when that name was taken), each holding the moved file under
/// its own name.
pub const MOVED_RESULTS: &str = "moved-results";
