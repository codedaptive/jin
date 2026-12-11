//! The check's definition with a measure's numbers: the bytes a receipt's key is built from (spec s8, s20 item 3).

use std::collections::BTreeSet;

use crate::{kind_word, Check, Cover, Kind, MeasureNumber};

/// The check's definition as bytes, with `numbers` as a measure's numbers; receipts hash these bytes into the key a
/// receipt answers for. `numbers` counts only when `check.kind` is `Kind::Measure`; for any other kind it is
/// ignored.
///
/// The format, version 2: UTF-8, one part per line in this fixed order, each part ending `\n`; a string's bytes may
/// themselves hold `\n`, and its length prefix is what keeps the parts apart:
///
/// ```text
/// tensile-check-definition 2
/// kind <test|command|drive|measure|model>
/// runner <string>   or   runner -
/// level <string>    or   level -
/// run <list>
/// cover repository  or   cover paths <list>   or   cover package <string>   or   cover package -
/// starts <string>   or   starts -
/// also <list>
/// env <count>, then ` <key string> <value string>` per entry
/// numbers <count>, then ` <name string> <min> <max>` per number   (a measure only)
/// ```
///
/// A string is written `<byte length>:<bytes>`, so a word holding a space or a newline cannot read as two
/// words. A list is written `<count>`, then ` <string>` per item. `-` stands for an absent value. The `run`
/// words keep their order; the cover paths and `also` are sorted by bytes and made unique, so the order
/// they were written in does not count; `env` entries go by key; numbers go by name bytes.
///
/// A limit (`min`, `max`) is `-` when absent, else the 16 lowercase hex digits of its `f64` bits, with -0.0 written
/// as 0.0. The bits are exact and fixed in width, and do not depend on how floats are printed; since the two zeros
/// are the same limit, turning -0.0 into 0.0 keeps one value to one byte string.
///
/// In it: the command (`run`), runner, kind, level, cover, starts, also and env, and for a measure its numbers with
/// their min and max. Not in it: id, file, line, col, outside, caller_env, ignore, tools, limit_secs, idle_secs,
/// results, broken_when, platforms, fresh, flaky_ok and parallel. It is built from the parsed `Check`, so TOML key
/// order, whitespace and comments cannot change it.
///
/// The format is a public value: every change to it, however small, comes with a new version number in
/// the header line, so a receipt written under one format never matches a key built under another.
pub fn definition_with_numbers(check: &Check, numbers: &[MeasureNumber]) -> Vec<u8> {
    let mut out = String::from("tensile-check-definition 2\n");
    out.push_str(&format!("kind {}\n", kind_word(check.kind)));
    out.push_str(&format!("runner {}\n", optional(check.runner.as_deref())));
    out.push_str(&format!("level {}\n", optional(check.level.as_deref())));
    out.push_str(&format!("run {}\n", list(check.run.iter())));
    out.push_str(&format!("cover {}\n", cover(&check.cover)));
    out.push_str(&format!("starts {}\n", optional(check.starts.as_deref())));
    out.push_str(&format!("also {}\n", list(sorted_unique(&check.also).into_iter())));
    out.push_str(&format!("env {}", check.env.len()));
    for (key, value) in &check.env {
        out.push_str(&format!(" {} {}", string(key), string(value)));
    }
    out.push('\n');
    if check.kind == Kind::Measure {
        out.push_str(&measure_line(numbers));
    }
    out.into_bytes()
}

fn measure_line(numbers: &[MeasureNumber]) -> String {
    let mut sorted: Vec<&MeasureNumber> = numbers.iter().collect();
    sorted.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    let mut out = format!("numbers {}", sorted.len());
    for number in sorted {
        out.push_str(&format!(" {} {} {}", string(&number.name), limit(number.min), limit(number.max)));
    }
    out.push('\n');
    out
}

fn limit(value: Option<f64>) -> String {
    // Adding +0.0 turns -0.0 into +0.0 and leaves every other value as it is.
    value.map_or_else(|| "-".to_string(), |value| format!("{:016x}", (value + 0.0).to_bits()))
}

fn cover(cover: &Cover) -> String {
    match cover {
        Cover::Repository => "repository".to_string(),
        Cover::Paths(paths) => format!("paths {}", list(sorted_unique(paths).into_iter())),
        Cover::Package(package) => format!("package {}", optional(package.as_deref())),
    }
}

fn sorted_unique(items: &[String]) -> BTreeSet<&String> {
    items.iter().collect()
}

fn list<'a>(items: impl ExactSizeIterator<Item = &'a String>) -> String {
    let mut out = items.len().to_string();
    for item in items {
        out.push(' ');
        out.push_str(&string(item));
    }
    out
}

fn optional(value: Option<&str>) -> String {
    value.map_or_else(|| "-".to_string(), string)
}

fn string(value: &str) -> String {
    format!("{}:{}", value.len(), value)
}

#[cfg(test)]
#[path = "definition_with_numbers_order_tests.rs"]
mod definition_with_numbers_order_tests;
#[cfg(test)]
#[path = "definition_with_numbers_parts_tests.rs"]
mod definition_with_numbers_parts_tests;
#[cfg(test)]
#[path = "definition_with_numbers_tests.rs"]
mod definition_with_numbers_tests;
