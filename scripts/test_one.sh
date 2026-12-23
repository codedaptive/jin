#!/bin/sh
# test_one.sh DIR GROUP: the tests of one crate, source module or test target in one of the three test
# groups.
#   unit         the library's tests (--lib), minus any `integration` module inside them. The default.
#   integration  the library's `integration::` modules, then every test target in tests/ except `validation`.
#   validation   the crate's `validation` test target (tests/validation/main.rs), in release.
# DIR=crates/<crate>/src/<a>/<b> gives libtest the name filter a::b::, matched as a substring (unit only: the
# module run skips `integration::`, so run a module's `integration::` tests with DIR=crates/<crate>
# GROUP=integration).
# DIR=crates/<crate>/tests runs the integration targets (GROUP=validation: the validation target);
# DIR=crates/<crate>/tests/<target> runs that target, and tests/validation runs in release like GROUP=validation.
# The crate is selected by its manifest's path, never by package name: a dependency may share the name (Tensile's
# procio and Temperare's, both `procio`).
# CARGO (default cargo) and CARGO_TEST_ARGS come from the environment. A bare CARGO_TEST_ARGS name replaces a module's
# filter; dash arguments are appended. Arguments after a `--` in CARGO_TEST_ARGS reach libtest beside the group filter.
set -u
dir=${1:-}
group=${2:-unit}
cargo=${CARGO:-cargo}
args=${CARGO_TEST_ARGS:-}

case "$group" in unit|integration|validation) ;; *) echo "test-one: GROUP must be unit, integration or validation"; exit 2 ;; esac
case "$dir" in crates/?*) ;; "") echo "test-one: set DIR"; exit 2 ;; *) echo "test-one: DIR must start with crates/"; exit 2 ;; esac

d=$(printf '%s\n' "$dir" | sed 's|//*|/|g'); d=${d%/}; p=${d#crates/}; p=${p%%/*}; rest=${d#crates/$p}; root=crates/$p

needs_bin=""
case "$p" in
    cjin-acceptance) needs_bin=1 ;;
    cjin-store-contract) case "$group$rest" in validation*|*/tests/validation) needs_bin=1 ;; esac ;;
esac
if [ -n "$needs_bin" ] && [ -z "${CJIN_BIN:-}" ]; then
    $cargo build --release --manifest-path crates/cjin/Cargo.toml --bin cjin || exit 1
    CJIN_BIN=""
    for t in ${CARGO_TARGET_DIR:+"$CARGO_TARGET_DIR"} "$(pwd)/cargo-target" "$(pwd)/target"; do
        b="$t/release/cjin"
        [ -f "$b" ] || [ -f "$b.exe" ] || continue
        [ -f "$b" ] || b="$b.exe"
        if [ -z "$CJIN_BIN" ] || [ "$b" -nt "$CJIN_BIN" ]; then CJIN_BIN=$b; fi
    done
    [ -n "$CJIN_BIN" ] || { echo "test-one: the release build left no cjin under CARGO_TARGET_DIR, cargo-target or target"; exit 1; }
    export CJIN_BIN
fi

# libtest arguments go after one `--`: reuse the caller's when CARGO_TEST_ARGS has one.
case " $args " in *" -- "*) sep="" ;; *) sep="--" ;; esac

# The test targets cargo discovers in tests/: each tests/<t>.rs and tests/<t>/main.rs, minus validation.
integration_targets() {
    for f in "$root"/tests/*.rs "$root"/tests/*/main.rs; do
        [ -f "$f" ] || continue
        case "$f" in */main.rs) t=${f%/main.rs}; t=${t##*/} ;; *) t=${f##*/}; t=${t%.rs} ;; esac
        [ "$t" = validation ] || printf ' --test %s' "$t"
    done
}

has_lib() { [ -f "$root/src/lib.rs" ]; }
has_bin() { [ -f "$root/src/main.rs" ] || [ -d "$root/src/bin" ]; }

run_unit() {
    has_lib || has_bin || { echo "test-one: $p has no library or binary, so no unit tests"; return 0; }
    kinds=""
    case " $args " in *" --lib "*) ;; *) has_lib && kinds="--lib" ;; esac
    case " $args " in *" --bins "*) ;; *) has_bin && kinds="$kinds --bins" ;; esac
    $cargo test --manifest-path "$root/Cargo.toml" $kinds $args $sep --skip integration::
}

run_integration() {
    rc=0
    if has_lib; then $cargo test --manifest-path "$root/Cargo.toml" --lib $args $sep integration:: || rc=1; fi
    targets=$(integration_targets)
    if [ -n "$targets" ]; then $cargo test --manifest-path "$root/Cargo.toml" $targets $args || rc=1; fi
    return $rc
}

run_validation() {
    [ -f "$root/tests/validation/main.rs" ] || { echo "test-one: $p has no validation target"; return 0; }
    $cargo test --manifest-path "$root/Cargo.toml" --release --test validation $args $sep --test-threads=1
}

case "$rest" in
    "") "run_$group" ;;
    /src/*)
        [ "$group" = unit ] || { echo "test-one: a source module runs its unit tests only; use DIR=$root GROUP=$group"; exit 2; }
        # The unit run skips every test whose path holds `integration::`, and every test this module filter selects
        # has a segment ending in integration in its path, so the run would skip them all: refuse it.
        case "$rest/" in */*integration/*) echo "test-one: a module path with a segment ending in integration has no unit tests here; use DIR=$root GROUP=integration"; exit 2 ;; esac
        m=$(echo "${rest#/src/}" | sed 's|/|::|g')
        case "$args" in
            ""|-*) $cargo test --manifest-path "$root/Cargo.toml" --lib "$m::" $args $sep --skip integration:: ;;
            *) $cargo test --manifest-path "$root/Cargo.toml" --lib $args $sep --skip integration:: ;;
        esac ;;
    /tests)
        if [ "$group" = validation ]; then run_validation
        else
            targets=$(integration_targets)
            [ -n "$targets" ] || { echo "test-one: $p has no integration targets"; exit 0; }
            $cargo test --manifest-path "$root/Cargo.toml" $targets $args
        fi ;;
    /tests/validation) run_validation ;;
    /tests/*/*) t=${rest#/tests/}; echo "test-one: DIR must name a test target, not a file inside one; use DIR=$root/tests/${t%%/*}"; exit 2 ;;
    /tests/*) $cargo test --manifest-path "$root/Cargo.toml" --test "${rest##*/}" $args ;;
    *) echo "test-one: DIR must name a crate, source module, or test target"; exit 2 ;;
esac
