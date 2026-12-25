# Security Requirements & Threat Model — 17 Bugs

## 1. Threat Model & Mitigations

| Threat | Impact | Deterministic Mitigation |
| :--- | :--- | :--- |
| Prompt injection tries to read `~/.ssh` or `.env` | Secret theft | Rust `resolve_safe_path()` canonicalizes + verifies prefix inside `workspace_root`; denies symlinks escaping root |
| LLM generates destructive command (`rm -rf`, `curl \| sh`) | OS damage | Proof runner uses an **exact allowlist** of binaries/subcommands via `Command::new(bin).args(...)` (no shell) |
| Secret accidentally logged into self-learning dataset | Credential leak | Pre-insert regex & entropy scanner blocks API keys, private keys, and tokens from SQLite/JSONL |
| Malicious HTML/JS in UI/UX preview | XSS / cookie theft | Preview iframe uses `sandbox="allow-scripts"` only (opaque origin, zero API access) |
| Unverified/poisoned trace degrades local model | Silent regression | Self-learning DB enforces `exit_code=0` + `APPROVED` + eval benchmark promotion gate |
| Network listener exposed on public Wi-Fi | Unauthorized access | Server binds strictly to `127.0.0.1:7170` with strict `Content-Length` limits |
| Corrupted JSONL or interrupted SQLite write | Data loss | SQLite `WAL` mode + atomic temp-file rename + defensive line parser |

## 2. Hard Compiler & Dependency Rules
- Rust workspace root enables `#![forbid(unsafe_code)]`.
- Dependencies pinned with `Cargo.lock` and `uv.lock` for offline reproducible builds.
- Zero hardcoded credentials; `.env` and `.17bugs/` excluded in `.gitignore`.
