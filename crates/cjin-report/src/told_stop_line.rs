use crate::ending_starts::ENDING_STARTS;

pub fn told_stop_line(ended: usize) -> String {
    let runs = if ended == 1 { "run" } else { "runs" };
    format!("{}it ended {ended} {runs} and launched nothing more.", ENDING_STARTS[0])
}
