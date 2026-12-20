// codechi:test rit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/init_steps.rs"]
mod init_steps;
#[path = "support/write_file.rs"]
mod write_file;

use init_steps::{init, init_command, undeclared};
use write_file::write;
use scratch_ting::ScratchTing;
use std::path::Path;
use std::process::{Command, Output};

#[test]
fn r46_init_drafts_one_zone_per_package_and_says_which_to_merge_the_same_every_run() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\nresolver = \"2\"\n");
    write(top, "crates/b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/b/src/lib.rs", "pub fn two() -> u32 {\n    2\n}\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nb = { path = \"../b\" }\n");
    write(top, "crates/a/src/lib.rs", "pub fn four() -> u32 {\n    b::two() * 2\n}\n");
    write(top, "crates/a/tests/t.rs", "// codechi:test zut\nuse b::two;\n\n#[test]\nfn doubles() {\n    assert_eq!(a::four(), two() * 2);\n}\n");
    write(top, "crates/b/tests/u.rs", "#[test]\nfn two() {\n    assert_eq!(b::two(), 2);\n}\n");
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/a\", \"crates/b\"]\n";
    write(top, "jin.toml", config);
    std::fs::write(top.join(".gitignore"), ".ccting/\ntarget/\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let first = init(top, &ting);
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    let second = init(top, &ting);
    let third = init(top, &ting);
    let lines = undeclared(top, &ting);
    assert!(indexed.status.success(), "{indexed:?}");
    let text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(first.status.code(), Some(0), "{}", text(&first));
    assert!(written.starts_with(config), "init changed what jin.toml held: {written}");
    for table in ["[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]", "[[zone]]\nname = \"b\"\npaths = [\"crates/b\"]"] {
        assert!(written.contains(table), "{written}");
    }
    let report = text(&first);
    assert!(report.contains("cjin init wrote 2 zones"), "{report}");
    assert!(report.contains("1. a -> b: 2 of 3 files, 1 test"), "{report}");
    assert!(report.contains("1 test file of a uses b's code directly (crates/a/tests/t.rs)"), "{report}");
    assert!(!report.contains("Merge these"), "a test using another zone was advised as a merge (ruling 62): {report}");
    assert_eq!(std::fs::read_to_string(top.join("jin.toml")).unwrap(), written, "a second run changed the zones");
    assert!(text(&second).contains("jin.toml declares 2 zones; cjin init never changes a map that exists (ruling 65)."), "{}", text(&second));
    assert_eq!(text(&second), text(&third), "the same input gave another output");
    assert_eq!(lines, "crates/b/tests/u.rs\t// codechi:test zut\n", "only the undeclared file, at the level of what it uses");
}

#[test]
fn r46_a_test_files_measure_does_not_change_when_another_test_file_it_uses_is_placed() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/hooks/__init__.py", "");
    write(top, "src/hooks/guard.py", "def guard(words):\n    return list(words)\n");
    write(top, "tests/test_shell.py", "from hooks.guard import guard\n\n\ndef helper():\n    return 1\n\n\ndef test_guard():\n    assert guard('ab') == ['a', 'b']\n");
    write(top, "tests/test_store.py", "# codechi:test rit\nfrom test_shell import helper\n\n\ndef test_store():\n    assert helper() == 1\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    let config = |paths: &str| format!("levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n\n\
        [[zone]]\nname = \"hooks\"\npaths = [{paths}]\n");
    write(top, "jin.toml", &config("\"src/hooks\""));
    std::fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    commit_all(top);
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let run = || ting.cjin().current_dir(top).arg("init").output().unwrap();
    let loose = run();
    write(top, "jin.toml", &config("\"src/hooks\", \"tests/test_shell.py\""));
    let placed = run();
    assert!(indexed.status.success(), "{indexed:?}");
    let text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(loose.status.code(), Some(0), "{}", text(&loose));
    assert_eq!(placed.status.code(), Some(0), "{}", text(&placed));
    assert!(text(&loose).contains("\n    hooks\ttests/test_shell.py\n"), "{}", text(&loose));
    let store = |out: &Output| String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains("tests/test_store.py")).map(String::from).collect::<Vec<_>>();
    assert_eq!(store(&loose), ["  tests/test_store.py, declared rit, lies in no zone and uses no zone's code that Ting or its package could measure: \
        it is left outside the zones, a test above them (codechi:test rit)."], "{}", text(&loose));
    assert_eq!(store(&placed), store(&loose), "placing tests/test_shell.py in zone hooks changed what tests/test_store.py was measured to use");
}

