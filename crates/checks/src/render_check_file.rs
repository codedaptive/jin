//! `render_check_file`: the text of a proposed `tensile.toml`.

use crate::cargo_package::CargoPackage;

const HEADER: &str = "\
# Checks proposed from this repository's shape (SPEC-tensile-2026-11-20 s4). Edit them as the repository needs.
# Each cargo check names its package: covers = \"package\" stands for that package, the packages it depends on by
# path, and the files at the top of the repository (s8).
";

const PYTEST: &str = "
# pytest at the top of the repository, covering the whole repository.
[[check]]
id  = \"pytest\"
run = \"pytest\"
";

/// The whole `tensile.toml` text: the header, then each package's checks in the order given, then the pytest check
/// when `pytest`. Ends with one newline.
///
/// A package gets a unit check running its library and binary tests when it has either target; a package with
/// neither gets none, since `--lib` would fail on it and it has nothing for a unit run. It gets an integration check
/// running only its `tests/` targets when it has one. The integration run quotes `'*'`: checks splits `run` with no
/// shell and refuses a bare `*` as needing one, so the quotes keep it literal and cargo matches its test targets
/// against the glob itself.
pub(crate) fn render_check_file(packages: &[CargoPackage], pytest: bool) -> String {
    let mut text = HEADER.to_owned();
    for package in packages {
        let name = &package.name;
        if package.lib || package.bins {
            let flags = [(package.lib, "--lib"), (package.bins, "--bins")];
            let targets: Vec<&str> = flags.into_iter().filter(|(on, _)| *on).map(|(_, flag)| flag).collect();
            text.push_str(&cargo_check(name, "unit", &format!("cargo test -p {name} {}", targets.join(" "))));
        }
        if package.integration {
            text.push_str(&cargo_check(name, "integration", &format!("cargo test -p {name} --test '*'")));
        }
    }
    if pytest {
        text.push_str(PYTEST);
    }
    text
}

/// One `[[check]]` table for package `name` at `level`, its `=` aligned, after a blank line.
fn cargo_check(name: &str, level: &str, run: &str) -> String {
    format!(
        "\n[[check]]\nid      = \"{name}-{level}\"\nrun     = \"{run}\"\ncovers  = \"package\"\npackage = \"{name}\"\nlevel   = \"{level}\"\n"
    )
}
