# Requirements Specification — 17 Bugs

## 1. Functional Requirements (`FR-*`)

### Stage 1: Problem Statement & Specification
- **FR-001:** Accept a raw user problem statement (text, file path inside sandbox, or structured form) and normalize it into a versioned `SpecDocument` with unique SHA-256 `spec_hash`.
- **FR-002:** Generate testable acceptance criteria, explicit constraints, assumptions, and non-goals using strict grammar-constrained output.
- **FR-003:** Automatically recall up to `K=5` matching verified past specs/fixes from offline SQLite FTS5 memory before drafting.

### Stage 2: Architecture & UI/UX Design
- **FR-010:** Produce a modular architecture blueprint separating domain logic, storage, IPC/API, and UI layers.
- **FR-011:** Generate semantic UI/UX design tokens (surface steps, spacing scale `4/8/16/24/32/48`, typography, semantic status colors) — no raw `#000000`/`#FFFFFF`.
- **FR-012:** Render UI prototypes inside a strictly isolated sandboxed preview (`sandbox="allow-scripts"`, no `allow-same-origin`).
- **FR-013:** Automatically audit generated UI/UX for WCAG AA contrast (`>= 4.5:1` body, `>= 3:1` large text), `44pt` mobile touch targets, `prefers-reduced-motion`, and zero horizontal overflow down to `320px`.

### Stage 3: 10-Lens Multi-Devil Council
- **FR-020:** Evaluate every spec, architecture, code patch, and UI artifact through all **10 Devil Lenses** (`Dev`, `Security`, `Privacy`, `Hardware/Memory`, `Network`, `UX/Design`, `QA`, `SRE`, `Cost/Honesty`, `Scope-Cutter`).
- **FR-021:** Emit deterministic structured verdicts (`APPROVED`, `BLOCKED`, `REJECTED`) with exact rule IDs, findings, and remediation steps.
- **FR-022:** Always produce an explicit **Scope-Cutter Rejection List** documenting complexity refused before implementation.

### Stage 4: Deterministic Code & Agentic Patch Engine
- **FR-030:** Generate unified diffs / typed patches strictly scoped to files inside the configured `workspace_root`.
- **FR-031:** Require explicit schema validation (`PatchOutput`) before any file mutation; reject malformed patches atomically.
- **FR-032:** Support dry-run preview mode and automatic pre-patch snapshot backup for one-click revert.

### Stage 5: Proof & Verification Gate
- **FR-040:** Execute allowlisted verification suites (`cargo check`, `cargo test`, `cargo clippy -- -D warnings`, `ruff check`, `pytest`, `tsc --noEmit`) using non-shell `Command` execution.
- **FR-041:** Capture exact `exit_code`, duration, bounded `stdout`/`stderr` tails, and compute a SHA-256 `artifact_hash`.
- **FR-042:** Run a **bounded deterministic repair loop** (default max `10` iterations) feeding failure logs back into the LLM repair mode; fail closed with diagnostic report and preserved snapshot if max iterations exhaust without `exit 0`.

### Stage 6: Deployment & Rollback
- **FR-050:** Refuse to stage or deploy any release without a valid `proof_run_id` (`exit_code == 0`) **and** `council_verdict == APPROVED`.
- **FR-051:** Generate an immutable `DeployManifest` containing SHA-256 checksums, target (`local-binary`, `local-server`, `docker-local`), timestamp, and explicit rollback command.
- **FR-052:** Perform atomic release swap (symlink flip) and support single-command rollback to the previous verified release.

### Stage 7: Monitoring & Closed-Loop Self-Learning
- **FR-060:** Record structured JSONL telemetry (latency, memory usage, proof pass rate, council block rate, model drift signals).
- **FR-061:** Expose local loopback health endpoint (`GET /api/v1/health`) reporting Rust core, Python bridge, Ollama availability, RAM headroom, and memory trace count.
- **FR-062:** Ingest traces into the self-learning store **only** when `proof_exit_code == 0` and `council_verdict == APPROVED`, deduplicated by SHA-256 `content_hash`.
- **FR-063:** Export deterministic `train.jsonl` / `valid.jsonl` splits (fixed seed) and execute Apple M4 `mlx-lm` 4-bit LoRA fine-tuning.
- **FR-064:** Run a deterministic eval benchmark comparing `candidate_adapter` vs `active_baseline`; promote **only** if pass rate `>= baseline` and security violations `== 0`.

---

## 2. Non-Functional Requirements (`NFR-*`)

| ID | Category | Requirement | Verification |
| :--- | :--- | :--- | :--- |
| **NFR-001** | Offline Capability | 100% functional with Wi-Fi / Ethernet disabled | Disconnect test in `SCENARIO_MATRIX.md` |
| **NFR-002** | Determinism | Same input + same model + `seed=42` + `temp=0` yields identical Rust council & proof hashes; replay logs byte-exact | Golden replay test suite |
| **NFR-003** | Security | Zero `unsafe` Rust (`#![forbid(unsafe_code)]`); zero raw shell interpolation; fail-closed path sandbox | Static audit + traversal unit tests |
| **NFR-004** | Memory | Peak steady-state RAM `<= 12.5 GB` on 16 GB M4 (single local LLM active) | Telemetry check during proof run |
| **NFR-005** | Reliability | Crash recovery via SQLite WAL + append-only JSONL; malformed line skip never crashes reader | Corruption injection test |
| **NFR-006** | Modularity | Every source file `<= 500` LOC; zero `any` in TS, strict type hints in Python | CI/local lint rule |
| **NFR-007** | Cost | `$0/month` local baseline; zero mandatory paid API keys | Env inspection test |
