# ubicraft -- Development & Shared Crate Pins

**Last reviewed:** 2026-12-26

## Shared Crate Pins

All shared crates follow `mcp-central-docs/standards/rust-artcraft/CRAFT_SHARED_CRATES.md`:

| Crate | Source | Rev | Purpose |
|---|---|---|---|
| `craft-i18n` | `https://github.com/storytold/craft-libs` | `249a41bd9306a1b34330ac94e596a1a8b881378a` | Locale negotiation, `@id` catalogs, CLDR plurals, bidi isolation |
| `craft-i18n-build` | `https://github.com/storytold/craft-libs` | `249a41bd9306a1b34330ac94e596a1a8b881378a` | Compile-time catalog embedding from `build.rs` |

## Quality Gates

Run the full verification loop before every push:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
just gates
```
