use std::path::Path;

use checks::{program_base_name, Check};

use super::reader::Reader;
use super::reader_for::reader_for;
use super::run_command::run_command;
use super::run_words::run_words;
use super::tool_at::tool_at;
use super::version_probe::version_probe;
use crate::pytest::is_python_launcher;
use crate::vitest::node_vitest_at;

/// The leading words of the command `tool_versions` asks with that its version probes, and the runner's probe plan,
/// read for `check`: two checks with the same kind, runner, check-file folder, `env` and declared `tools` and equal
/// `probed_words` get the same `tool_versions`, given the same files under the root and Jin's environment (and, for a
/// vitest run through yarn on Windows, the package.json and yarn.json files, above the root too, and the
/// `node_modules/.bin` folders its probe reads). The words are `run_words`' lossy UTF-8 text, the program word
/// otherwise as written, so that promise holds for words that are UTF-8: two that differ only in other bytes give the
/// same text. For a pytest check, the words through the pytest word the run starts (`python3 -m pytest`, `poetry run
/// pytest`), else the program alone (`make`); for a vitest check whose program is node, the words through the vitest
/// script node starts, else all of node's words; for a cargo check, the program and the `+<toolchain>` selector the
/// cargo probe keeps; for any other check, the program alone. An empty `run` gives no words. It runs nothing.
pub fn probed_words(check: &Check) -> Vec<String> {
    if check.run.is_empty() {
        return Vec::new();
    }
    let base = run_command(check, Path::new(""), &[]);
    let words = run_words(&base);
    let end = match reader_for(check) {
        Ok(Reader::Pytest) => tool_at(&words, "pytest", is_python_launcher).map_or(1, |at| at + 1),
        Ok(Reader::Vitest) if program_base_name(&words[0]) == "node" => {
            node_vitest_at(&words).map_or(words.len(), |at| at + 1)
        }
        Ok(Reader::Cargo) if version_probe("cargo", &base, None).1.len() > 1 => 2,
        _ => 1,
    };
    words[..end].to_vec()
}
