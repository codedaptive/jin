#!/bin/sh
# test_one.sh DIR GROUP: the tests of one crate, source module, test target or test target module in one of the
# three test groups.
#   unit         the library's tests (--lib), minus any `integration` module inside them. The default.
#   integration  the library's `integration::` modules, then every test target in tests/ except `validation`.
#   validation   the crate's `validation` test target (tests/validation/main.rs), in release.
# DIR=crates/<crate>/src/<a>/<b> gives libtest the name filter a::b::, matched as a substring (unit only: the
# module run skips `integration::`, so run a module's `integration::` tests with DIR=crates/<crate>
# GROUP=integration).
# DIR=crates/<crate>/tests runs the integration targets (GROUP=validation: the validation target);
# DIR=crates/<crate>/tests/<target> runs that target, and tests/validation runs in release like GROUP=validation.
# DIR=crates/<crate>/tests/<target>/<a>/<b>.rs (or <a>/<b>/mod.rs) runs only that target's tests whose full name
# starts with a::b::, listed first and run with --exact; none exits 2. A validation module runs in release, one
# test at a time. main.rs, a top-level mod.rs or a folder inside a target is refused. LIST=1 prints `--test
# <target>` and the selected names instead of running them.
# The crate is selected by its manifest's path, never by package name: a dependency may share the name (Tensile's
# procio and Temperare's, both `procio`).
# CARGO (default cargo) and CARGO_TEST_ARGS come from the environment. A bare CARGO_TEST_ARGS name replaces a module's
# filter; dash arguments are appended. Arguments after a `--` in CARGO_TEST_ARGS reach libtest beside the group filter.
set -u
dir=${1:-}
group=${2:-unit}
cargo=${CARGO:-cargo}
args=${CARGO_TEST_ARGS:-}
tier=${TIER:-}
list=${LIST:-}

case "$group" in unit|integration|validation) ;; *) echo "test-one: GROUP must be unit, integration or validation"; exit 2 ;; esac
case "$tier" in ""|zit|rit) ;; *) echo "test-one: TIER must be zit or rit (unset runs every integration target)"; exit 2 ;; esac
case "$dir" in crates/?*) ;; "") echo "test-one: set DIR"; exit 2 ;; *) echo "test-one: DIR must start with crates/"; exit 2 ;; esac

d=$(printf '%s\n' "$dir" | sed 's|//*|/|g'); d=${d%/}; p=${d#crates/}; p=${p%%/*}; rest=${d#crates/$p}; root=crates/$p
case "$rest" in /tests/*/*) ;; /tests/?*.rs) rest=${rest%.rs} ;; esac

case "$rest" in
    /tests/*/*)
        path=${rest#/tests/}; target=${path%%/*}; sub=${path#*/}
        if [ "$sub" = main.rs ] || [ "$sub" = mod.rs ] || [ "${sub%.rs}" = "$sub" ]; then
            echo "test-one: DIR must name a test target, not a file inside one; use DIR=$root/tests/$target"; exit 2
        fi
        sub=${sub%.rs}; module=$(printf '%s\n' "${sub%/mod}" | sed 's|/|::|g') ;;
esac
needs_bin=""
case "$p" in
    cjin-acceptance) needs_bin=1 ;;
    cjin-store-contract) case "$group$rest" in validation*|*/tests/validation|*/tests/validation/*) needs_bin=1 ;; esac ;;
esac
if [ -n "$needs_bin" ] && [ -z "${CJIN_BIN:-}" ] && [ -z "$list" ]; then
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

case " $args " in *" -- "*) sep="" ;; *) sep="--" ;; esac

target_levels() {
    case "$1" in */main.rs) files=$(find "${1%/main.rs}" -name '*.rs' | sort) ;; *) files=$1 ;; esac
    for g in $files; do
        sed -n '1s|^// codechi:test \([a-z]*\).*|\1|p' "$g"
    done | sort -u | tr '\n' ' '
}

in_tier() {
    [ -n "$tier" ] || return 0
    levels=$(target_levels "$1")
    [ -n "$levels" ] || return 0
    case "$tier" in
        rit) case " $levels" in *" rit "*) return 0 ;; esac; return 1 ;;
        zit) [ "$levels" != "rit " ] ;;
    esac
}

integration_targets() {
    for f in "$root"/tests/*.rs "$root"/tests/*/main.rs; do
        [ -f "$f" ] || continue
        case "$f" in */main.rs) t=${f%/main.rs}; t=${t##*/} ;; *) t=${f##*/}; t=${t%.rs} ;; esac
        [ "$t" = validation ] && continue
        in_tier "$f" && printf ' --test %s' "$t"
    done
}

run_targets() {
    if [ -n "$list" ]; then printf '%s\n' "$1" | sed 's/ --test / /g' | tr ' ' '\n' | sed '/^$/d'; return 0; fi
    $cargo test --manifest-path "$root/Cargo.toml" $1 $args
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
    if has_lib && [ "$tier" != rit ]; then
        if [ -n "$list" ]; then echo "lib integration::"
        else $cargo test --manifest-path "$root/Cargo.toml" --lib $args $sep integration:: || rc=1; fi
    fi
    targets=$(integration_targets)
    if [ -n "$targets" ]; then run_targets "$targets" || rc=1; fi
    return $rc
}

run_validation() {
    [ -f "$root/tests/validation/main.rs" ] || { echo "test-one: $p has no validation target"; return 0; }
    $cargo test --manifest-path "$root/Cargo.toml" --release --test validation $args $sep --test-threads=1
}

run_target_module() {
    rel=; threads=
    if [ "$target" = validation ]; then rel=--release; threads=--test-threads=1; fi
    listing=$($cargo test --manifest-path "$root/Cargo.toml" $rel --test "$target" $args $sep --list --format terse) || {
        echo "test-one: listing --test $target failed"; return 1
    }
    while IFS= read -r line; do
        case "$line" in "$module"::*': test') set -- "$@" "${line%: test}" ;; esac
    done <<EOF
$listing
EOF
    [ "$#" -gt 0 ] || { echo "test-one: --test $target has no tests in module $module"; return 2; }
    if [ -n "$list" ]; then printf '%s\n' "--test $target" "$@"; return 0; fi
    $cargo test --manifest-path "$root/Cargo.toml" $rel --test "$target" $args $sep --exact "$@" $threads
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
            [ -n "$targets" ] || { echo "test-one: $p has no integration targets${tier:+ at tier $tier}"; exit 0; }
            run_targets "$targets"
        fi ;;
    /tests/validation) run_validation ;;
    /tests/*/*) run_target_module ;;
    /tests/*) $cargo test --manifest-path "$root/Cargo.toml" --test "${rest##*/}" $args ;;
    *) echo "test-one: DIR must name a crate, source module, or test target"; exit 2 ;;
esac
