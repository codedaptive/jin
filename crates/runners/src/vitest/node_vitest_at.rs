use crate::run::tool_at;

/// Where the vitest word that node starts is in a run's words: the readers' rule (`tool_at`) with node the one
/// launcher followed, so the word is the script node itself starts (`node node_modules/.bin/vitest run` gives 1,
/// `node --experimental-vm-modules node_modules/.bin/vitest` gives 2). None when node starts any other script
/// (`node scripts/test.js run`) or the run does not start with node or vitest.
pub(crate) fn node_vitest_at(run: &[String]) -> Option<usize> {
    tool_at(run, "vitest", |name| name == "node")
}
