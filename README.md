# 17 Bugs Model & Workbench

> **Offline-First Hybrid Rust + Python + Local LLM Engineering Platform**
> From **Problem Statement → Architecture & UI/UX → 10-Lens Multi-Devil Council → Deterministic Code → Exit-0 Proof Gate → Deploy & Rollback → Monitoring & Self-Learning**.

---

## Verified Local Environment (Source of Truth)

| Component | Status on This Machine |
| :--- | :--- |
| Hardware | **Apple M4 · 16 GB Unified RAM** |
| Rust Toolchain | **`rustc 1.95.0`** (`/Users/bugs/.cargo/bin/rustc`) + `cargo` |
| Python Toolchain | **`Python 3.13.12`** + **`uv`** (`/Users/bugs/.local/bin/uv`) |
| Local LLM Runtime | `ollama` (not yet installed — optional 1-command install; offline fallback built in) |
| Active Phase | **Phase 0: Complete Blueprint & Documentation Suite** (no implementation code written until plan sign-off) |

---

## Core Design Principles

1. **Deterministic System Over Probabilistic LLM:** Raw LLMs are probabilistic. **17 Bugs** achieves deterministic *engineering outcomes* by pairing `temperature=0`, `top_k=1`, fixed `seed`, and **GBNF/JSON grammar-constrained decoding** with a **Rust-enforced** schema validator, 10-lens Devil Council, SHA-256 artifact ledger, and fail-closed `exit 0` proof gates.
2. **Rust Core + Python AI + LLM Contracts:**
   - **Rust** (`crates/`): Zero-GC deterministic engine — path sandbox, SHA-256 store, Devil Council, allowlisted proof runner, SQLite WAL + JSONL ledger, deploy/rollback manager, CLI & loopback API.
   - **Python** (`ml/`): AI/ML layer — Ollama/llama.cpp/MLX inference bridge, offline pattern extraction, `mlx-lm` 4-bit LoRA fine-tuning, eval benchmark suite, UI/UX contrast/accessibility checks.
   - **LLM Language Layer** (`models/`): Custom **`17 Bugs`** `Modelfile`, system contracts, and strict GBNF/JSON output grammars.
3. **100% Offline-First:** Zero mandatory cloud calls or internet dependency. Optional cloud APIs are strictly opt-in behind an explicit flag.
4. **Honest Closed-Loop Self-Learning:** Learns **only** from traces that pass `councilVerdict == APPROVED` **and** `proofExitCode == 0`, with deterministic eval promotion gates to prevent regressions.

---

## Complete Documentation Index

### Phase 1 — Planning (`docs/01-planning/`)
- [PROJECT_OVERVIEW.md](docs/01-planning/PROJECT_OVERVIEW.md) — Vision, goals, non-goals, hardware budget, honest boundaries
- [HUMAN_LEARNING_MANIFESTO.md](docs/01-planning/HUMAN_LEARNING_MANIFESTO.md) — Prime principle: make the user's brain learn & stay independent of AI
- [REQUIREMENTS.md](docs/01-planning/REQUIREMENTS.md) — Functional (`FR-*`) & Non-Functional (`NFR-*`) requirements
- [FEATURES.md](docs/01-planning/FEATURES.md) — Complete feature catalog across all 7 stages + coding + UI/UX
- [IMPLEMENTATION_PLAN.md](docs/01-planning/IMPLEMENTATION_PLAN.md) — Milestone roadmap (M0–M7) with exit criteria
- [MASTER_ROADMAP_12_MONTHS.md](docs/01-planning/MASTER_ROADMAP_12_MONTHS.md) — Detailed Month 1–12 & Week-by-Week execution plan
- [DAY_WISE_EXECUTION_PLAN.md](docs/01-planning/DAY_WISE_EXECUTION_PLAN.md) — Concrete Day 1–90 execution schedule (`3–4 hrs/day`) with daily exit-`0` proofs
- [DEEP_LLM_AND_CODING_MODEL_GAPS.md](docs/01-planning/DEEP_LLM_AND_CODING_MODEL_GAPS.md) — 12 deep LLM & coding-model internals (tokenizer, MLX→GGUF, patch format, KV cache, eval leakage)
- [OPEN_QUESTIONS_AND_DECISIONS.md](docs/01-planning/OPEN_QUESTIONS_AND_DECISIONS.md) — Locked vs open decisions before starting M1

