# ubicraft

> **Speculative -- 15-Year Horizon (2026-2041). Intrinsically optimistic: Fuck p(doom), we do p(utopia).**

`ubicraft` is a pure-Rust desktop workbench, macroeconomic transition simulator, and AI advisor for the post-work era: the coming 15 years in which cheap, capable robots of all sizes and frontier AI make paid human labor increasingly optional.

It models how Universal Basic Income (UBI) and Universal High Income (UHI) can be introduced gradually, stress-tests inflation and psychological objections against historical leisure-class parallels, contrasts Western and PRC rollout mechanisms, and compares pre-AI utopias with science-fiction post-work equilibria.

**Last reviewed:** 2026-12-26

## Feature Matrix

| Area | Status | Notes |
|---|---|---|
| 15-year UBI/UHI transition simulator (`ubicraft-core`) | Implemented | Wage-replacement vs. top-up inflation, bot deployment curve, funding mix |
| Utopia & Sci-Fi comparator (`ubicraft-core`) | Implemented | 7 pre-AI utopias + 5 sci-fi post-work equilibria |
| West vs. PRC rollout & objections dossier (`ubicraft-core`) | Implemented | NIT, Alaska/sovereign dividends, `e-CNY`, SOE dividends, historical leisure classes |
| MCP stdio server (`ubicraft-mcp`) | Implemented | `initialize`, `tools/list`, `tools/call`, `resources/list`, `resources/read`, `ubicraft_skill_read` |
| Bundled advisor skill (`skills/ubicraft-advisor/SKILL.md`) | Implemented | Compiled into binary via `include_str!` |
| Desktop UI (`ubicraft-app`, egui) | Partial | Welcome 3-3-1, Simulator, Utopias & Sci-Fi, Policy & Objections, `--smoke-test` |
| i18n (`craft-i18n`, `en`/`de`/`en-XA`/`ar-XB`) | Implemented | Stable `@id` catalogs under `i18n/`, verified by `craft-gates` |
| `craft-biz-ui` 11-palette skins & 7-tab Help Center | Planned | Tier 1 milestone (see [PRD.md](PRD.md) section 4) |
| Live LLM discovery, Settings page & in-app chat dock | Planned | Tier 1 milestone (see [PRD.md](PRD.md) section 4) |

## Quick Start

```powershell
# Run all tests
just test

# Run formatting and clippy
just lint

# Run headless UI smoke test
just smoke

# Run MCP stdio server
just mcp

# Run Craft quality gates
just gates
```

## Documentation

- [PRD.md](PRD.md) -- Full product requirements, thesis, utopia comparisons, and Pillar 7 acceptance criteria
- [HELP.md](HELP.md) -- Embedded in-app help text
- [AGENTS.md](AGENTS.md) -- Repo rules and architecture guide for agents
- [docs/commands.md](docs/commands.md) -- Published command & tool catalog
- [docs/i18n.md](docs/i18n.md) -- Locale status and review log
- [docs/gaps.md](docs/gaps.md) -- Known gaps and open work
- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) -- Shared crate pins and build notes
