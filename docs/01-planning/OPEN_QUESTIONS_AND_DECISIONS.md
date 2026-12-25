# Open Questions & Decision Log — 17 Bugs

> Every open decision is tracked here and **locked before writing Milestone 1 code**.
> Status values: `LOCKED` (decided) · `OPEN` (needs user answer).

---

## Locked Decisions

| ID | Question | Locked Answer |
| :--- | :--- | :--- |
| **D01** | Project name & location | **`17 Bugs`** at `/Users/bugs/Desktop/17.Bugs Studio/apps/LLMProject/17Bugs` |
| **D02** | Core tech stack | **Hybrid Rust (`1.95.0`) + Python (`3.13.12`) + LLM (`Modelfile`/GBNF/MLX)** |
| **D03** | Network posture | **100% offline-first** (no mandatory cloud APIs or telemetry) |
| **D04** | Determinism model | `temp=0`, `top_k=1`, `seed=42`, GBNF/JSON grammars + Rust/SQLite/`exit 0` proof gates |
| **D05** | Self-learning rule | Proof-gated ingestion only (`APPROVED` + `exit 0`) + eval benchmark promotion |
| **D06** | Hardware ceiling | **Apple M4 · 16 GB Unified RAM** (single active local LLM at a time) |
| **D07** | Pacing preference | Multi-month deliberate, proved engineering — no rushed shortcuts |
| **D08** | **Q01 Base Model** | Max hardware ceiling: **`Qwen2.5-Coder-14B-Instruct` (`Q4_K_M`, ~9 GB RAM)** for deterministic inference (`temp=0`, `top_k=1`, `seed=42`, GBNF) + **`7B-4bit` (`3B-4bit` fallback)** for `mlx-lm` LoRA training with inference paused. `7B` optional fast mode. Only `APPROVED` + `exit 0` outputs are accepted as final. |
| **D09** | **Q02 Primary Interface** | **TUI (`ratatui` in Rust) + CLI (`bugs17`) FIRST** (tiny RAM footprint leaves max RAM for 14B model!). Future phase upgrades cleanly to Desktop App (Tauri + Rust) reusing the exact same core crates. |
| **D10** | **Q03 Platform & Languages** | **Cross-platform target** (macOS / Linux / Windows portable core; `mlx-lm` optional Apple backend, `llama.cpp`/Ollama portable). Internal stack: **Rust + Python + HTML/CSS/TS** as needed. |
| **D11** | **Q04 Data Sources** | **Strict permissive open datasets (`MIT` / `Apache-2.0` / `CC-BY`) + your own repos/docs.** |
| **D12** | **Q05 Repair Retry Limit** | **Up to `10` bounded automatic repair iterations** (`exit != 0` → diagnose → patch → re-verify). Fails closed and restores snapshot if budget exhausts. |
| **D13** | **Q06 Cloud Policy** | **Zero cloud code at all** — 100% air-gapped offline binary (no cloud SDKs, no API key env vars, no remote endpoints). |
| **D14** | **Q07 Deploy Target** | **Local binary + atomic symlink swap first**; add optional local Docker container in M6. |
| **D15** | **Q08 Visual Theme** | **Light / Dark switchable semantic theme from day 1** (shared tokens across Rust TUI and future Tauri Desktop App). |
| **D16** | **CodeGraph Auto-Index** | Local **Tree-sitter + SQLite `codegraph.db`** incremental AST graph with `impact`/caller/callee tracing before edits. |
| **D17** | **Versioned Memory** | Content-addressed **version snapshots (`v1 → v2 → v3`)** linking code diffs, specs, UI tokens, Council verdicts, Proofs, and ADRs. |
| **D18** | **Offline Image Generator** | Local `mflux` (Apple Silicon 4-bit MLX) / `diffusers` fallback with fixed `seed`, SHA-256 asset logging, and **automatic LLM RAM swap** on 16 GB M4. |
| **D19** | **Ask-User-First Gate** | Always pause and ask structured questions whenever intent, naming, security, or tradeoffs are ambiguous. |
| **D20** | **Prime Principle (Human Brain First)** | **Make the user learn and stay independent of AI:** Mentor default mode, Explain-Before-Apply, Hint → Blueprint → Diff ladder, optional active-recall checks. |
| **D21** | **Icons, Emojis, Photos & Logos Skill** | Offline SVG icon system (`currentColor`), accessible Unicode emoji index (content/docs only — never replacing UI icons), WebP/AVIF photo pipeline with EXIF strip, and vector-first Logo/App-Icon exporter (`favicon`, `180`, `192`, `512`, `.icns`/`.ico`). |
| **D22** | **Typography, HTML/CSS/JS & Resolution Precision Skill** | Embedded optical type scale (`clamp()`, `tabular-nums`, offline fonts), semantic HTML5, 8pt CSS token system, strict TS/JS rules, `320px–1920px` responsive matrix, CWV `<3s` & Blink/WebKit precision QA gates. |
| **D23** | **Markdown Warnings & User Skill Registry** | Deterministic `MD-001`–`MD-010` lint/warning checks (headings, links, Mermaid, tables, secrets, KaTeX `$`, alerts) + dynamic context-budget loader importing the user's own skill packs (`devil-review-council`, `apple-look/motion`, `ui-ux-pro-max`, `codegraph-intelligence`, `project-docs-standard`, `git-commit-pro`, `global-standards`, `seo-*`, `web-excellence-audit`, `cv-profile-sync`). |
| **D24** | **GitHub & Open Skills Sync** | Separate manual offline-prep script (`sync_sources.py`) with 6 gates (SPDX license, secret strip, injection scan, dedupe, FTS5 vs `exit 0` LoRA split). Runtime binary stays 100% air-gapped (`D13`). |
| **D25** | **Open Models, Astryx, Chrome & Physics/Math Pack** | Permissive open coding models + optional `10M–50M` from-scratch learning lab, Meta **Astryx** (`StyleX`), **Chrome/web.dev** modern web (CWV, a11y, security, memory), **Apple Fluid Interfaces** + exact spring/rubber-band/momentum/WCAG contrast math. |
| **D26** | **80–90% `pass@verify` Goal & Proprietary Model Boundary** | Zero Gemini/GPT/Claude scraping or leaked weights; legal open-weight models (`Apache-2.0` Qwen2.5-Coder) + 6 major engineering skill packs + `10`-retry proof loop targeting **80–90% `pass@verify` offline at `$0` billing**. |
| **D27** | **Q09 File/Test Permission Mode** | **Always require manual confirmation** before writing any file or running a new repo's tests. |
| **D28** | **Q10 Encryption at Rest** | Plain SQLite WAL + JSONL locally (fast & inspectable; macOS FileVault protects disk). |
| **D29** | **Q11 Backup & Recovery** | Automated local timestamped snapshot backups + SHA-256 verify on demand. |
| **D30** | **Q12 Daily Working Pace** | **`3–4 hours/day`** steady full-build pace (mapped into Days 1–90). |
| **D31** | **Q13 Git Safety Policy** | **Never auto-commit or push** — only stage/suggest conventional commit messages for user review. |
| **D32** | **Q14 Multi-Project Memory** | One shared global memory/skill DB across projects + strict **per-project** CodeGraph & version history. |
| **D33** | **Q15 LoRA Retrain Trigger** | Manual explicit trigger only (weekend/idle run with inference paused). |
| **D34** | **Q16 Image Gen & Logo Priority** | Kept optional in **Month 3** (Days 76–79) after Rust Core + Proof + LLM are solid. |
| **D35** | **Languages, Auto-Correct & Intent Engine** | English + Hinglish/Hindi/Gujarati UTF-8; Tier 1 code (`Rust`, `Python`, `TS/JS`, `HTML/CSS`) + Tier 2/3 extensible; offline Damerau-Levenshtein spell check (shields code/paths), local confirmed `user_lexicon`, and slow-think intent restatement before executing. |
| **D36** | **Stage 0 Mutual 80%+ Clarity Gate & Repo Hygiene First** | Interviews user until mutual clarity `>= 80%` + explicit sign-off; writes/syncs `.md` docs live during Q&A; creates `.gitignore` & `.env.example` before writing any source code. |
| **D37** | **Tech Stack Guide First + Parallel Auto-Doc Sync** | Always ask constraints & show comparison table before choosing a stack; update `TODO.md`, `CHANGELOG.md`, decisions & ADRs in the same pass as every task completion. |
| **D38** | **Auto-Summarize & Session Rollover** | Auto-summarize at `>= 75%` context budget to `.17bugs/sessions/*.md` + index in SQLite FTS5, then roll over to a clean session without forgetting any old session. |
| **D39** | **Background Worker, Checkpoints & Live Interrupts** | Detached Rust worker (screen-lock safe with optional `caffeinate -i`), step-level SQLite checkpoints, exact `bugs17 resume`, persistent task queue, and safe-point live user interrupts. |
| **D40** | **Brutal Honesty & Zero Muted Warnings/Errors** | Direct, realistic, unfiltered answers always; zero swallowed errors or hidden warnings — every warning/error surfaced, logged, and resolved or explicitly waived. |
| **D41** | **Serving, Patch & KV-Cache (`G01/G03/G04/G06`)** | Free ~20–30 GB SSD before Month 2; serve adapters via native **`mlx-lm`** (Ollama optional cross-platform); **exact Search/Replace blocks**; `num_ctx=8192` + `q8_0` KV cache. |
| **D42** | **Batched Tool Calls & Loop Watchdog (`G05/G10`)** | **Multi-tool batch calls per turn** validated strictly *before* any write + atomic rollback on partial failure; `max_tokens=4096`, `repeat_penalty=1.05`, repetition & timeout watchdog. |
| **D43** | **Dataset Mix, Leakage & Tokenizer (`G02/G07/G08`)** | Qwen ChatML (`<\|im_start\|>`/`<\|im_end\|>`); repo/hash-grouped 80/20 split; **50% coding/tests · 25% bug-repair · 15% UI/UX & docs · 10% security refusals**. |
| **D44** | **100-Task Eval, Topo Refactor & TUI Labels (`G09/G11/G12`)** | **100 frozen golden eval tasks** (`pass@1` + `pass@verify(10)`); CodeGraph topological multi-file order; 1-keystroke TUI labels (`a`/`f`/`r`). |
| **D45** | **All-Linear LoRA + Loss Masking (`G13/G14`)** | All-linear (`q/k/v/o/gate/up/down`, `r=16`, `alpha=32`, cosine LR + warmup) with **`mask_prompt=True`** completion-only loss. |
| **D46** | **Anti-Forgetting Replay Buffer (`G15`)** | Mix **20% frozen verified anchor replay** into every LoRA training run. |
| **D47** | **Smart Best-of-3 Repair (`G20`)** | Generate **Best-of-3 candidate patches** automatically after proof attempt 2 fails, ranked by Council + Proof `exit 0`. |
| **D48** | **Dual Quant Profile + Safety Locks (`G16–G19/G21–G22`)** | **`14B Q4_K_M` (~9 GB)** default + **`7B Q8_0` (~8.1 GB)** optional precision profile; SHA-256 base-weight pinning, Metal FP16 tolerance note, `8192` priority truncation, Tree-sitter AST pre-write gate & monthly blind review. |

---

## Status: ALL DECISIONS LOCKED (`0` Open Questions Remaining)

Every foundational engineering, model, privacy, interface, data, deployment, and theme decision is **LOCKED**. The blueprint is ready for **Milestone 1 (Rust Core Workspace)** whenever you give the word.
