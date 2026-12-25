# Master Multi-Month Roadmap — 17 Bugs (M0 to Full v1.0 & Self-Improving v2.0)

> Deliberate, proof-driven pacing: **no rushed shortcuts**. Every phase ends with an **exit-`0` verification gate** before the next begins.
> Hardware baseline: **Apple M4 · 16 GB Unified RAM · `rustc 1.95.0` · `Python 3.13.12` · `uv`**.

---

## Executive Timeline Overview

| Period | Phase | Core Outcome | Mandatory Exit Gate |
| :--- | :--- | :--- | :--- |
| **Month 1** | Blueprint Lock + Rust Deterministic Core (`M0–M2`) | Zero open questions, Cargo workspace, SQLite WAL + FTS5, 10-Lens Council, Allowlisted Proof Runner, Snapshot/Undo | `cargo clippy -D warnings && cargo test` exits `0` |
| **Month 2** | LLM Language Layer + Python AI & UI/UX Engine (`M3–M4`) | Custom `17bugs` `Modelfile`, GBNF/JSON grammars, Ollama/MLX bridge, WCAG/HIG auditor, golden replay suite | `ruff check && pytest` + replay hashes exit `0` |
| **Month 3** | Closed-Loop Self-Learning + Eval Gate (`M5`) | Proof-gated trace ingestion, FTS5 pattern recall, dataset curator, Apple M4 `mlx-lm` 4-bit LoRA trainer, promotion benchmark | First verified adapter beats or matches baseline, `0` security regressions |
| **Month 4** | Deploy, Monitoring & Full Workbench UI (`M6–M7`) | Atomic symlink deploy/rollback, backup/restore, telemetry dashboard, local Web/TUI workbench + live sandboxed preview | Full `SCENARIO_MATRIX.md` (`S01–S17`) exits `0` |
| **Months 5–6** | Data Growth & Domain Specialization | Grow from `500 → 5,000+` verified `exit 0` traces across Rust, Python, TS, Security & UI/UX; train specialized v1.1 adapter | Measurable uplift on held-out coding + UI/UX eval suite |
| **Months 7–12** | Hardening, Autonomous Repair & Continuous Evolution | Faster bug-repair loop, richer multi-file diffs, periodic re-eval & adapter rotation, full `v2.0` audit | Zero regressions, reproducible offline rebuild from scratch |

---

## Month 1 (Weeks 1–4): Lock Every Decision + Rust Core

### Week 1 — Zero Open Questions & Architecture Lock
- Resolve **every item** in [OPEN_QUESTIONS_AND_DECISIONS.md](OPEN_QUESTIONS_AND_DECISIONS.md).
- Freeze exact JSON/GBNF contracts shared between Rust `serde` and Python `pydantic`.
- Decide primary UI surface (Web UI, TUI, or CLI-first + Web UI).
- Decide exact base model (`qwen2.5-coder:7b` for inference + `Qwen2.5-Coder-3B-4bit` for LoRA training).

### Week 2 — `bugs17-core` + `bugs17-store`
- Initialize Cargo workspace with `#![forbid(unsafe_code)]`.
- Implement SHA-256 content-addressed store, canonical JSON, secret regex/entropy scanner, and strict workspace path sandbox (`resolve_safe_path`).
- Implement SQLite `WAL` ledger + `FTS5` virtual table + append-only JSONL audit logs.
- **Proof:** Path traversal, symlink escape, secret block, and corrupted-line recovery tests exit `0`.

### Week 3 — `bugs17-council` (10-Lens Deterministic Audit)
- Implement all 10 lenses (`Dev`, `Security`, `Privacy`, `Hardware`, `Network`, `UX`, `QA`, `SRE`, `Honesty`, `Scope-Cutter`).
- Add golden fixtures covering both clean passes and every blocking attack/anti-pattern.
- **Proof:** Golden council hash tests exit `0`.

### Week 4 — `bugs17-proof` + Patch Snapshot Engine
- Implement non-shell allowlisted `Command` runner (`cargo`, `pytest`, `ruff`, `tsc`).
- Implement atomic patch preview, pre-patch snapshot, apply, and 1-click revert.
- Implement bounded repair loop state machine (max `3` tries, fail-closed).
- **Proof:** Injection, timeout, non-zero repair, and snapshot revert tests exit `0`.

---

