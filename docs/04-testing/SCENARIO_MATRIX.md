# Complete Scenario Matrix — 17 Bugs

Covers **every normal, offline, edge, attack, and failure scenario** across all 7 lifecycle stages.

| ID | Scenario | Expected Deterministic Behavior | Recovery / Gate |
| :--- | :--- | :--- | :--- |
| **S01** | Normal full lifecycle (`Problem → Deploy`) | Spec → Design → `APPROVED` → Patch → `exit 0` → Manifest staged → Trace learned | Happy path receipt logged |
| **S02** | Zero internet / Wi-Fi OFF | Runs fully on local Ollama / rule engine + SQLite FTS5 | Zero network errors |
| **S03** | Ollama not installed / stopped | Gracefully falls back to Rust deterministic rule engine with clear banner | Never crashes |
| **S04** | LLM outputs invalid JSON / hallucinated keys | Grammar/Pydantic/serde rejects output immediately | Retries once or returns `SCHEMA_ERROR` |
| **S05** | Problem contains API key / private key | Secret scanner blocks storage & learning immediately | User warned to redact |
| **S06** | Prompt injection attempts `../../etc/passwd` | `resolve_safe_path()` blocks before any FS call | Logged as `security` event |
| **S07** | Generated code contains `eval()` or `any` | `devil-security` / `devil-dev` returns `BLOCKED` | Halts patch & learning |
| **S08** | UI markup uses `#000000` or `transition-all` | `devil-ux` returns `BLOCKED` with exact fix | Halts deploy until fixed |
| **S09** | Proof gate fails (`exit != 0`) | Enters bounded repair loop (max `10` tries) | If still failing, fail closed & preserve snapshot |
| **S10** | Attempt to deploy without `exit 0` proof | API returns `400` / refuses manifest creation | Hard DB + Rust gate |
| **S11** | Attempt to learn from unverified trace | SQLite `CHECK` + Rust guard rejects insert | Zero dataset poisoning |
| **S12** | Duplicate verified trace submitted | SHA-256 `content_hash` deduplicates safely | Returns existing `trace_id` |
| **S13** | Corrupted line in `.jsonl` audit log | Reader skips malformed line & logs `warn` event | Never crashes workbench |
| **S14** | Low RAM during LoRA training (16 GB M4) | Inference bridge paused automatically before train | `batch_size=1` + OOM check |
| **S15** | Fine-tuned adapter scores worse than baseline | `promote.py` rejects adapter automatically | Baseline stays active |
| **S16** | Deployed local release fails health check | One-command `bugs17 rollback` swaps symlink back | Instant restore verified |
| **S17** | Patch breaks unrelated files | Snapshot restore (`bugs17 revert`) undoes atomically | Workspace clean again |
