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


# # Push fs and publish an annotated tag for the version in Cargo.toml.
# add-tag:
#     #!/usr/bin/env bash
#     set -euo pipefail
#     if [[ $(git branch --show-current) != fs || -n $(git status --porcelain) ]]; then
#         echo "Switch to fs and commit your changes before tagging a release." >&2
#         exit 1
#     fi
#     version=$(awk -F '"' '/^version[[:space:]]*=/ { print $2; exit }' Cargo.toml)
#     tag="v$version"
#     if [[ -z "$version" ]] || ! git check-ref-format "refs/tags/$tag"; then
#         echo "No valid release version in Cargo.toml." >&2
#         exit 1
#     fi
#     if git show-ref --verify --quiet "refs/tags/$tag"; then
#         echo "Tag $tag already exists." >&2
#         exit 1
#     fi
#     echo "puuuush"
#     # git push origin fs
#     # git tag -a "$tag" -m "Release $tag"
#     # git push origin "refs/tags/$tag"

# Push fs and tag the version from the committed Cargo.toml.
add-tag:
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ $(git branch --show-current) != fs ]]; then
        echo "Switch to fs before tagging a release." >&2
        exit 1
    fi
    manifest=$(git show HEAD:Cargo.toml)
    version=$(awk -F '"' '/^version[[:space:]]*=/ { print $2; exit }' <<< "$manifest")
    tag="v$version"
    if [[ -z "$version" ]] || ! git check-ref-format "refs/tags/$tag"; then
        echo "No valid release version in Cargo.toml." >&2
        exit 1
    fi
    if git show-ref --verify --quiet "refs/tags/$tag"; then
        echo "Tag $tag already exists." >&2
        exit 1
    fi
    echo "puuuush"
    # git push origin fs
    # git tag -a "$tag" -m "Release $tag"
    # git push origin "refs/tags/$tag"

# Delete a tag from origin and locally; omit VERSION to select with fzf.
remove-tag VERSION="":
    #!/usr/bin/env bash
    set -euo pipefail
    tag={{ quote(VERSION) }}
    if [[ -z "$tag" ]]; then
        if ! command -v fzf >/dev/null; then
            echo "Install fzf or pass a tag, e.g. just remove-tag v0.1.0." >&2
            exit 1
        fi
        if ! tag=$(git tag --sort=v:refname | fzf --prompt="Select tag to remove: "); then
            echo "No tag selected." >&2
            exit 1
        fi
    fi
    echo "unpuuuush"
    # git check-ref-format "refs/tags/$tag"
    # git show-ref --verify --quiet "refs/tags/$tag" || { echo "No local tag $tag." >&2; exit 1; }
    # git push --delete origin "refs/tags/$tag"
    # git tag -d -- "$tag"

[private]
assets:
    @{{ if path_exists("dist/assets.rs") == "true" { "echo Using generated RustJX assets" } else { "cargo rustjx build" } }}
