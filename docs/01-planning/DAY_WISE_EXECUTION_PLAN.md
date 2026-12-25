# Day-Wise Execution Plan — 17 Bugs (90 Days @ 3–4 Hours/Day)

> **Status:** Ready to start **Day 1** (`D01–D34` all locked, `0` open questions).
> **Daily Rule (Human-Brain-First):** Every day ends with (1) an **`exit 0` proof**, (2) a **5-minute mental-model note** of what *your brain* learned, and (3) a **suggested Git commit message** (manual review only — `D31`).

---

## Month 1 (Days 1–30): Rust Deterministic Core, CodeGraph, Council & Proof Gate

| Days | Focus (`3–4 hrs/day`) | Deliverable | Daily Proof Gate (`exit 0`) |
| :--- | :--- | :--- | :--- |
| **Day 1** | Cargo Workspace Bootstrap | `Cargo.toml`, `#![forbid(unsafe_code)]`, `bugs17-core` skeleton | `cargo check && cargo clippy -D warnings` |
| **Day 2** | Determinism & Crypto | SHA-256 hashing, canonical JSON, deterministic IDs | `cargo test -p bugs17-core` |
| **Day 3** | Path Sandbox & Confirm Gate | `resolve_safe_path()`, symlink escape blocker, manual confirm prompt (`D27`) | Traversal & symlink negative tests |
| **Day 4** | Secret & Injection Scanner | Secret regex/entropy + `curl \| sh` / `eval()` / `rm -rf` scanner | Attack fixture unit tests |
| **Day 5** | `bugs17-store` SQLite WAL | `.17bugs/ledger.db` schema, migrations, WAL mode, JSONL writer | Roundtrip + corruption skip tests |
| **Day 6** | Versioned Memory (`v1 → v2`) | Content-addressed object store + version timeline + diff/restore | Snapshot & time-travel revert test |
| **Day 7** | FTS5 Global Memory + Review | Global `verified_traces_fts` BM25 recall (`D32`) + Week 1 backup | Recall tests + `bugs17 backup` verify |
| **Day 8–9** | `bugs17-graph` CodeGraph Core | Tree-sitter Rust/Python/TS/CSS AST parser + per-project `codegraph.db` | Parse fixture repos exit `0` |
| **Day 10** | Incremental Auto-Indexer | SHA-256 file delta watcher (only re-parses changed files) | Modify-1-file delta test |
| **Day 11** | Blast-Radius Impact Query | `bugs17 impact <symbol>` callers/callees/edges traversal | Graph edge unit tests |
| **Day 12–13** | `bugs17-council` (Lenses 1–5) | `Dev`, `Security`, `Privacy`, `Hardware (16GB)`, `Network` rules | Golden rule & attack tests |
| **Day 14–15** | `bugs17-council` (Lenses 6–10) | `UX`, `QA`, `SRE`, `Honesty`, `Scope-Cutter` + `MD-001..010` linter | All 10 lenses + MD linter tests |
| **Day 16–17** | `bugs17-proof` Runner | Non-shell allowlisted `Command` runner (`cargo`/`pytest`/`ruff`/`tsc`) | Injection + timeout tests |
| **Day 18–19** | Bounded Repair Loop (`10` tries) | State machine: `exit != 0` → `stderr` tail → patch → re-verify (`D12`) | Max-10 fail-closed + snapshot test |
| **Day 20** | Patch Engine & Dry-Run Diff | Atomic multi-file diff preview + confirm (`D27`) + 1-click revert | Revert integration test |
| **Day 21–24** | `bugs17-cli` Commands | `init`, `index`, `impact`, `council`, `proof`, `history`, `backup` | CLI integration tests |
| **Day 25–28** | `bugs17-tui` (`ratatui`) Core | Light/Dark theme (`D15`), 7-stage rail, ask-user prompt, diff view | Compile + snapshot render tests |
| **Day 29** | Human-Brain-First Modes | `Mentor` (default), `Deep Study`, `Build + Verify` + recall check | Mode policy unit tests |
| **Day 30** | **Month 1 Gate & Backup** | Full `cargo clippy -D warnings && cargo test --workspace` + ADR sync | **Milestone 1–2 Signed Off (`exit 0`)** |

---

## Month 2 (Days 31–60): Local LLM (`14B`), Grammars, Python Bridge & Skill Packs

