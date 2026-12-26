# ubicraft Help

## Get Started

`ubicraft` is a speculative workbench for the 2026-2041 transition to robot-enabled abundance (p(utopia)).
Start on the Welcome screen and pick one of the three starter cards:

1. **Run 15-Year Simulator** -- compare wage-replacement UBI against top-up UBI and Universal High Income (UHI).
2. **Compare Utopias & Sci-Fi** -- inspect why pre-AI utopias missed cheap robotics and how sci-fi models post-work life.
3. **Explore Policy & Objections** -- compare Western vs. PRC rollout mechanisms and historical leisure-class parallels.

## Functions

- **Transition Simulator:** Adjust bot deployment, funding mix, transfer mode, and supply elasticity to inspect inflation pressure, fiscal balance, and household purchasing power.
- **Utopias & Sci-Fi Comparator:** Side-by-side table of 7 classical utopias and 5 sci-fi post-work equilibria (*Star Trek*, *The Culture*, *WALL-E*, *The Machine Stops*, *Last and First Men*).
- **Policy Atlas & Objections:** Compare Western tax/dividend mechanisms with PRC SOE/`e-CNY`/`dibao` levers, plus inflation and psychological objections.

## Usage (GUI / CLI / MCP)

- GUI: `cargo run -p ubicraft-app` (use `Ctrl+mouse wheel` to zoom, toggle Light/Dark theme in the top bar).
- Headless smoke test: `cargo run -p ubicraft-app -- --smoke-test`.
- MCP stdio server: `cargo run -p ubicraft-mcp`.

## Pitfalls and Safety

- All economic projections in `ubicraft` are **speculative educational models**, not financial, tax, or investment advice.
- Pure wage-replacement models assume supply elasticity; physical bottlenecks (urban housing, grid energy) can still drive localized price inflation.
