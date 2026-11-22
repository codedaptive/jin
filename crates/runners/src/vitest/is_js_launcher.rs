/// Programs that start another program named later in the run: `npx vitest run`, `pnpm exec vitest`,
/// `node node_modules/.bin/vitest run`.
const LAUNCHERS: &[&str] = &["npx", "pnpx", "pnpm", "yarn", "bunx", "bun", "node", "npm", "env"];

/// Whether a program's base name is a JavaScript launcher, one of `LAUNCHERS`.
pub(super) fn is_js_launcher(name: &str) -> bool {
    LAUNCHERS.contains(&name)
}
