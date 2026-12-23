# Build, test, install and release Xtractor on this Mac. `make` lists the commands.
# `make check` runs what .github/workflows/ci.yml runs; keep the two alike.

# Norwegian is read from macOS 26 on, so only a newer Mac must read it (as in ci.yml).
MACOS := $(shell sw_vers -productVersion | cut -d. -f1)
MUST_READ := $(shell [ "$(MACOS)" -ge 26 ] && echo en-US,nb-NO || echo en-US)

.DEFAULT_GOAL := help
.NOTPARALLEL:
.PHONY: help deps dev build test lint audit check install package licenses version release

help: ## List these commands
	@awk -F ':.*## ' '/^[a-z]+:.*## / { printf "  make %-10s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

deps:
	pnpm install --frozen-lockfile

dev: deps ## Run the app from source, reloading on changes
	pnpm tauri dev

# Also writes dist/, which the Rust build embeds.
build: deps ## Type-check and build the windows' pages
	pnpm build

test: build ## Run the tests
	cd src-tauri && XTRACTOR_MUST_READ=$(MUST_READ) cargo test

lint: build ## Check formatting, Rust lints, workflows and shell scripts
	cd src-tauri && cargo fmt --check
	cd src-tauri && cargo clippy --all-targets -- -D warnings
	@command -v actionlint >/dev/null && command -v shellcheck >/dev/null || { echo "needs actionlint and shellcheck: brew install actionlint shellcheck" >&2; exit 1; }
	actionlint
	shellcheck scripts/*.sh site/install.sh

audit: ## Check the dependencies' licences and security advisories
	@command -v cargo-deny >/dev/null || { echo "needs cargo-deny: brew install cargo-deny" >&2; exit 1; }
	cd src-tauri && cargo deny check
	pnpm audit

check: lint test audit ## Run everything GitHub checks, on this Mac

install: ## Build the app, put it in Applications and open it
	scripts/install.sh

package: ## Build the signed Xtractor.zip, without publishing it
	scripts/package.sh

licenses: ## Write THIRD_PARTY_LICENSES.md, the crate licences a release carries
	scripts/licenses.sh

version: ## Prepare a release: set the version and date its CHANGELOG notes, as in V=0.2.0
	@scripts/version.sh "$(V)"

release: ## Draft the release of the version on main from this Mac (docs/RELEASING.md)
	@scripts/release.sh