### Phase 2 — Design & Architecture (`docs/02-design/`)
- [SYSTEM_ARCHITECTURE.md](docs/02-design/SYSTEM_ARCHITECTURE.md) — Rust + Python + LLM architecture & Mermaid diagrams
- [DATABASE_SCHEMA.md](docs/02-design/DATABASE_SCHEMA.md) — SQLite WAL + JSONL ledger + content-addressed store
- [API_SPECIFICATION.md](docs/02-design/API_SPECIFICATION.md) — Loopback HTTP/IPC API & Rust ↔ Python bridge contracts
- [UI_UX_DESIGN_SYSTEM.md](docs/02-design/UI_UX_DESIGN_SYSTEM.md) — Semantic tokens, Apple HIG 8pt grid, live sandboxed preview
- [DEVIL_COUNCIL_SPEC.md](docs/02-design/DEVIL_COUNCIL_SPEC.md) — Full 10-lens Multi-Devil Review rubric & rejection rules
- [CODEGRAPH_VERSIONING_AND_MEDIA_SPEC.md](docs/02-design/CODEGRAPH_VERSIONING_AND_MEDIA_SPEC.md) — CodeGraph auto-indexing, version memory & offline local image generator
- [ICONS_EMOJIS_PHOTOS_AND_LOGOS_SPEC.md](docs/02-design/ICONS_EMOJIS_PHOTOS_AND_LOGOS_SPEC.md) — Offline SVG icon, emoji, photo optimizer & logo/app-icon studio skill
- [TYPOGRAPHY_HTML_CSS_JS_PRECISION_SPEC.md](docs/02-design/TYPOGRAPHY_HTML_CSS_JS_PRECISION_SPEC.md) — Font sizes/styling, HTML/CSS/JS rules, responsive resolutions & precision QA gates
- [LANGUAGES_AUTOCORRECT_AND_INTENT_ENGINE.md](docs/02-design/LANGUAGES_AUTOCORRECT_AND_INTENT_ENGINE.md) — Human/code language matrix, offline spell auto-correct & personal intent learning
- [STAGE0_CLARITY_GATE_AND_BOOTSTRAP.md](docs/02-design/STAGE0_CLARITY_GATE_AND_BOOTSTRAP.md) — Mutual `>= 80%` clarity gate, live `.md` doc sync & `.gitignore` repo hygiene first
- [RESILIENCE_BACKGROUND_QUEUE_AND_HONESTY_SPEC.md](docs/02-design/RESILIENCE_BACKGROUND_QUEUE_AND_HONESTY_SPEC.md) — Stack guide gate, auto-summary rollover, bg worker/checkpoints, interrupts & brutal honesty
- [SECURITY_REQUIREMENTS.md](docs/02-design/SECURITY_REQUIREMENTS.md) — Threat model, sandboxing, allowlists, offline privacy

### Phase 3 — Development & AI (`docs/03-development/`)
- [PROJECT_STRUCTURE.md](docs/03-development/PROJECT_STRUCTURE.md) — Planned Cargo workspace + Python + Models tree
- [CODING_STANDARDS.md](docs/03-development/CODING_STANDARDS.md) — Rust, Python, and LLM grammar engineering rules
- [DEVELOPMENT_SETUP.md](docs/03-development/DEVELOPMENT_SETUP.md) — Local environment bootstrap & offline setup
- [SELF_LEARNING_AND_LLM_SPEC.md](docs/03-development/SELF_LEARNING_AND_LLM_SPEC.md) — Closed-loop self-learning, RAG & MLX LoRA pipeline
- [PARAMETERS_DATA_AND_FEEDING.md](docs/03-development/PARAMETERS_DATA_AND_FEEDING.md) — Parameter sizes, LoRA hyperparams, dataset sizes, sources & feeding pipeline
- [MARKDOWN_WARNINGS_AND_SKILL_REGISTRY.md](docs/03-development/MARKDOWN_WARNINGS_AND_SKILL_REGISTRY.md) — Markdown lint/warning rules (`MD-001`–`MD-010`) & registered user skill packs
- [GITHUB_AND_OPEN_SKILLS_INGESTION.md](docs/03-development/GITHUB_AND_OPEN_SKILLS_INGESTION.md) — Safe GitHub & open-skill sync pipeline (license, secret & injection gated)
- [OPEN_MODELS_ASTRYX_CHROME_APPLE_MATH_PACK.md](docs/03-development/OPEN_MODELS_ASTRYX_CHROME_APPLE_MATH_PACK.md) — Open coding models, Meta Astryx, Chrome modern web, Apple motion physics & UI math
- [ACCURACY_BENCHMARK_AND_OPEN_ALTERNATIVES.md](docs/03-development/ACCURACY_BENCHMARK_AND_OPEN_ALTERNATIVES.md) — 80–90% `pass@verify` strategy, Gemini/GPT/Claude legal reality & major engineering skills

### Phase 4 — Testing, Deployment & Maintenance
- [TESTING_STRATEGY.md](docs/04-testing/TESTING_STRATEGY.md) — Multi-layer proof, fuzz, replay & eval harness
- [SCENARIO_MATRIX.md](docs/04-testing/SCENARIO_MATRIX.md) — Complete normal, edge, attack & failure scenario matrix
- [DEPLOYMENT_AND_ROLLBACK.md](docs/05-deployment/DEPLOYMENT_AND_ROLLBACK.md) — Atomic releases, manifests & rollback runbooks
- [MONITORING_AND_RUNBOOKS.md](docs/06-maintenance/MONITORING_AND_RUNBOOKS.md) — Telemetry, alerts, backup/restore & incidents

### Architecture Decision Records (`docs/07-decisions/`)
- [0001-hybrid-rust-python-llm-architecture.md](docs/07-decisions/0001-hybrid-rust-python-llm-architecture.md)
- [0002-deterministic-wrapper-over-probabilistic-llm.md](docs/07-decisions/0002-deterministic-wrapper-over-probabilistic-llm.md)
- [0003-offline-first-exit0-self-learning-loop.md](docs/07-decisions/0003-offline-first-exit0-self-learning-loop.md)
