# LifeLine — Lagos emergency blood-matching demo
#
# One-time setup:
#   rustup target add wasm32-unknown-unknown
#   cargo install trunk
#
# Usage:
#   make dev        build the Leptos frontend, then start the actix-web backend
#   make frontend   build only the WASM frontend into frontend/dist
#   make test       run blood-type compatibility unit + property tests
#   make build      build backend (release) + frontend
#   make clean      remove build artifacts

.PHONY: dev frontend test build clean sidecar tauri tauri-dev pg-up pg-down run-pg serve

dev: frontend
	cargo run

frontend:
	cd frontend && trunk build

test:
	cargo test --workspace

build: frontend
	cargo build --release

clean:
	rm -rf frontend/dist frontend/target target

# --- Track B: Tauri 2 desktop client -------------------------------------
# Bundle the actix backend as a Tauri sidecar (needs scripts/prepare-sidecar.sh).
sidecar:
	./scripts/prepare-sidecar.sh

# Build the Tauri desktop app. Uses the Tauri CLI (`tauri`, from
# `npm install -g @tauri-apps/cli@2`) — equivalent to `cargo tauri`.
# Run `make sidecar` first so the backend binary is bundled.
tauri:
	cd src-tauri && tauri build

# Run the Tauri app in dev (backend via beforeDevCommand, UI in a webview).
tauri-dev:
	cd src-tauri && tauri dev

# --- Track B: run with real Postgres + PostGIS (geo-matching) ------------
# Requires Docker for the DB (see docker-compose.yml).
pg-up:
	docker compose up -d postgis

pg-down:
	docker compose down

# Build/run the backend against Postgres + PostGIS (applies migrations on start).
run-pg:
	cargo run --features postgres

.PHONY: serve

serve:
	cargo run
