set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

python := if os() == "windows" { "python" } else { "python3" }

# List available commands.
default:
    @just --list

# Install the pinned RustJX CLI and frontend dependencies.
setup: tools deps

# Install the RustJX CLI version used by release CI.
tools:
    cargo install cargo-rustjx --version 0.3.0 --locked

# Install frontend dependencies from the npm lockfile.
deps:
    npm ci

# Build frontend assets and run the local development server.
dev:
    cargo rustjx dev

# Bundle frontend assets and build the standalone release executable.
build:
    cargo rustjx build

# Run the release server using the current generated frontend assets.
run: assets
    cargo run --release --locked --bin rustjx-blog

# Format Rust source files.
fmt:
    cargo fmt --all

# Check Rust formatting without editing files.
fmt-check:
    cargo fmt --all -- --check

# Type-check the frontend and check all Rust targets.
check: assets
    cargo rustjx check
    cargo check --locked --all-targets

# Run Clippy with warnings treated as errors.
lint: assets
    cargo clippy --locked --all-targets -- -D warnings

# Run the Rust tests; accepts an optional filter or Cargo test flags.
test *args: assets
    cargo test --locked {{ args }}

# Run formatting, TypeScript, Clippy, and test checks.
verify: fmt-check check lint test

# Preview the static documentation at http://127.0.0.1:8000 (Python 3).
docs port="8000":
    {{ python }} -m http.server {{ quote(port) }} --bind 127.0.0.1 --directory docs

[private]
assets:
    @{{ if path_exists("dist/assets.rs") == "true" { "echo Using generated RustJX assets" } else { "cargo rustjx build" } }}
