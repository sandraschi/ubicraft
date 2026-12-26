# ubicraft -- Product Requirements Document (PRD)

- **Status:** Speculative / Active Concept (Tier 0 -> Tier 1)
- **Horizon:** 15-Year Transition Window (2026-2041)
- **Stance:** Intrinsically Optimistic -- **Fuck p(doom), we do p(utopia).**
- **Last reviewed:** 2026-12-26

---

## 1. Thesis & Premise

`ubicraft` is a speculative but high-leverage desktop workbench, simulator, and advisor for the next 15 years of economic and social transformation: the era in which **mass deployment of cheap, capable robots of all sizes** (humanoids, quadrupeds, micro-manipulators, agricultural/logistics/domestic bots) combined with frontier AI pushes the marginal cost of routine physical and cognitive labor toward zero.

Most public AI discourse is trapped in **p(doom)** -- modeling extinction, collapse, or dystopia while offering zero blueprints for what happens if things go *right*. `ubicraft` takes the opposite bet: **p(utopia)**. If humanity deploys abundant intelligence and cheap robotics without blowing itself up, paid human work goes *pfft* far faster than politics expects. We need to start designing the income architecture, transition mechanics, and post-work human purpose *now*, while there is still a 15-year runway.

`ubicraft` is explicitly marked **speculative** (no one can predict exact dates or policy equilibria), yet **urgent**: the cost of preparing for abundance too early is near zero; the cost of arriving unprepared is social chaos.

---

## 2. Admission Gate Statement (Craft Consolidation Plan Section 7)

- **Why not a mode of an existing craft:** `ubicraft` models post-work macroeconomic transitions, robot-abundance fiscal policy, comparative utopias, and human meaning frameworks -- none of which fit inside double-entry accounting (`buchcraft`), personal finance (`moneycraft`), or pet/travel advisor crafts.
- **First release (v0.1 / Tier 1) scope:**
  - **Will do:** Pure-Rust L1/L2/L3 workspace (`ubicraft-core`, `ubicraft-mcp`, `ubicraft-app`) with a deterministic 15-year UBI/UHI transition simulator (wage-replacement vs. top-up inflation modeling), a comparative West vs. PRC rollout atlas, an objections & historical leisure-class parallels dossier, a pre-AI vs. sci-fi utopia comparator, bundled skills (`ubicraft-advisor`), MCP stdio server, and day-one `craft-i18n` (`en`, `de`, `en-XA`, `ar-XB`).
  - **Will not do in v0.1:** Real-time macroeconomic API feeds, country-specific tax filing calculators, financial/legal advice, or multiplayer economic simulations.
- **Name approval:** Approved by Sandra on 2026-12-26.

---

## 3. Core Domain Modules

### 3.1 The UBI / UHI Concept & 15-Year Bot-Abundance Curve
- Models the deployment of **cheap, capable bots of all sizes** (micro-drones, domestic service bots, farm/construction units, general-purpose humanoids) from 2026 to 2041.
- Contrasts **UBI (Universal Basic Income)** (unconditional floor for dignity and survival) with **Elon Musk's UHI (Universal High Income)** (near-zero marginal cost of abundant goods and services, shifting the bottleneck from material poverty to positional scarcity and meaning).
- **Stealth / Gradual Rollout Playbook:** How UBI is introduced incrementally as human labor share declines -- Negative Income Tax (NIT), universal child/care demogrants, sovereign wealth & Alaska-style resource dividends, carbon-fee-and-dividend, and indexed robot/compute productivity dividends.

### 3.2 Macro & Fiscal Transition Simulator (Computed View #1)
- Interactive sliders for:
  - Bot & AI labor displacement rate (0% to 90% over 15 years)
  - Transfer mode: **Wage Replacement** vs. **Wage Top-Up**
  - Funding mix: Robot/Compute Productivity Tax, VAT, Sovereign/SOE Dividend, Deficit Financing
  - Supply elasticity for physical bottlenecks (housing, energy, healthcare)
- Outputs:
  - Estimated **inflation pressure index** (demonstrating why pure wage-replacement UBI funded by automated capital/rents is non-inflationary, while deficit top-ups against inelastic housing/energy trigger bottlenecks)
  - Net fiscal balance, household purchasing power index, and labor-share-to-dividend handoff curve.

### 3.3 Objections & Historical Leisure-Class Parallels Dossier
- **Objection A -- Inflation:** Side-by-side breakdown of replacement vs. top-up mechanics, marginal propensity to consume, and positional scarcity.
- **Objection B -- "Joe Schmoe cannot live without a hamster wheel":** Balances sociological concerns (time structure, identity, deaths of despair) against historical evidence that humans thrive without wage toil when economically secure:
  - **Versailles aristocracy:** status competition redirected into patronage, etiquette, arts, and diplomacy.
  - **Gilded Age idle rich** (Thorstein Veblen, *The Theory of the Leisure Class*): conspicuous leisure, collecting, philanthropy, sport, and clubs.
  - **Midwestern "ladies who lunch" & civic volunteers:** unpaid community organizing, charity boards, and arts patronage providing structure and standing.
  - Explicitly notes the open question: whether universalized leisure without elite exclusivity sustains the same psychological drive.

