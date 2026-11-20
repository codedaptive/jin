//! The check's definition: the bytes a receipt's key is built from (spec s8, s20 item 3).

use std::collections::BTreeSet;

use crate::{Check, Cover, Kind};

/// The check's definition as bytes; receipts hash these bytes into the key a receipt answers for.
///
/// The format, version 1: UTF-8, one part per line in this fixed order, each part ending `\n`; a string's bytes may
/// themselves hold `\n`, and its length prefix is what keeps the parts apart:
///
/// ```text
/// tensile-check-definition 1
/// kind <test|command|drive|measure|model>
/// runner <string>   or   runner -
/// level <string>    or   level -
/// run <list>
/// cover repository  or   cover paths <list>   or   cover package <string>   or   cover package -
/// starts <string>   or   starts -
/// also <list>
/// env <count>, then ` <key string> <value string>` per entry
/// ```
///
/// A string is written `<byte length>:<bytes>`, so a word holding a space or a newline cannot read as two
/// words. A list is written `<count>`, then ` <string>` per item. `-` stands for an absent value. The `run`
/// words keep their order; the cover paths and `also` are sorted by bytes and made unique, so the order
/// they were written in does not count; `env` entries go by key.
///
/// In it: the command (`run`), runner, kind, level, cover, starts, also and env. Not in it: id, file,
/// line, col, outside, ignore, tools, limit_secs, results, broken_when, platforms, fresh, parallel and
/// signed. It is built from the parsed `Check`, so TOML key order, whitespace and comments cannot change it.
///
/// The format is a public value: every change to it, however small, comes with a new version number in
/// the header line, so a receipt written under one format never matches a key built under another.
pub fn definition(check: &Check) -> Vec<u8> {
    let mut out = String::from("tensile-check-definition 1\n");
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
    out.into_bytes()
}

fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Test => "test",
        Kind::Command => "command",
        Kind::Drive => "drive",
        Kind::Measure => "measure",
        Kind::Model => "model",
    }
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
