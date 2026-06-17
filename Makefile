.PHONY: dev-up dev-down lint test format gateway-run agents-run

# Run local development services (Postgres, Redis, Temporal, Playwright)
dev-up:
	docker compose -f infra/docker/docker-compose.yml up -d

# Stop local development services
dev-down:
	docker compose -f infra/docker/docker-compose.yml down

# Run linter across all components
lint:
	cd backend/gateway && cargo clippy && cargo fmt --check
	cd backend/agents && poetry run ruff check . && poetry run mypy .
	cd ios && swiftlint

# Format codebases
format:
	cd backend/gateway && cargo fmt
	cd backend/agents && poetry run ruff format .
	cd ios && swiftformat .

# Run test suites
test:
	cd backend/gateway && cargo test
	cd backend/agents && poetry run pytest
	cd ios && xcodebuild test -scheme Soar -destination 'platform=iOS Simulator,name=iPhone 15'

# Run Rust API Gateway
gateway-run:
	cd backend/gateway && cargo run

# Run Python Agent Workers
agents-run:
	cd backend/agents && poetry run python -m src.main
