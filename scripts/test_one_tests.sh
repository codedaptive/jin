#!/bin/sh
# test_one_tests.sh checks output and exit codes with CARGO=echo or a fake cargo that lists tests
# for --list and echoes arguments otherwise.
# Run from the repository root (make script-test).
set -u
here=$(dirname "$0")
fails=0

fake=$(mktemp "${TMPDIR:-/tmp}/test_one_cargo.XXXXXX") || exit 1
trap 'rm -f "$fake"' EXIT
cat >"$fake" <<'SCRIPT'
#!/bin/sh
for arg do
    [ "$arg" = --list ] || continue
    cat <<'TESTS'
alpha::one: test
alpha::two: test
alpha_beta::x: test
full_alpha::y: test
nest::alpha::z: test
nest::deep::w: test
sub::inner: test
alpha::bench_it: bench
TESTS
    exit 0
done
echo "$@"
SCRIPT
chmod +x "$fake" || exit 1

check() { run_case echo "" "$@"; }

run_case() {
    cargo=$1; list=$2; shift 2
    out=$(CARGO_TEST_ARGS= CARGO="$cargo" LIST="$list" sh "$here/test_one.sh" "$2" "$3" 2>&1); rc=$?
    if [ "$rc" = "$4" ] && [ "$out" = "$5" ]; then echo "ok    $1"
    else echo "FAIL  $1: exit $rc (want $4), output: $out (want: $5)"; fails=$((fails + 1)); fi
}

module_refusal="test-one: a module path with a segment ending in integration has no unit tests here; use DIR=crates/cli GROUP=integration"
target_refusal="test-one: DIR must name a test target, not a file inside one; use DIR=crates/cli/tests/across_kits"

check "a module named integration refuses" crates/cli/src/install/integration unit 2 "$module_refusal"
check "a module ending in integration refuses" crates/cli/src/foo_integration unit 2 "$module_refusal"
check "a module under one ending in integration refuses" crates/cli/src/x_integration/y unit 2 "$module_refusal"
check "a module starting with integration runs" crates/folders/src/integration_folder unit 0 "test --manifest-path crates/folders/Cargo.toml --lib integration_folder:: -- --skip integration::"
check "a plain module runs" crates/cli/src/install unit 0 "test --manifest-path crates/cli/Cargo.toml --lib install:: -- --skip integration::"
check "a path inside a test target refuses" crates/cli/tests/across_kits/main.rs integration 2 "$target_refusal"
check "a double slash inside a target names the target" crates/cli/tests//across_kits/main.rs integration 2 "$target_refusal"
check "a double and trailing slash runs the target" crates/cli/tests//across_kits/ integration 0 "test --manifest-path crates/cli/Cargo.toml --test across_kits"
check "a plain target runs" crates/cli/tests/across_kits integration 0 "test --manifest-path crates/cli/Cargo.toml --test across_kits"
check "a top-level target file runs its target" crates/cli/tests/across_kits.rs integration 0 "test --manifest-path crates/cli/Cargo.toml --test across_kits"
check "a top-level validation file runs one test at a time" crates/cjin/tests/validation.rs integration 0 "test --manifest-path crates/cjin/Cargo.toml --release --test validation -- --test-threads=1"
check "validation runs one test at a time" crates/cjin validation 0 "test --manifest-path crates/cjin/Cargo.toml --release --test validation -- --test-threads=1"
check "a validation target runs one test at a time" crates/cjin/tests/validation integration 0 "test --manifest-path crates/cjin/Cargo.toml --release --test validation -- --test-threads=1"

run_case "$fake" "" "module prefix excludes substrings and benches" crates/cli/tests/across_kits/alpha.rs integration 0 \
    "test --manifest-path crates/cli/Cargo.toml --test across_kits -- --exact alpha::one alpha::two"
run_case "$fake" "" "nested module" crates/cli/tests/across_kits/nest/deep.rs integration 0 \
    "test --manifest-path crates/cli/Cargo.toml --test across_kits -- --exact nest::deep::w"
run_case "$fake" "" "mod.rs selects its parent module" crates/cli/tests/across_kits/sub/mod.rs integration 0 \
    "test --manifest-path crates/cli/Cargo.toml --test across_kits -- --exact sub::inner"
run_case "$fake" "" "empty module refuses without running" crates/cli/tests/across_kits/none.rs integration 2 \
    "test-one: --test across_kits has no tests in module none"
run_case "$fake" "" "validation module runs serially in release" crates/cjin/tests/validation/alpha.rs integration 0 \
    "test --manifest-path crates/cjin/Cargo.toml --release --test validation -- --exact alpha::one alpha::two --test-threads=1"
run_case "$fake" 1 "list module without running" crates/cli/tests/across_kits/alpha.rs integration 0 "--test across_kits
alpha::one
alpha::two"
check "top-level mod.rs refuses" crates/cli/tests/across_kits/mod.rs integration 2 "$target_refusal"
check "folder inside target refuses" crates/cli/tests/across_kits/nest integration 2 "$target_refusal"

[ "$fails" = 0 ] && echo "test_one_tests: all passed" || { echo "test_one_tests: $fails failed"; exit 1; }
