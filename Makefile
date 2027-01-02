# ==============================================================
# huis — dev environment
# ==============================================================

COMPOSE := docker compose

.DEFAULT_GOAL := help
.PHONY: help check dev demo migrate test lint fmt image db/up db/down db/logs db/psql db/reset

help: ## Show this help
	@grep -E '^[a-zA-Z_/-]+:.*?## ' $(MAKEFILE_LIST) | \
	  awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-12s\033[0m %s\n", $$1, $$2}'

check: ## Check required tools and versions
	@for t in rustc cargo laravel node docker; do \
	  command -v $$t >/dev/null || echo "MISSING: $$t"; \
	done
	@rustc --version; laravel --version; node --version; docker --version

# --------------------------------------------------------------
# App
# --------------------------------------------------------------
dev: migrate ## Start Postgres, run pending migrations, start app (server, queue worker, Vite)
	laravel dev

demo: migrate ## Add the demo household (bud.spencer@huis.lu / password), start app
	laravel db:seed demo
	laravel dev

migrate: db/up ## Run database migrations
	laravel migrate

test: db/up ## Run all tests (Rust + frontend type check)
	cargo test
	npm run types:check

fmt: ## Format Rust and frontend code in place
	cargo fmt
	npm run check:fix

lint: ## Lint and format checks, same as CI
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	npm run check

image: ## Build the production Docker image (huis-app:local)
	docker build -t huis-app:local .

# --------------------------------------------------------------
# Database (Postgres via docker compose)
# --------------------------------------------------------------
db/up: ## Start Postgres and wait until healthy
	$(COMPOSE) up -d --wait db

db/down: ## Stop Postgres (data is kept)
	$(COMPOSE) down

db/logs: ## Follow Postgres logs
	$(COMPOSE) logs -f db

db/psql: ## Open a psql shell
	$(COMPOSE) exec db sh -c 'psql -U "$$POSTGRES_USER" -d "$$POSTGRES_DB"'

db/reset: ## DESTRUCTIVE: delete the Postgres data volume
	@read -p "Delete all local Postgres data? [y/N] " a; [ "$$a" = "y" ] && $(COMPOSE) down -v || echo "aborted"
