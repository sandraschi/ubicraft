set shell := ["pwsh", "-NoProfile", "-Command"]

default:
    @just --list

test:
    cargo test --workspace

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

gates:
    uv run python D:\Dev\repos\mcp-central-docs\scripts\craft-gates.py all --app-root .

smoke:
    cargo run -p ubicraft-app -- --smoke-test

mcp:
    cargo run -p ubicraft-mcp