### 3.4 Comparative Introduction Mechanisms: West vs. PRC
- **Western democracies:** Legislative coalitions, tax-and-transfer (NIT, VAT, capital/automation taxes), sovereign wealth funds, central-bank independence, and randomized pilots (Finland, Stockton SEED, Germany's *Mein Grundeinkommen*). Slower politically, higher debate transparency.
- **People's Republic of China (PRC):** State-directed / command-adjacent levers -- State-Owned Enterprise (SOE) dividends, *dibao* minimum-livelihood expansion, municipal consumption vouchers, and programmable **digital yuan (`e-CNY`)** transfers (expiring or sector-targeted demand stimulus). Faster administrative deployment, historically tempered by official caution against "welfarism."

### 3.4b The Global South Fork: Uplifted or Left to Sink? (India & Nigeria)
A p(utopia) model that only covers the West and PRC is incomplete. For billions living in extreme rural or urban-informal poverty (e.g., **India** and **Nigeria**), baseline **p(hope)** is low and the next 15 years present a sharp bifurcation:
- **Left to sink (premature deindustrialization risk):** Cheap AI and robotics in rich nations and China erode the traditional manufacturing and BPO/call-center export ladder (Dani Rodrik) before poor economies build domestic tax bases or grids.
- **Uplift via cheap PRC hardware + DPI leapfrog:** Plummeting prices of **PRC-manufactured solar PV, LFP batteries, power electronics, electric 2/3-wheelers, and rugged sub-$1k agricultural/water/sanitation micro-bots** bypass 40-year centralized grid buildouts. Paired with **India Stack** (Aadhaar + UPI + Jan Dhan DBT) and **Nigeria's mobile-money rails** (OPay, PalmPay, Moniepoint) plus open-weight offline AI medical/education phones, hardware deflation can deliver direct physical abundance even where formal payroll tax systems barely exist.

### 3.5 Comparison of Utopias: Why Pre-AI Utopias Offer Weak Parallels (Computed View #2)
Every major pre-AI utopia assumed **human physical toil was an immutable law of nature** and tried to moralize, conscript, or ration it. None foresaw ubiquitous AI and cheap robots of all sizes:

| Utopia | Era / Author | Labor Assumption | Why It Fails as a 2026-2041 Blueprint |
|---|---|---|---|
| *The Republic* | Plato (~375 BCE) | Rigid caste division + slavery | Requires a permanent underclass to free the guardians |
| *Utopia* | Thomas More (1516) | Mandatory 6-hour universal manual labor | Assumes scarcity of goods; no machines |
| *Phalansteries* | Charles Fourier (1829) | Gamified rotating human chores | Still depends on human drudgery, just rotated |
| *Looking Backward* | Edward Bellamy (1888) | State "Industrial Army" conscription (ages 21-45) | Centralizes human labor rather than eliminating it |
| *News from Nowhere* | William Morris (1890) | Artisanal hand-craft, anti-machine | Rejects industrial abundance altogether |
| *A Modern Utopia* | H.G. Wells (1905) | Voluntary "Samurai" ruling elite + early machines | Glimpses automation but still relies on elite human rule |
| *Walden Two* | B.F. Skinner (1948) | Behavioral engineering for 4-hour workdays | Optimizes human compliance instead of deploying bots |

### 3.6 The Sci-Fi Take (Post-Work Equilibria)
Only science fiction seriously explored genuine post-labor civilization:
- ***Star Trek*** (Gene Roddenberry): Post-scarcity replicators + abundant energy -> reputation and mastery economy (exploration, science, craft like Sisko's restaurant).
- ***The Culture*** (Iain M. Banks): Superintelligent Minds manage all production -> radical individual autonomy, play, art, and *Contact* to counter existential boredom.
- ***WALL-E*** (Pixar): Corporate hyper-automation (*Axiom*) -> physical atrophy, infantilization, and loss of civic agency (the cautionary failure mode of passive abundance).
- ***The Machine Stops*** (E.M. Forster, 1909): Isolated individuals in automated subterranean cells -> total loss of resilience and physical competence.
- ***Last and First Men*** (Olaf Stapledon, 1930): Deep-time civilizational cycles -> leisure plateaus repeatedly disrupted by stagnation, energy limits, and deliberate reinvention.

---

## 4. Mandatory Craft Platform Requirements (Pillar 7 Gate)

### 4.1 Skinning / Appearance & i18n
- **Standard:** `CRAFT_ONE_SHOT_SCAFFOLD_STANDARD.md` section 8.1, `CRAFT_I18N_STANDARD.md`, `CRAFT_SHARED_CRATES.md`.
- **Day-one implementation:** Pinned `craft-i18n` (`249a41bd9306a1b34330ac94e596a1a8b881378a`), `i18n/en.tsv`, `i18n/de.tsv`, `i18n/en-XA.tsv`, `i18n/ar-XB.tsv`, `@id` keys for all UI and command strings, zero inline English fallbacks.
- **Tier 1 wiring:** Adopt `craft-biz-ui` (`default-features = false`) for the 11 official palettes, 5 card decorations, 7 backdrops, `skin_toolbar_controls`, `skin_settings_card`, high contrast in Light/Dark themes, `Ctrl+wheel` zoom in every window, and persistence in `%LOCALAPPDATA%\ubicraft\skin.json`.
- **Acceptance criteria:** `craft-gates i18n` passes with 0 missing/duplicate/unextracted errors; Light and Dark themes pass contrast audit; `Ctrl+wheel` zooms cleanly.

### 4.2 Multilevel Help
- **Standard:** `CRAFT_MENU_BAR_STANDARD.md` section 2.3 + `craft-biz-ui::help`.
- **Day-one implementation:** `HELP.md` at repo root embedded into the binary via `include_str!`.
- **Tier 1 wiring:** Full 7-tab Help Center (Get Started, Functions, Usage GUI/CLI/MCP, Tips and Tricks, Pitfalls and Safety, Planned Extensions, Other Crafts) and 10-item `Help` menu (Command Palette, Keyboard Shortcuts, Getting Started, Usage, Tips, Pitfalls, Planned Extensions, Bundled Skills, Project Files and Docs, Licenses and Notices, About).
- **Acceptance criteria:** `HELP.md` renders in-app; all 10 Help menu entries dispatch cleanly without stubs.

### 4.3 Enhanced Chat
- **Standard:** `CRAFT_SKILLS_AND_CHAT_STANDARD.md` sections 3.1-3.8.
- **Design:** Right-docked chat sidebar (`Ctrl+J`, bounded width 280-480px, `TextWrapMode::Wrap`) pre-prompted with bundled `skills/ubicraft-advisor/SKILL.md` plus live simulator state. Includes provider/model pill, context meter, View Prompt button, Tools on/off toggle, collapsible tool-call cards, confirm cards for write tools, explicit error lines with Retry/Settings (zero invented fallback text), and per-day JSONL transcripts in `%LOCALAPPDATA%\ubicraft\chat\YYYY-MM-DD.jsonl` with Clear and opt-out.
- **Acceptance criteria:** Chat never fabricates answers when offline; right dock never auto-grows horizontally; bundled skills are served identically over MCP (`resources/list`, `resources/read`, `ubicraft_skill_read`).

### 4.4 LLM Discovery & Providers
- **Standard:** `CRAFT_SKILLS_AND_CHAT_STANDARD.md` section 3.9, `CRAFT_LLM_PROVIDER_STANDARD.md`.
- **Design:** Empty default model (`""`, never hardcoded `"llama3"`). Live async discovery for Ollama (`/api/tags` + `/api/ps`, excluding embed-only models) and LM Studio (`/v1/models`, <= 2s connect timeout). Supports Ollama, LM Studio, Google Gemini, OpenAI-Compat (OpenAI/OpenRouter/Groq presets), and Anthropic with masked BYOK key inputs, `SET`/`unset` env-key badges, and async Test Connection reporting latency in `ms`.
- **Acceptance criteria:** Startup never stalls when local runtimes are offline; no raw API keys ever logged or displayed.

### 4.5 Full Settings Page
- **Standard:** `EGUI_DESKTOP_UI_AND_PARITY.md` section 4.6 (`djcraft` 2-pane Settings reference).
- **Design:** Dedicated full-window Settings view (`Ctrl+,`, never a cramped modal) with left section rail:
  1. Appearance & Skins (first section)
  2. Simulation Defaults (horizon, currency, inflation model)
  3. LLM & Settings (live discovery + provider presets + BYOK + Test Connection)
  4. Agentic DE Coop (MCP) card (`ubicraft-mcp` stdio command, `just mcp`, `just smoke`)
  5. Data & Reset (**Clear Demo Data / Start Fresh**)
- **Acceptance criteria:** All 5 sections accessible via `Ctrl+,` by Tier 1 exit.

---

## 5. Roadmap

- **Tier 0 (Day-One Scaffold -- Current):** PRD, git + remote, `.gitattributes`, CI, `craft-gates.toml`, `i18n` (`en`, `de`, `en-XA`, `ar-XB`), L1 domain simulator + utopia/scifi/policy data + >= 10 tests, L2 MCP stdio server + bundled skill, L3 egui app shell with Welcome 3-3-1 + Simulator + Utopia/Sci-Fi/Policy views + `--smoke-test`.
- **Tier 1 (Full Interactive Advisor):** Wire `craft-biz-ui` skins & 7-tab Help Center, full LLM Discovery & Settings page, live chat dock with `ubicraft-advisor` skill preprompt, >= 20 tests.
- **Tier 2 (Release Candidate):** Scenario export (JSON/Markdown policy briefs), sensitivity heatmaps, >= 50 tests, NSIS / portable executable release.
