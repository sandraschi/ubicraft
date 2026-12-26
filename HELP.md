# ubicraft Help

## Get Started

`ubicraft` is a speculative, intrinsically optimistic (`p(utopia)`) workbench for the 15-year transition (2026-2041) to cheap, capable robots of all sizes and Universal Basic / High Income (UBI/UHI). Follow these five steps on your first launch:

1. **Review the Welcome screen (demo baseline):** On startup you see three live readiness pills (15-year simulator, 7 pre-AI utopias / 5 sci-fi equilibria, and policy/Global South dossiers) loaded with the default demo scenario (`Stealth NIT (West)`).
2. **Open the 15-Year Simulator:** Click **Run 15-Year Simulator** (or `Window -> 15-Year Simulator`). Notice the multi-series trajectory chart with the gold `UHI = 200` abundance line.
3. **Compare two contrasting presets:** Open the **Scenarios** menu and click **Musk UHI Abundance**, then click **Deficit Top-Up Trap** or **Global South Leapfrog (India/Nigeria)**. Watch how wage-replacement funding keeps inflation near zero while deficit top-ups spike inflation.
4. **Inspect the dossiers and chat advisor:** Switch to **Global South**, **Utopias and Sci-Fi**, or **Post-Work Meaning Lab**, and press `Ctrl+J` to toggle the right-docked Advisor Chat. Click the provider pill to open `Edit -> Preferences (Ctrl+,)` and scan local Ollama / LM Studio models.
5. **Export a Policy Brief:** In the Simulator view (or `File -> Export Markdown Brief`, `Ctrl+E`), generate a Markdown or JSON policy brief summarizing the 2026-2041 trajectory.

## Functions

- **15-Year UBI/UHI Transition Simulator (`Window -> 15-Year Simulator`, MCP `ubicraft_simulate`):** Models S-curve bot labor displacement, annual robot cost drops, physical supply elasticity (housing, energy, healthcare), wage-replacement vs. wage top-up transfers, and 4 funding models.
- **Scenario Presets (`Scenarios` menu, MCP `ubicraft_presets`):** Six one-click baselines: *Stealth NIT (West)*, *Musk UHI Abundance*, *PRC SOE + e-CNY*, *Deficit Top-Up Trap*, *Global South Leapfrog (India/Nigeria)*, and *Global South Left Behind (Sink Risk)*.
- **Utopias & Sci-Fi Comparator (`Window -> Utopias and Sci-Fi`, MCP `ubicraft_utopias`):** Contrasts 7 pre-AI utopias (Plato, More, Fourier, Bellamy, Morris, Wells, Skinner -- none foresaw cheap robots) against 5 sci-fi post-work equilibria (*Star Trek*, *The Culture*, *WALL-E*, *The Machine Stops*, *Last and First Men*).
- **West vs. PRC Rollout Atlas (`Window -> West vs. PRC`, MCP `ubicraft_policies`):** Compares Western democratic NIT / sovereign-dividend paths with PRC SOE dividends, *dibao* expansion, and programmable `e-CNY`, plus Elon Musk's UHI thesis.
- **Global South Fork (`Window -> Global South`, MCP `ubicraft_global_south`):** Examines India and Nigeria (extreme rural and urban-informal poverty, low baseline `p(hope)`) weighing premature deindustrialization against cheap PRC solar PV, LFP batteries, micro-bots, and DPI/mobile-money rails.
- **Objections & Leisure-Class Parallels (`Window -> Objections and Parallels`, MCP `ubicraft_objections`):** Pairs inflation and "hamster wheel" objections with Versailles, Gilded Age rentiers (Veblen), and Midwestern civic volunteers.
- **Post-Work Meaning Lab (`Window -> Post-Work Meaning Lab`, MCP `ubicraft_meaning`):** Five concrete arenas for human status and vitality once paid work fades.
- **Advisor Chat & Settings (`Ctrl+J` / `Ctrl+,`):** Local-first Ollama/LM Studio discovery, Gemini/OpenAI-Compat/Anthropic BYOK, and bundled `ubicraft-advisor` skill preprompt.

## Usage (GUI, CLI & MCP)

### In the window

