# ubicraft -- Known Gaps

**Last reviewed:** 2026-12-26

- [2026-12-26] `craft-biz-ui` full 11-palette skinning and 7-tab Help Center remain planned for Tier 2 (v0.1 ships 4 built-in high-contrast skins, Light/Dark toggle, and a 3-tab Help Center with embedded `HELP.md` and `SKILL.md` so fresh-clone CI stays free of sibling path dependencies).
- [2026-12-26] Native multi-round tool-calling loop inside the in-app chat dock is planned for Tier 2; v0.1 injects live simulator state and `ubicraft-advisor` skill into the preprompt and exposes all 8 tools over MCP.
- [2026-12-26] German (`de`) translations are initial machine drafts (`machine, unreviewed`) and require human review before v1.0.
- [2026-12-26] `cargo-llvm-cov` is not installed on the local host; coverage gate is skipped in `craft-gates.toml` until installed.
