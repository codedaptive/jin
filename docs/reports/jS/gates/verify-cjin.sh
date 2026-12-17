set -eu
D=$(cat "$CARGO_TARGET_DIR/js-dir")
while ! grep -q '^acceptance-final prove ' "$D/gates.txt"; do sleep 5; done
sed '/^\[feedback\]/a\
per_case = ["crates/cjin/tests/json/python.rs"]
' "$D/cjin.toml" > "$D/isolated.toml"
bash "$D/gate.sh" isolated
cp "$D/cjin.toml" "$D/clean-cjin.toml"
sed 's@runner/cjin"@runner/cjin-verified"@' "$D/gate.sh" > "$D/clean-gate.sh"
CJIN_RECORD_JOBS=2 bash "$D/clean-gate.sh" clean-cjin
