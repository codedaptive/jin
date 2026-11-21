/// The files that pin a vitest check's node and dependencies, relative to the repository root. They go into every
/// cover, so a new lock file or node version makes the check run again though its `covers` does not name them. Each
/// package manager's lock file pins vitest and every other dependency: npm's `package-lock.json` and its published
/// form `npm-shrinkwrap.json`, `pnpm-lock.yaml`, `yarn.lock`, bun's text `bun.lock` (bun 1.2 on) and its older
/// binary `bun.lockb`. `.nvmrc` and `.node-version` pin node. `package.json` is left out: it holds version ranges,
/// not pins.
pub const fn pinning_files() -> &'static [&'static str] {
    &[
        "package-lock.json",
        "npm-shrinkwrap.json",
        "pnpm-lock.yaml",
        "yarn.lock",
        "bun.lock",
        "bun.lockb",
        ".nvmrc",
        ".node-version",
    ]
}
