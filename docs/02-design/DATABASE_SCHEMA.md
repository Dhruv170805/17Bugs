# Database & Storage Schema — 17 Bugs

## 1. Dual Offline Storage Strategy
- **Primary Structured Store:** Local **SQLite 3** in `WAL` mode (`.17bugs/ledger.db`) with **FTS5** full-text search for instant offline pattern recall.
- **Immutable Audit Logs:** Append-only **JSONL** streams (`.17bugs/logs/*.jsonl`) for human readability, crash recovery, and easy backup/diff.
- **Content-Addressed Blobs:** `.17bugs/objects/<sha256[0..2]>/<sha256>` for large specs, diffs, UI snapshots, and proof logs.

## 2. Entity-Relationship Diagram

```mermaid
erDiagram
    SPECS ||--o{ COUNCIL_RUNS : audited_by
    SPECS ||--o{ PATCHES : produces
    PATCHES ||--o{ PROOF_RUNS : verified_by
    PROOF_RUNS ||--o{ VERIFIED_TRACES : unlocks
    PROOF_RUNS ||--o{ DEPLOY_MANIFESTS : authorizes
    VERIFIED_TRACES ||--o{ ADAPTER_RUNS : trains

    SPECS {
        text spec_id PK
        text spec_hash UK
        text title
        text raw_problem
        text structured_json
        text created_at
    }
    COUNCIL_RUNS {
        text run_id PK
        text spec_id FK
        text overall_verdict
        int pass_count
        int blocked_count
        int rejected_count
        text lenses_json
        text created_at
    }
    PATCHES {
        text patch_id PK
        text spec_id FK
        text diff_hash
        text snapshot_ref
        text status
        text created_at
    }
    PROOF_RUNS {
        text proof_run_id PK
        text patch_id FK
        int exit_code
        text artifact_hash
        text checks_json
        int duration_ms
        text created_at
    }
    VERIFIED_TRACES {
        text trace_id PK
        text content_hash UK
        text stage
        text problem
        text solution
        text tags
        text source_model
        text proof_run_id FK
        text council_run_id FK
        text created_at
    }
    DEPLOY_MANIFESTS {
        text release_id PK
        text proof_run_id FK
        text target
        text artifact_hash
        text rollback_ref
        text status
        text created_at
    }
    ADAPTER_RUNS {
        text adapter_id PK
        text base_model
        int seed
        text dataset_hash
        real eval_score
        real baseline_score
        text promoted
        text created_at
    }
```

## 3. Hard Database Invariants
- `VERIFIED_TRACES` enforces a SQLite `CHECK` constraint + Rust-level guard:
  - Must reference a `PROOF_RUNS` row with `exit_code = 0`.
  - Must reference a `COUNCIL_RUNS` row with `overall_verdict = 'APPROVED'`.
- `content_hash` has a `UNIQUE` index so duplicate traces are safely deduplicated.
- FTS5 virtual table `verified_traces_fts` indexes `(stage, problem, tags)` for offline BM25 pattern recall.
- No secrets or `.env` contents are ever inserted into `SPECS`, `PATCHES`, or `VERIFIED_TRACES` (enforced by pre-insert secret scanner).
