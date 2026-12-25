# Accuracy Targets (80–90% Pass@Verify), Proprietary Model Reality & Major Skill Packs — 17 Bugs

> **\$0/month offline accuracy goal achieved through engineering systems, not impossible claims.**

---

## 1. Honest Reality Check: Gemini, GPT & Claude vs Open-Weight Models

| Model Family | Can Run Offline? | Can Train/Distill Freely? | Role in `17 Bugs` |
| :--- | :---: | :---: | :--- |
| **Gemini / GPT / Claude** (closed) | **No** | **No** (proprietary weights & restricted ToS) | **Not bundled or scraped.** `17 Bugs` stays 100% air-gapped (`D13`). |
| **Qwen2.5-Coder (`14B` / `7B` / `3B`)** | **Yes** | **Yes** (Apache-2.0) | **Primary offline engine & LoRA trainer** on M4 16 GB |
| **Gemma / DeepSeek-Coder / StarCoder2 / CodeLlama** | **Yes** | Check each license before redistributing | Optional offline benchmark & comparison models |

> [!WARNING]
> **Never violate proprietary terms or download leaked weights.** You do **not** need closed models to build an elite offline engineering tool — **permissive open-weight models + verified `exit 0` datasets + deterministic proof loops** are legal, free (`$0`), private, and permanent.

---

## 2. How to Realistically Hit 80–90%+ Accuracy Offline (`\$0` Billing)

Raw single-shot accuracy of a 14B local model is typically lower than frontier cloud models on broad general knowledge. **In `17 Bugs`, 80–90%+ accuracy is measured as *Verified Pass Rate* (`pass@verify`) on your target engineering domains:**

1. **Narrow Domain Focus:** Rust, Python, TypeScript/React, HTML/CSS, SQLite, UI/UX & security (not random world trivia).
2. **CodeGraph Context Pruning:** Inject only exact impacted symbols & signatures (`bugs17-graph`) instead of drowning the context window.
3. **Offline FTS5 Memory Recall:** Feed proved past solutions & bug-fix pairs before generation.
4. **Grammar-Constrained Decoding (`temp=0`, `seed=42`, GBNF):** Eliminates malformed JSON/patch syntax.
5. **10-Lens Devil Council:** Deterministically catches secrets, `any`, `eval()`, contrast bugs, and scope drift.
6. **Bounded `10`-Retry Proof Repair Loop (`D12`):** Compiler/test `stderr` guides the model to fix its own mistakes until `exit 0`.
7. **Proof-Gated LoRA Fine-Tuning:** Every `exit 0` trace compounds accuracy on *your* actual style and codebase over time.

### Honest Benchmark Tracking (`ml/eval/scoreboard.jsonl`)
| Benchmark Bucket | Target (`pass@verify`, offline) | How Measured |
| :--- | :---: | :--- |
| Rust/Python/TS Strict Patch + Unit Tests | **80–90%** | Frozen golden tasks verified `exit 0` |
| Devil Council Security & Policy Refusals | **>= 95%** | Attack fixture suite (`eval`, secrets, `../`) |
| UI/UX Token, Contrast & `320px` Hygiene | **>= 90%** | Automated `devil-ux` + WCAG math checks |
| Markdown Docs & Link Integrity | **100%** | Deterministic `MD-001`–`MD-010` checker |

---

## 3. Additional Major Open Engineering Skill Packs Added (`models/skills/`)
- **`architecture-ddd-cqrs`** — Clean/Hexagonal boundaries, DDD aggregates, CQRS, ADRs.
- **`testing-tdd-property`** — Test-first design, boundary cases, property tests, regression locking.
- **`security-owasp-threat-model`** — OWASP Top 10, least privilege, input validation, supply-chain pinning.
- **`database-sqlite-postgres`** — Normalization, indexing, WAL concurrency, FTS5 query tuning, safe migrations.
- **`ops-git-observability`** — Atomic commits, rollback runbooks, structured logs, incident triage.
- **`pedagogy-socratic-mentor`** — Clear explanations, Hint → Blueprint → Diff ladder, active recall (`HUMAN_LEARNING_MANIFESTO.md`).
