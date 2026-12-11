//! One check as declared in a `[[check]]` table of a check file (spec s4).

use std::collections::BTreeMap;

use crate::{Cover, Kind};

/// One check, read and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    /// The check's name in every report and the name of its folder of receipts.
    pub id: String,
    /// The repository-relative path of the `jin.toml` that declares it.
    pub file: String,
    /// Line, from 1, where the `id` value starts.
    pub line: usize,
    /// Column, from 1 in characters, where the `id` value starts.
    pub col: usize,
    /// The command's words, run from the file's folder with no shell.
    pub run: Vec<String>,
    /// What kind of proof it is.
    pub kind: Kind,
    /// The runner as written, else worked out from `run`; `None` when neither gives one.
    pub runner: Option<String>,
    /// The code the receipt stands for.
    pub cover: Cover,
    /// The repository-relative file `run` starts, when it is in the repository: always covered, whatever `cover` says.
    pub starts: Option<String>,
    /// Repository paths outside `cover` that the run reads (fixtures, test scripts), normalised.
    pub also: Vec<String>,
    /// What the run depends on outside the repository; normalised, may leave the repository or be absolute.
    pub outside: Vec<String>,
    /// File names a build rewrites that are not a code change, normalised like `also`; empty by default.
    pub ignore: Vec<String>,
    /// Variables set for the run, with their values; part of the check's definition.
    pub env: BTreeMap<String, String>,
    /// Names of variables taken from the caller's environment whose values key the receipt, in the order written;
    /// empty by default. Like `outside`, not part of the definition.
    pub caller_env: Vec<String>,
    /// Programs the check needs.
    pub tools: Vec<String>,
    /// A label such as `unit` or `integration`; a receipt of one level never answers for another.
    pub level: Option<String>,
    /// The wall-clock limit for the run, in seconds.
    pub limit_secs: Option<u64>,
    /// How long a run may print nothing while its whole process tree is idle before it is `hung`, in seconds;
    /// `DEFAULT_IDLE_SECS` when the file does not say. Like `limit_secs`, not part of the definition.
    pub idle_secs: u64,
    /// The repository-relative results file the run writes, for the `junit` and `tap` runners.
    pub results: Option<String>,
    /// Extra phrases that mean the run broke and says nothing about the code.
    pub broken_when: Vec<String>,
    /// Platforms that must each have a proof of their own.
    pub platforms: Vec<String>,
    /// Always run, never answered from a receipt, when `Some(true)`; `None` when the file does not say, except for a
    /// measure, which is `Some(true)`.
    pub fresh: Option<bool>,
    /// A `flaky` verdict counts as proven for this check (spec s9); false when the file does not say. It changes how a
    /// verdict is counted, not what runs, so it is not part of the definition.
    pub flaky_ok: bool,
    /// The check may run while another check runs in the same folder.
    pub parallel: bool,
}
