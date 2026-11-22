/// Programs that start another program a later word names, each with a reader in `launched_at`: `npx vitest run`,
/// `pnpm exec vitest`, `pnpx vitest`, `npm exec vitest`, `node node_modules/.bin/vitest run`, `env CI=1 vitest run`.
/// `yarn`, `bun` and `bunx` are not in the list: a run through them is left as written (see the module docs).
const LAUNCHERS: &[&str] = &["npx", "pnpx", "pnpm", "npm", "node", "env"];

/// Whether a program's base name is a JavaScript launcher, one of `LAUNCHERS`.
pub(super) fn is_js_launcher(name: &str) -> bool {
    LAUNCHERS.contains(&name)
}
