# API & IPC Specification — 17 Bugs

## 1. Network Boundary
- Server binds **strictly to loopback** `127.0.0.1:7170` (never `0.0.0.0` by default).
- Every request/response uses strict JSON validated by Rust `serde` + Python `pydantic` v2.
- All mutating endpoints reject oversized payloads (`max 2 MB`) and unknown fields (`deny_unknown_fields`).

## 2. REST Endpoints (`/api/v1/*`)

| Method | Path | Purpose | Gate / Auth |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/health` | Status of Rust core, SQLite, Python bridge, Ollama, RAM headroom | Local loopback |
| `POST` | `/api/v1/specs` | Normalize problem statement + recall FTS5 patterns | Schema + secret scan |
| `POST` | `/api/v1/design` | Generate architecture blueprint + semantic UI tokens + preview HTML | Schema + WCAG audit |
| `POST` | `/api/v1/council` | Run deterministic 10-lens Devil Review Council | Pure rule engine |
| `POST` | `/api/v1/patches/plan` | Generate sandboxed unified diff (dry-run only) | Path allowlist |
| `POST` | `/api/v1/patches/apply` | Snapshot + atomically apply approved patch | Requires `APPROVED` council |
| `POST` | `/api/v1/patches/revert` | Restore pre-patch snapshot | Local snapshot ID |
| `POST` | `/api/v1/proof/run` | Execute allowlisted proof suite (`cargo`/`pytest`/`ruff`/`tsc`) | Non-shell allowlist |
| `GET` | `/api/v1/learning/traces` | List or FTS5-search (`?q=...`) verified traces | Read-only |
| `POST` | `/api/v1/learning/promote` | Store verified trace (exit-0 + APPROVED only) | Fail-closed DB gate |
| `POST` | `/api/v1/learning/train` | Export dataset + trigger MLX LoRA job (pauses inference) | Dataset hash check |
| `POST` | `/api/v1/deploy/stage` | Create signed/hashed release manifest + rollback ref | Requires `exit_code=0` |
| `POST` | `/api/v1/deploy/rollback` | Atomically switch symlink to previous verified release | Manifest checksum |
| `GET` | `/api/v1/monitor/events` | Stream/fetch structured JSONL telemetry events | Read-only |

## 3. Rust ↔ Python Bridge Protocol (stdin/stdout JSON-RPC)
- Rust spawns the Python bridge with explicit arguments (no shell).
- One newline-delimited JSON request in → one schema-validated JSON response out.
- Hard timeout: `120s` for inference, `30s` for UI/UX audits, configurable for LoRA training.
- On bridge crash/timeout, Rust returns structured error `BRIDGE_TIMEOUT` or `BRIDGE_UNAVAILABLE` and offers deterministic offline rule fallback.
