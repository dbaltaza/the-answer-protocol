.PHONY: all install deps compile build run-server run-client run-client-gui test lint fmt clean

CARGO ?= cargo
SERVER_ADDR ?= 127.0.0.1:4242
WORLD_PATH ?= world/world.json

all: compile

## Install / fetch workspace dependencies (and rustup components if rustup is present)
install: deps

deps:
	@command -v rustup >/dev/null 2>&1 && rustup component add rustfmt clippy || true
	$(CARGO) fetch

## Compile all workspace crates
compile:
	$(CARGO) build --workspace

build: compile

## Run the TCP server
run-server:
	$(CARGO) run -p tap-server -- $(SERVER_ADDR) $(WORLD_PATH)

## Run the CLI client
run-client:
	$(CARGO) run -p tap-cli -- $(SERVER_ADDR)

## Run the GUI client
run-client-gui:
	$(CARGO) run -p tap-gui -- $(SERVER_ADDR)

## Run unit and integration tests
test:
	$(CARGO) test --workspace
	python3 -m unittest discover -s tests/server -p 'test_*.py'

## Lint and format check
lint:
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt:
	$(CARGO) fmt --all

## Remove build artifacts
clean:
	$(CARGO) clean
