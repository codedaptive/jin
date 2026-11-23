use super::bun_starts::bun_starts;
use super::env_starts::env_starts;
use super::hatch_starts::hatch_starts;
use super::node_starts::node_starts;
use super::npm_starts::npm_starts;
use super::npx_starts::npx_starts;
use super::pdm_starts::pdm_starts;
use super::pipenv_starts::pipenv_starts;
use super::pipx_starts::pipx_starts;
use super::pnpm_starts::pnpm_starts;
use super::poetry_starts::poetry_starts;
use super::python_starts::python_starts;
use super::rustup_starts::rustup_starts;
use super::rye_starts::rye_starts;
use super::uv_starts::uv_starts;
use super::xcrun_starts::xcrun_starts;
use super::yarn_starts::yarn_starts;

/// The index of the word naming what the launcher at `run[at]` starts, chosen by the launcher's base name, each read
/// from that launcher's own help, man page or source (each reader's doc says which); None for a program with no reader
/// here, or a form its reader cannot read for certain.
pub(crate) fn launched_at(run: &[String], at: usize) -> Option<usize> {
    let word = run.get(at)?;
    let name = word.rsplit_once('/').map_or(word.as_str(), |(_, base)| base);
    let reader: fn(&[String], usize) -> Option<usize> = match name {
        "env" => env_starts,
        _ if name.starts_with("python") => python_starts,
        "uv" | "uvx" => uv_starts,
        "pipx" => pipx_starts,
        "rustup" => rustup_starts,
        "xcrun" => xcrun_starts,
        "npx" => npx_starts,
        "npm" => npm_starts,
        "pnpm" | "pnpx" => pnpm_starts,
        "node" => node_starts,
        "yarn" => yarn_starts,
        "bun" | "bunx" => bun_starts,
        "poetry" => poetry_starts,
        "pipenv" => pipenv_starts,
        "pdm" => pdm_starts,
        "hatch" => hatch_starts,
        "rye" => rye_starts,
        _ => return None,
    };
    reader(run, at)
}
