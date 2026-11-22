/// Where the program an `env` at `run[at]` starts is named, read from `man env` (macOS `/usr/bin/env`, FreeBSD's):
/// `env [-0iv] [-C altwd] [-P altpath] [-S string] [-u name] [name=value ...] utility [argument ...]`. Its options
/// come first and may be grouped as getopt allows (`-iv`, `-P/bin`); `-C`, `-P` and `-u` take a value, attached or
/// the next word; `-` alone is a synonym for `-i` ("COMPATIBILITY"); `--` ends the options. Then every word holding
/// `=` is a `name=value` setting ("env does not handle values of utility which have an equals sign"), and the next
/// word is the utility. None when the run uses `-S` (the utility is inside a string env splits itself), an option
/// the page does not list, or names no utility (env then prints the environment).
pub(crate) fn env_starts(run: &[String], at: usize) -> Option<usize> {
    let mut next = at + 1;
    while let Some(word) = run.get(next) {
        if word == "--" {
            next += 1;
            break;
        }
        if word == "-" {
            next += 1;
            continue;
        }
        let Some(cluster) = word.strip_prefix('-') else { break };
        next += option_words(cluster)?;
    }
    while run.get(next)?.contains('=') {
        next += 1;
    }
    Some(next)
}

/// How many words one option word takes: 1 for flags (`-i`, `-0v`) or a value attached (`-uHOME`), 2 when the
/// value is the next word (`-u HOME`); None for `-S` or a letter the page does not list.
fn option_words(cluster: &str) -> Option<usize> {
    for (place, letter) in cluster.char_indices() {
        match letter {
            '0' | 'i' | 'v' => continue,
            'C' | 'P' | 'u' => return Some(if place + 1 == cluster.len() { 2 } else { 1 }),
            _ => return None,
        }
    }
    Some(1)
}
