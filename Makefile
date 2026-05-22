# Variables
CARGO = cargo
DIESEL = diesel

.PHONY: help
help: ## Display this help message
	@echo "\033[1;34m=== Axum Diesel Real-World Project Commands ===\033[0m"
	@echo "Usage: make [target]"
	@echo ""
	@echo "\033[1;33mDevelopment:\033[0m"
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / && !/db-/ {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)
	@echo ""
	@echo "\033[1;33mDatabase (Diesel):\033[0m"
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / && /db-/ {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

.PHONY: dev
dev: ## Run development server with auto-reload (cargo-watch)
	@lsof -ti tcp:$${APP_PORT:-8000} | xargs kill -9 2>/dev/null; $(CARGO) watch -x run

.PHONY: run
run: ## Run the application (no auto-reload)
	$(CARGO) run

.PHONY: build
build: ## Build the application in debug mode
	$(CARGO) build

.PHONY: release
release: ## Build the application in release mode
	$(CARGO) build --release

.PHONY: test
test: ## Run tests (uses cargo-nextest if available)
	@if command -v cargo-nextest >/dev/null 2>&1; then \
		$(CARGO) nextest run; \
	else \
		$(CARGO) test; \
	fi

.PHONY: test-update
test-update: ## Run tests and automatically update insta snapshots
	INSTA_UPDATE=always $(MAKE) test


.PHONY: fmt
fmt: ## Format source code using rustfmt
	$(CARGO) fmt --all

.PHONY: fmt-check
fmt-check: ## Check code formatting without applying changes
	$(CARGO) fmt --all -- --check

.PHONY: lint
lint: ## Lint the codebase using Clippy
	$(CARGO) clippy --all-targets --all-features -- -D warnings

.PHONY: lint-fix
lint-fix: ## Lint and automatically fix Clippy warnings/errors where possible
	$(CARGO) clippy --fix --allow-dirty --allow-staged --all-targets --all-features -- -D warnings

.PHONY: outdated
outdated: ## Check for outdated dependencies in Cargo.toml (direct only)
	$(CARGO) outdated -d 1

.PHONY: update
update: ## Update dependencies in Cargo.lock
	$(CARGO) update

# Best practice workflow for upgrading dependencies:
#   1. Preview changes (dry-run):   make upgrade-dry
#   2. Apply upgrades to Cargo.toml: make upgrade
#   3. Compile and adapt code:      make build   (or make lint)
#   4. Run tests to verify:         make test
# Alternatively, run 'make upgrade-verify' to run steps 2-4 automatically.

.PHONY: upgrade-dry
upgrade-dry: ## Preview dependency upgrades in Cargo.toml without modifying (dry-run)
	$(CARGO) upgrade --incompatible --dry-run

.PHONY: upgrade
upgrade: ## Upgrade dependency requirements in Cargo.toml to latest (like ncu -u)
	$(CARGO) upgrade --incompatible

.PHONY: upgrade-verify
upgrade-verify: upgrade build test ## Run upgrade, build, and test sequentially to verify changes

.PHONY: clean
clean: ## Clean build artifacts
	$(CARGO) clean

.PHONY: db-setup
db-setup: ## Set up database and run migrations
	$(DIESEL) setup

.PHONY: db-migrate
db-migrate: ## Run pending database migrations
	$(DIESEL) migration run

.PHONY: db-rollback
db-rollback: ## Revert the last database migration
	$(DIESEL) migration revert

.PHONY: db-redo
db-redo: ## Redo the last database migration
	$(DIESEL) migration redo

.PHONY: db-pending
db-pending: ## Check for pending migrations
	$(DIESEL) migration pending
