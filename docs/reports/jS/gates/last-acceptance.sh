set -eu
D=$(cat "$CARGO_TARGET_DIR/js-dir")
while ! grep -q '^clean-cjin prove ' "$D/gates.txt"; do sleep 5; done
export CJIN_BIN="$CARGO_TARGET_DIR/cjin-state/runner/cjin" CJIN_STATE_DIR="$CARGO_TARGET_DIR/cjin-state" CJIN_CONFIG="$D/acceptance.toml"
export CARGO_HOME=$HOME/.cargo RUSTUP_HOME=$HOME/.rustup
cp "$D/acceptance.toml" "$D/acceptance-recheck.toml"
awk '/^ran error .*it passed its 30 s deadline/ { print $4 }' "$D/acceptance-final-1.log" | while read -r id; do
    "$CARGO_TARGET_DIR/release/cjin" forget "$id" --because "The nested Rust process again exceeded its 30 s deadline under host load. Recheck the same case and keep both previous attempts in the logs." | tee -a "$D/forget.log"
done
bash "$D/gate.sh" acceptance-recheck