## Month 2 (Weeks 5–8): LLM Contracts + Python AI Bridge + UI/UX Auditor

### Week 5 — Custom `17 Bugs` Model & Grammars (`models/`)
- Install Ollama locally (optional offline check), pull base model, build `models/Modelfile.17bugs`.
- Author strict GBNF/JSON schemas for `SpecOutput`, `DesignOutput`, `CouncilOutput`, `PatchOutput`, and `RepairOutput`.
- Test replay reproducibility (`temp=0`, `top_k=1`, `seed=42`).

### Week 6 — Python Inference Bridge (`ml/bridge/`)
- Build typed stdin/stdout JSON-RPC bridge connecting Rust Core ↔ Python.
- Adapters: `OllamaAdapter`, `MlxAdapter`, `DeterministicFallbackAdapter` (zero dependencies).
- Add single-model lock & RAM probe so 16 GB M4 never loads two models simultaneously.

### Week 7 — UI/UX Design & Accessibility Auditor (`ml/design_audit/`)
- Automated contrast calculator (WCAG AA `4.5:1` body / `3:1` large text).
- Automated token checker (blocks raw `#000000/#ffffff`, `transition-all`, arbitrary spacing).
- Viewport overflow & `44pt` touch-target audit rules.

### Week 8 — Cross-Language Parity Gate
- Contract tests verifying Rust `serde` structs match Python `pydantic` v2 models byte-for-byte.
- **Proof:** `cargo test && ruff check && pytest` all exit `0` with Wi-Fi **OFF**.

---

## Month 3 (Weeks 9–12): Closed-Loop Self-Learning & First Fine-Tuned `17 Bugs` Adapter

### Week 9 — Verified Trace Ingestion & Offline RAG
- Enforce fail-closed gate: `council_verdict == APPROVED` AND `proof_exit_code == 0`.
- Capture both **success traces** and **bug-repair pairs** (`stderr → verified diff`).
- Index & tune SQLite FTS5 BM25 recall; verify top-K relevance on test queries.

### Week 10 — Dataset Curation & Open Data Verification
- Build `ml/training/prepare_dataset.py` (clean → license check → secret scan → SHA-256 dedupe → deterministic `80/20` split `seed=42`).
- Ingest Tier 1 (your own repos/traces) + Tier 2 (Rust/Python/WCAG/OWASP docs) + selected permissive Tier 3 coding pairs.
- Target initial fine-tune dataset: **500–1,000 verified examples**.

### Week 11 — First Local Apple M4 4-bit LoRA Run
- Auto-pause inference server, verify free RAM headroom.
- Run `ml/training/train_lora.py` on `Qwen2.5-Coder-3B-Instruct-4bit` (`r=16`, `alpha=32`, `batch_size=1`, `lr=1e-5`, `seed=42`).
- Log loss curve, RAM peak, duration, dataset SHA-256, and adapter SHA-256.

### Week 12 — Frozen Golden Eval Benchmark & Promotion Gate
- Create frozen eval set (never seen in training): coding tests, UI/UX audits, security refusals.
- Run `ml/eval/promote.py`: promote **only** if `candidate_score >= baseline_score` and `security_failures == 0`.

---

## Month 4 (Weeks 13–16): Deploy, Monitor, Workbench UI & v1.0 Sign-Off
- **Week 13:** `bugs17-deploy` — SHA-256 release manifests, atomic symlink swap, `rollback`, `backup`, `restore`.
- **Week 14:** `bugs17-server` + telemetry — `127.0.0.1:7170`, `/health`, RAM/latency/drift JSONL monitor.
- **Week 15:** Local Workbench UI — 7-stage rail, diff viewer, Council panel, sandboxed UI preview, Self-Learning monitor.
- **Week 16:** Full offline `SCENARIO_MATRIX.md` (`S01–S17`) audit, performance tuning, `v1.0.0` freeze.

---

## Months 5–12: Compounding Quality & Safe Evolution
- **Months 5–6:** Scale verified corpus (`500 → 5,000+`), add real bug-repair pairs, retrain v1.1 adapter, track eval trend line.
- **Months 7–9:** Add multi-file AST-aware diff planning (Tree-sitter in Rust), deeper UI/UX layout inspection, automated nightly offline evals (only when idle).
- **Months 10–12:** Full 2nd-generation benchmark review, archive superseded adapters, verify clean offline disaster-recovery rebuild from backup.
