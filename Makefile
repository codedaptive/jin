CARGO ?= cargo
.PHONY: test-one test-group check test accept script-test clean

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
	@CJIN_BIN="$${CARGO_TARGET_DIR:-$(CURDIR)/target}/release/cjin" $(MAKE) --no-print-directory test-one DIR=crates/cjin-acceptance GROUP=validation

clean:
	@c="$$(cd "$(CURDIR)" && pwd -P)" || exit 2; \
	t="$${CARGO_TARGET_DIR:-$(CURDIR)/target}"; \
	case "$$t" in /*) ;; *) t="$(CURDIR)/$$t";; esac; \
	a="$(CURDIR)/crates/cjin-acceptance/target"; \
	for pair in "$$t|target" "$$a|crates/cjin-acceptance/target"; do \
	  f="$${pair%%|*}"; r="$${pair#*|}"; \
	  case "$$f" in *"/./"*|*"/."|*"/../"*|*"/..") echo "make clean: $$f is not a plain path; nothing removed" >&2; exit 2;; esac; \
	  case "$$f" in "$(CURDIR)/$$r"|"$(CURDIR)/$$r/"*) ;; *) echo "make clean: $$f is not this checkout's $$r folder; nothing removed" >&2; exit 2;; esac; \
	  if [ -L "$$f" ]; then echo "make clean: $$f is a symlink; nothing removed" >&2; exit 2; fi; \
	  [ -d "$$f" ] || continue; \
	  p="$$(cd "$$f" && pwd -P)" || exit 2; \
	  case "$$p" in "$$c/$$r"|"$$c/$$r/"*) ;; *) echo "make clean: $$f resolves to $$p, not this checkout's $$r folder; nothing removed" >&2; exit 2;; esac; \
	done; \
	for f in "$$t" "$$a"; do \
	  [ -d "$$f" ] || continue; \
	  $(CARGO) clean --manifest-path "$(CURDIR)/Cargo.toml" --target-dir "$$f" || exit 1; \
	done

ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif
