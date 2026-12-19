# Jin workspace targets: test-one, test-group, check, test, accept and script-test (mortar's, 2026-11-20). A make
# file named in MAKEFILES may add its own targets beside them.
CARGO ?= cargo
.PHONY: test-one test-group check test accept script-test

# Three test groups: GROUP=unit (default), integration or validation; scripts/test_one.sh says what each runs.
GROUP ?= unit
test-one:
	@CARGO="$(CARGO)" CARGO_TEST_ARGS="$(CARGO_TEST_ARGS)" sh "$(CURDIR)/scripts/test_one.sh" "$(DIR)" "$(GROUP)"

test-group:
	@rc=0; for d in crates/*/; do [ -f "$$d/Cargo.toml" ] || continue; \
	  CARGO="$(CARGO)" sh "$(CURDIR)/scripts/test_one.sh" "$${d%/}" "$(GROUP)" || rc=1; \
	done; exit $$rc

check:
	$(CARGO) check --workspace --all-targets

# Checks test_one.sh's path handling (scripts/test_one_tests.sh); calls no cargo and runs no test.
script-test:
	@sh "$(CURDIR)/scripts/test_one_tests.sh"

test:
	@$(MAKE) --no-print-directory test-group GROUP=$(GROUP)

accept:
	$(CARGO) build --release -p cjin
	@mkdir -p "$(CURDIR)/crates/cjin-acceptance/target/fixtures"
	@CJIN_BIN="$${CARGO_TARGET_DIR:-$(CURDIR)/target}/release/cjin" $(MAKE) --no-print-directory test-one DIR=crates/cjin-acceptance GROUP=integration

ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif
