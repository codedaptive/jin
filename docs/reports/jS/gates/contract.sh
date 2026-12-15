#!/bin/bash
set -u
D=$(cat "$CARGO_TARGET_DIR/js-dir")
while [ ! -f "$D/refresh.exit" ]; do sleep 5; done
export CJIN_BIN="$CARGO_TARGET_DIR/cjin-state/runner/cjin-contract" CJIN_STATE_DIR="$CARGO_TARGET_DIR/cjin-state" CJIN_CONFIG="$D/$1.toml"
export CARGO_HOME=$HOME/.cargo RUSTUP_HOME=$HOME/.rustup
mkdir -p "$CJIN_STATE_DIR/runner"
cp "$CARGO_TARGET_DIR/release/cjin" "$CJIN_BIN"
run_proof() {
  "$CARGO_TARGET_DIR/release/cjin" prove "$@" > "$D/$name-$n.log" 2>&1
  code=$?
  echo "$name $n $code $(tail -1 "$D/$name-$n.log" | cut -c1-160)" | tee -a "$D/gates.txt"
}
name=$1
n=0
while :; do
 n=$((n+1))
 run_proof --record
 [ "$code" = 5 ] || break
done
n=prove
run_proof
