# ubicraft

> **Speculative -- 15-Year Horizon (2026-2041). Intrinsically optimistic: Fuck p(doom), we do p(utopia).**

`ubicraft` is a pure-Rust desktop workbench, macroeconomic transition simulator, and AI advisor for the post-work era: the coming 15 years in which cheap, capable robots of all sizes and frontier AI make paid human labor increasingly optional.

It models how Universal Basic Income (UBI) and Universal High Income (UHI) can be introduced gradually, stress-tests inflation and psychological objections against historical leisure-class parallels, contrasts Western and PRC rollout mechanisms, and compares pre-AI utopias with science-fiction post-work equilibria.

**Last reviewed:** 2026-12-26

## Feature Matrix

| Area | Status | Notes |
|---|---|---|
| 15-year UBI/UHI transition simulator (`ubicraft-core`) | Implemented | Wage-replacement vs. top-up inflation, bot deployment curve, 6 scenario presets (incl. Global South Leapfrog vs. Sink), Markdown/JSON brief export |
| Native 15-year trajectory chart (`ubicraft-app`) | Implemented | Multi-series `egui::Painter` chart with UHI=200 threshold line in Light and Dark themes |
| Utopia, Sci-Fi & Post-Work Meaning Lab (`ubicraft-core`) | Implemented | 7 pre-AI utopias, 5 sci-fi equilibria, 5 post-work meaning pillars |
| West vs. PRC rollout, Global South & objections (`ubicraft-core`) | Implemented | NIT, Alaska/sovereign dividends, `e-CNY`, India/Nigeria uplift-vs-sink with PRC solar/batteries/DPI, historical leisure classes |
| MCP stdio server (`ubicraft-mcp`) | Implemented | 9 tools + `resources/list`, `resources/read`, `ubicraft_skill_read` |
| Bundled advisor skill (`skills/ubicraft-advisor/SKILL.md`) | Implemented | Compiled into binary via `include_str!` and rendered in Help > Bundled Skills |
| Live LLM discovery, 2-pane Settings & Chat dock (`ubicraft-app`) | Implemented | Ollama/LM Studio discovery, Gemini/OpenAI-Compat/Anthropic BYOK, bounded right dock (`Ctrl+J`), Settings (`Ctrl+,`), MCP Coop card |
| Craft Menu Bar, Command Palette & 9-tab Help Center (`ubicraft-app`) | Implemented | `File`/`Edit`/`View`/`Scenarios`/`Window`/`Help` (11 items), `Ctrl+Shift+P` Command Palette, `F1` Shortcuts, 7-section `HELP.md` + Skills + Project Docs, HiDPI `set_zoom_factor` + 16px body font |
| i18n (`craft-i18n`, `en`/`de`/`en-XA`/`ar-XB`) | Implemented | Stable `@id` catalogs under `i18n/`, verified by `craft-gates` |
| `craft-biz-ui` 11-palette skins & multi-round in-chat tool calls | Planned | Tier 2 milestone (see [PRD.md](PRD.md) section 4) |

## Quick Start

```powershell
# Launch desktop app (Windows)
.\start.ps1

# Launch MCP stdio server
.\start.ps1 -Mcp

# Run headless smoke test
.\start.ps1 -Smoke

# Run tests and Craft quality gates
just test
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
