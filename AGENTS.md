# ubicraft -- Agent Guide

**Last reviewed:** 2026-12-26

## Repo Identity

- **Type:** Pure-Rust ArtCraft desktop app (`ubicraft-core`, `ubicraft-mcp`, `ubicraft-app`)
- **Theme:** Speculative 15-year UBI/UHI transition simulator, policy atlas, utopia/sci-fi comparator, and post-work advisor (intrinsically optimistic: p(utopia)).
- **Parent standards:** `D:\Dev\repos\mcp-central-docs\standards\CRAFT_FLEET_RULES.md`, `RUST_ARTCRAFT_STANDARD.md`, `CRAFT_I18N_STANDARD.md`, `rust-artcraft\CRAFT_QUALITY_GATES.md`, `rust-artcraft\CRAFT_SKILLS_AND_CHAT_STANDARD.md`.

## Architecture Layers

1. `crates/ubicraft-core` (L1): Pure Rust domain models, 15-year UBI/UHI simulator, utopia & sci-fi knowledge base, West vs. PRC rollout models, objections & historical parallels. Zero UI dependencies (`egui`/`eframe` forbidden here).
2. `crates/ubicraft-mcp` (L2): JSON-RPC 2.0 stdio MCP server exposing domain tools, bundled skills (`skills/ubicraft-advisor/SKILL.md`), and CLI commands. Zero UI dependencies.
3. `crates/ubicraft-app` (L3): `eframe`/`egui` desktop application with Welcome 3-3-1 screen, interactive simulator, utopia/sci-fi explorer, policy atlas, `Ctrl+wheel` zoom, Light/Dark themes, and `--smoke-test`.

## Hard Rules

- Single trunk: work on `main`. LF line endings (`.gitattributes`).
- Max 10 files per commit. Never commit `target/`, `dist/`, or binaries.
- No em dash, en dash, or curly quotes anywhere in code, docs, or commits.
- Every UI string is an `@id` row in `i18n/en.tsv` before it is used in `ubicraft-app`.
- Every workspace crate denies `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, and forbids `unsafe_code`.
- Definition of done: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `just gates`.