| Days | Focus (`3–4 hrs/day`) | Deliverable | Daily Proof Gate (`exit 0`) |
| :--- | :--- | :--- | :--- |
| **Day 31–32** | Local Ollama & `Modelfile.17bugs` | Pull `Qwen2.5-Coder-14B` (`Q4_K_M`) + `7B` fast profile; `temp=0`, `seed=42` | Local offline generation smoke check |
| **Day 33–35** | Strict GBNF / JSON Grammars | `SpecOutput`, `DesignOutput`, `CouncilOutput`, `PatchOutput`, `RepairOutput` | Grammar parse + golden replay tests |
| **Day 36–39** | Python Bridge (`ml/bridge/`) | Typed stdin/stdout JSON-RPC (`Ollama`, `MLX`, `DeterministicFallback`) | `ruff check && pytest` |
| **Day 40–42** | Single-Model RAM Guard | M4 16 GB RAM probe + single-model lock (zero dual-model OOM) | Mock low-RAM pause test |
| **Day 43–46** | Cross-Language Parity | Rust `serde` ↔ Python `pydantic` v2 byte-for-byte contract tests | Parity fixture suite exit `0` |
| **Day 47–51** | Skill Pack Loader (`models/skills/`) | Context-budget loader (2–3 packs/stage): Devil, Apple HIG/Motion/Math, Astryx, Chrome Web, OWASP, DDD, TDD, SQL | Context-limit & relevance tests |
| **Day 52–55** | UI/UX & Typography Auditor | WCAG `4.5:1`/`3:1` math, `8pt` grid, `clamp()`, `320px–1920px`, `MD-001..010` | Audit fixture tests |
| **Day 56–59** | Offline Wi-Fi-OFF Full Run | End-to-end Stages 1–5 with network physically disabled | `S01–S10` scenario checks exit `0` |
| **Day 60** | **Month 2 Gate & Backup** | Full Rust + Python + Grammar replay suite + Month 2 backup | **Milestone 3–4 Signed Off (`exit 0`)** |

---

## Month 3 (Days 61–90): Self-Learning LoRA, Image/Logo Studio, Deploy & v1.0

| Days | Focus (`3–4 hrs/day`) | Deliverable | Daily Proof Gate (`exit 0`) |
| :--- | :--- | :--- | :--- |
| **Day 61–64** | Safe GitHub/Open-Skill Sync | Manual `ml/training/sync_sources.py` (6 gates: SPDX, secret, injection, dedupe) | Negative injection/license tests |
| **Day 65–68** | Dataset Curation (`500–1,000`) | Tier 1 (your repos/traces) + Tier 2 (docs) + Tier 3 (permissive tested code) | `train_lora.py --dry-run` `exit 0` |
| **Day 69–72** | First Manual MLX 4-bit LoRA Run | Pause inference → train `7B-4bit` (`3B-4bit` fallback), `batch_size=1`, `seed=42` (`D33`) | Loss curve + SHA-256 adapter logged |
| **Day 73–75** | Frozen Eval & Promotion Gate | `ml/eval/promote.py` + `scoreboard.jsonl` (`80–90% pass@verify` tracking) | Promotion/rejection tests exit `0` |
| **Day 76–79** | Local Image Gen & Logo Studio | Optional `mflux` / `diffusers` with RAM swap + WebP/AVIF + EXIF strip + SVG/favicon/icon exporter (`D34`) | Swap + EXIF-strip + multi-size tests |
| **Day 80–83** | `bugs17-deploy` & Rollback | SHA-256 release manifests, atomic symlink swap, `bugs17 rollback`, auto-backup verify | Swap + rollback simulation exit `0` |
| **Day 84–86** | Monitoring & Telemetry | Structured JSONL logs, RAM/latency/drift dashboard inside TUI | Health & corruption recovery tests |
| **Day 87–89** | Full Scenario Audit (`S01–S17`) | Execute every row of `SCENARIO_MATRIX.md` + `MD-001..010` across all docs | All 17 scenarios exit `0` |
| **Day 90** | **`v1.0.0` Release Freeze** | Tag verified local release, archive backup, write retrospective ADR | **17 Bugs v1.0.0 Shipped** |

---

## Optional Future Track (Month 4+)
- Desktop UI wrapper (**Tauri + Rust**) reusing the exact same `bugs17-*` crates (zero core rewrite).
- Tiny **10M–50M** Transformer from-scratch study lab (hands-on weekend deep-learning sessions).
- Quarterly verified dataset expansion (`1,000 → 5,000+` `exit 0` traces) & adapter re-evaluation.
