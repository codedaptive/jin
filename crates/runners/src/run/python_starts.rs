/// Flags that take no value, from `python3 --help` (3.15): `-b -B -d -E -i -I -O -P -q -s -S -u -v -x`, each may
/// repeat or group (`-bb`, `-OO`, `-Bu`).
const FLAGS: &str = "bBdEiIOPqsSuvx";

/// What a Python interpreter at `run[at]` (`python`, `python3`, `python3.12`) starts, read from `python3 --help`:
/// `python [option] ... [-c cmd | -m mod | file | -] [arg] ...`. Options come first; `-W arg` and `-X opt` take a
/// value, attached or the next word; `--check-hash-based-pycs always|default|never` takes the next
/// word. `-m mod` "terminates option list" and gives the index of the module word (`python -m pytest`); a `file`
/// gives the index of the script (`python script.py pytest` starts the script, not pytest). None for `-c cmd` (the
/// program is a string), `-` (stdin), a module attached to `-m` (`-mpytest`), an option the help does not list (`-h`,
/// `-V` print and exit) or a run that names nothing to start.
pub(crate) fn python_starts(run: &[String], at: usize) -> Option<usize> {
    let mut next = at + 1;
    loop {
        let word = run.get(next)?;
        if word == "--check-hash-based-pycs" {
            next += 2;
            continue;
        }
        if word == "-" || word.starts_with("--") {
            return None;
        }
        let Some(cluster) = word.strip_prefix('-') else { return Some(next) };
        match step(cluster)? {
            Step::Words(count) => next += count,
            Step::Module => return run.get(next + 1).map(|_| next + 1),
        }
    }
}

/// What one option word does: take `Words(n)` words of the run, or name the module next (`-m` alone).
enum Step {
    Words(usize),
    Module,
}

/// The step for one option word without its `-`: flags take one word, `-W`/`-X` two unless the value is attached,
/// `-m` alone names the module next; None for `-c`, an attached module, or a letter the help does not list.
fn step(cluster: &str) -> Option<Step> {
    for (place, letter) in cluster.char_indices() {
        let last = place + 1 == cluster.len();
        match letter {
            'W' | 'X' => return Some(Step::Words(if last { 2 } else { 1 })),
            'm' if last => return Some(Step::Module),
            _ if FLAGS.contains(letter) => continue,
            _ => return None,
        }
    }
    Some(Step::Words(1))
}
