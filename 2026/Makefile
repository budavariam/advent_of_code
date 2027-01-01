# Usage:
#   make init DAY=01_1
#   make edit DAY=01_1           # input.txt, main.rs, main_tests.rs in nvim tabs
#   make run DAY=01_1 [PROD=1]   # DAY optional: defaults to latest
#   make test DAY=01_1 [EX=1-3]  # DAY optional: defaults to latest; EX: 2, 1-3, 1,4-5
#   make cleanup                 # cleans the whole year
#   make fmt|lint|validate [DAY=01_1] [FIX=1]  # DAY optional: whole year; FIX=1 applies suggested fixes

DAY ?=
EX ?=
PROD ?=
FIX ?=

day_num = $(word 1,$(subst _, ,$(DAY)))
day_part = $(word 2,$(subst _, ,$(DAY)))
# Per-day crate when DAY is set, whole year otherwise.
fmt_scope = $(if $(DAY),-p d$(DAY),--all)
lint_scope = $(if $(DAY),-p d$(DAY),--workspace)
# FIX=1: rustfmt rewrites instead of --check; clippy applies machine-applicable suggestions.
fmt_check = $(if $(FIX),,--check)
clippy_fix = $(if $(FIX),--fix --allow-dirty --allow-staged)

.DEFAULT_GOAL := help
.PHONY: help init edit run test cleanup fmt lint validate

help: ## Show available targets
	@printf "\033[1mUsage:\033[0m make \033[36m<target>\033[0m [\033[33mDAY=01_1\033[0m] [\033[33mPROD=1\033[0m]\n\n"
	@awk 'BEGIN {FS = ":.*## "} /^[a-z]+:.*## / {printf "  \033[36m%-10s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

init: ## Create a day crate (DAY=01_1 required)
	@test -n "$(DAY)" || { echo "Usage: make init DAY=01_1" >&2; exit 2; }
	./init.sh $(day_num) $(day_part)

edit: ## Open input, main and tests in nvim tabs (DAY=01_1 required)
	@test -n "$(DAY)" || { echo "Usage: make edit DAY=01_1" >&2; exit 2; }
	@test -d "$(DAY)" || { echo "Folder not found: $(DAY) (run: make init DAY=$(DAY))" >&2; exit 1; }
	nvim -p $(DAY)/input.txt $(DAY)/src/main.rs $(DAY)/src/main_tests.rs

run: ## Run a solution (DAY optional: latest; PROD=1 for release)
	./start.sh $(DAY) $(if $(PROD),--prod)

test: ## Test a solution (DAY optional: latest; EX=1-3 selects examples)
	./test.sh "$(DAY)" "$(EX)"

cleanup: ## Clean build output for the whole year
	./cleanup.sh

fmt: ## Format code (DAY optional: whole year)
	cargo fmt $(fmt_scope)

lint: ## Clippy, warnings as errors (DAY optional: whole year; FIX=1 applies fixes)
	cargo clippy $(lint_scope) --all-targets $(clippy_fix) -- -D warnings

validate: ## Check formatting and clippy (DAY optional: whole year; FIX=1 applies fixes)
	cargo fmt $(fmt_scope) $(fmt_check)
	cargo clippy $(lint_scope) --all-targets $(clippy_fix) -- -D warnings