1. Use the top menu bar (`File`, `Edit`, `View`, `Scenarios`, `Window`, `Help`) or press `Ctrl+Shift+P` (`Ctrl+K`) to open the **Command Palette** and jump to any view or preset.
2. Adjust zoom at any time with `Ctrl+Mouse Wheel`, `View -> Zoom In (Ctrl+=)`, `View -> Zoom Out (Ctrl+-)`, or `View -> Reset Zoom 100% (Ctrl+0)`.
3. Toggle Light/Dark mode via `View -> Interface Theme` or `Edit -> Preferences (Ctrl+,) -> Appearance and Skins`.

### On the command line

```powershell
# Launch desktop GUI
.\start.ps1

# Run headless smoke test (validates datasets, i18n, and all 7 HELP.md sections)
.\start.ps1 -Smoke

# Run full workspace tests and Craft quality gates
just test
just gates
```

Expected smoke-test output:
`ubicraft smoke-test OK: v0.1.0 | 7 pre-AI utopias | 5 sci-fi | 5 meaning pillars | 6 presets | ...`

### For agents (MCP)

Start the JSON-RPC 2.0 stdio server via `.\start.ps1 -Mcp` (or `cargo run -p ubicraft-mcp`) and send:

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"ubicraft_global_south","arguments":{}}}
```

The server responds with structured JSON containing the India and Nigeria case studies, and also serves `skill://ubicraft-advisor/SKILL.md` via `resources/list`, `resources/read`, and `ubicraft_skill_read`.

## Tips & Tricks

1. **Press `Ctrl+Shift+P` or `Ctrl+K`** to open the Command Palette and execute any scenario preset, view switch, theme change, or help tab without touching the mouse.
2. **Press `F1` or `Ctrl+/`** to open the filterable Keyboard Shortcuts reference at any time.
3. **Compare inflation cleanly:** Switch between *Stealth NIT (West)* and *Deficit Top-Up Trap* while watching the red `Inflation (x10)` curve to see why wage-replacement UBI behaves differently from stacked top-ups.
4. **Use `View Prompt` in the Advisor Chat dock** before sending a question to inspect the exact bundled skill and live simulator metrics sent to your model.
5. **Run with zero API keys via Agentic DE Coop:** Open `Edit -> Preferences -> Agentic DE Coop (MCP)` to wire `ubicraft-mcp` directly into Antigravity, Claude, or Cursor.
6. **Hide the left navigation rail (`Ctrl+B`)** when presenting the 15-year chart on smaller screens; every view stays reachable from the `Window` menu.

## Common Pitfalls & Safety

- **Speculative model, not financial or legal advice:** Every 2026-2041 trajectory in `ubicraft` is an educational macroeconomic thought experiment. Do not use simulator outputs for investment, tax, or policy compliance decisions.
- **Physical supply bottlenecks still matter:** Even when robot-funded wage-replacement UBI adds zero demand-pull inflation, low physical supply elasticity in urban housing, grid energy, or healthcare can still drive localized price spikes. Lower the **Physical Supply Elasticity** slider to stress-test this.
- **Cloud LLM data privacy:** Local Ollama and LM Studio chats never leave your machine. Switching to a cloud provider (Gemini, OpenAI-Compat, Anthropic) displays an amber privacy banner because your prompt and simulator summary are sent to that provider. API keys are never written to chat transcripts.
- **Unreviewed machine translations:** The German (`de`) catalog is currently marked `machine, unreviewed` in `docs/i18n.md` until human review is completed.

## Planned Extensions

Tracked in [PRD.md](PRD.md) section 5 and [docs/gaps.md](docs/gaps.md):

- **Tier 2 (Planned):** Multi-round native tool calling inside the in-app Advisor Chat with explicit write confirmation cards.
- **Tier 2 (Planned):** Full 11-palette `craft-biz-ui` skin integration once fleet sibling dependency pinning (S15) is finalized.
- **Tier 2 (Planned):** Sensitivity heatmaps (2D displacement vs. elasticity grid) and >= 50 workspace tests for release candidate sign-off.

## Other Crafts

`ubicraft` is a standalone pure-Rust ArtCraft workbench and does not depend on sibling repos at build time so fresh-clone CI stays green. Complementary crafts in the fleet:

- **`buchcraft` / `moneycraft`:** Practical present-day accounting and personal finance (whereas `ubicraft` models the speculative 15-year post-work transition).
- **`devcraft`:** Fleet orchestration and repo status across `*craft*` apps via MCP.
- **`kittycraft` / `puppycraft` / `travelcraft`:** Sibling domain-advisor crafts sharing the `CRAFT_SKILLS_AND_CHAT_STANDARD` LLM discovery and skill-preprompt architecture.