#[test]
fn r46_init_finds_a_python_package_beside_its_tests_folder_and_shows_every_build_unit() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop/__init__.py", "");
    write(top, "src/shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    write(top, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n";
    write(top, "jin.toml", config);
    std::fs::write(top.join(".gitignore"), ".ccting/\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let out = init(top, &ting);
    assert!(indexed.status.success(), "{indexed:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{text}");
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    assert!(written.contains("[[zone]]\nname = \"shop\"\npaths = [\"src/shop\", \"tests\"]"), "ruling 90: the folder of the tests beside the code was not placed whole: {written}");
    assert!(text.contains("    shop (src/shop): in zone shop"), "{text}");
    assert!(text.contains("To split a zone"), "{text}");
}

#[test]
fn init_takes_test_files_from_the_runners_listing_and_never_changes_a_zone_that_exists() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop/__init__.py", "");
    write(top, "src/shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    write(top, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    write(top, "tests/test_more.py", "from shop.cart import total\n\n\ndef test_none():\n    assert total([]) == 0\n");
    write(top, "tests/test_helpers.py", "from shop.cart import total\n\n\ndef doubled(prices):\n    return total(prices) * 2\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    let config = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n\n\
        [[zone]]\nname = \"shop\"\npaths = [\"src/shop\"]\n";
    write(top, "jin.toml", config);
    std::fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let run = |args: &[&str]| ting.cjin().current_dir(top).arg("init").args(args).output().unwrap();
    let out = run(&[]);
    let lines = run(&["--undeclared"]);
    assert!(indexed.status.success(), "{indexed:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert_eq!(std::fs::read_to_string(top.join("jin.toml")).unwrap(), config, "init changed a zone that existed: {text}");
    assert!(text.contains("\n    shop\ttests\n"), "ruling 90: {text}");
    assert_eq!(String::from_utf8_lossy(&lines.stdout), "tests/test_more.py\t# codechi:test rit\n",
        "a file holding no test was listed, or a test was missed: {}", String::from_utf8_lossy(&lines.stderr));
}

#[test]
fn init_reads_declared_and_unlisted_levels_from_test_files() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop/__init__.py", "");
    write(top, "src/shop/cart.py", "def total(prices):\n    return sum(prices)\n");
    write(top, "tests/test_cart.py", "# codechi:test zut\nfrom shop.cart import total\n\n\ndef test_total():\n    assert total([1, 2]) == 3\n");
    write(top, "tests/test_odd.py", "# codechi:test unit\nfrom shop.cart import total\n\n\ndef test_odd():\n    assert total([1]) == 1\n");
    write(top, "tests/test_more.py", "from shop.cart import total\n\n\ndef test_none():\n    assert total([]) == 0\n");
    write(top, "conftest.py", "import sys, os\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'src'))\n");
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n\n[[zone]]\nname = \"shop\"\npaths = [\"src/shop\"]\n");
    std::fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    commit_all(top);
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let out = init_command(top, &ting).arg("--undeclared").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "tests/test_more.py\t# codechi:test rit\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("cjin init: tests/test_odd.py declares level unit, which jin.toml does not list (levels: zut, zit, rit), so it is read as no declaration and runs at every level its place allows. Declare one of: zut, zit, rit."), "{stderr}");
}

fn commit_all(top: &Path) {
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
}

#[test]
fn r71_init_writes_the_runner_tables_it_detects_and_never_changes_existing_ones() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\nresolver = \"2\"\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/a/src/lib.rs", "pub fn one() -> u32 {\n    1\n}\n");
    write(top, "crates/a/tests/t.rs", "// codechi:test zut\n#[test]\nfn one() {\n    assert_eq!(a::one(), 1);\n}\n");
    std::fs::write(top.join(".gitignore"), ".ccting/\ntarget/\n").unwrap();
    commit_all(top);
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let first = init(top, &ting);
    let written = std::fs::read_to_string(top.join("jin.toml")).unwrap_or_default();
    let mine = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"mine\"\nkind = \"cargo\"\nroots = [\"crates/a\"]\n";
    write(top, "jin.toml", mine);
    let second = init(top, &ting);
    let kept = std::fs::read_to_string(top.join("jin.toml")).unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let text = |out: &Output| format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(first.status.code(), Some(0), "{}", text(&first));
    assert!(written.starts_with("levels = [\"zut\", \"zit\", \"rit\"]\n"), "{written}");
    assert!(written.contains("[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\".\"]"), "no cargo runner table: {written}");
    assert_eq!(second.status.code(), Some(0), "{}", text(&second));
    assert!(kept.starts_with(mine), "init changed the runner tables that existed: {kept}");
    assert!(!kept.contains("name = \"rs\""), "{kept}");
}

#[test]
fn r70_init_asks_ting_in_batches_and_says_what_it_measures() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    let n = 24;
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\nresolver = \"2\"\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    let modules: String = (0..n).map(|i| format!("pub mod m{i};\n")).collect();
    write(top, "crates/a/src/lib.rs", &modules);
    for i in 0..n {
        write(top, &format!("crates/a/src/m{i}.rs"), &format!("pub fn f{i}() -> u32 {{\n    {i}\n}}\n"));
        write(top, &format!("crates/a/tests/t{i}.rs"), &format!("#[test]\nfn t{i}() {{\n    assert_eq!(a::m{i}::f{i}(), {i});\n}}\n"));
    }
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates/a\"]\n\n\
        [[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n");
    std::fs::write(top.join(".gitignore"), ".ccting/\ntarget/\n").unwrap();
    commit_all(top);
    let log = tools.path().join("calls");
    let wrapper = tools.path().join("ccting");
    std::fs::write(&wrapper, format!(
        "#!/bin/sh\necho \"$1\" >> '{}'\nexec '{}' \"$@\"\n",
        log.to_str().unwrap().replace('\'', "'\\''"), ting.wrapper().to_str().unwrap().replace('\'', "'\\''")
    )).unwrap();
    std::fs::set_permissions(&wrapper, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let out = init_command(top, &ting).env("CJIN_CCTING", &wrapper).arg("--undeclared").output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).lines().count(), n, "{out:?}");
    let asked = std::fs::read_to_string(&log).unwrap_or_default().lines().filter(|l| *l == "affected").count();
    assert!(asked <= 14, "init asked Ting {asked} questions about {n} test files: not in batches");
    assert!(String::from_utf8_lossy(&out.stderr).contains(&format!("measuring {n} test files")), "{out:?}");
}
