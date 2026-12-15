#!/bin/bash
set -u
export CJIN_CONFIG=$PWD/$1.toml CJIN_STATE_DIR=$PWD/$1-$2-state CJIN_RECORD_JOBS=12
out=$PWD/$1-$2
bin="$CARGO_TARGET_DIR/cjin-208"
if [ "$2" != old ]; then bin=$CARGO_TARGET_DIR/release/cjin; fi
cd "$1"
start=$(date +%s)
n=0
while :; do
 n=$((n+1))
 "$bin" prove --record > "$out-$n.log" 2>&1; code=$?
 echo "$n $code $(($(date +%s)-start))s $(tail -1 "$out-$n.log")" | tee -a "$out.txt"
 [ $code = 5 ] || break
done
du -k "$CJIN_STATE_DIR"/*.db* >> "$out.txt"
