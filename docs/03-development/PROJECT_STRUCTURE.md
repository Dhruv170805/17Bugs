# Project Structure — 17 Bugs (Planned Codebase)

```text
17Bugs/
├── README.md
├── CHANGELOG.md
├── TODO.md
├── Cargo.toml                  # Rust workspace manifest (created in M1)
├── Cargo.lock                  # Reproducible offline crate lockfile
├── .env.example
├── .gitignore
├── crates/                     # Rust Deterministic Core
│   ├── bugs17-core/            # SHA-256, canonical JSON, safe path sandbox, types
│   ├── bugs17-store/           # SQLite WAL + FTS5 + JSONL audit logs + object store
│   ├── bugs17-council/         # 10-lens deterministic Multi-Devil Council engine
│   ├── bugs17-proof/           # Non-shell allowlisted proof runner + repair loop
│   ├── bugs17-deploy/          # Release manifests, symlink swap, rollback, backup
│   ├── bugs17-server/          # Loopback HTTP API (127.0.0.1:7170)
│   └── bugs17-cli/             # `bugs17` CLI entrypoint
├── ml/                         # Python AI, Self-Learning & UI/UX Audit (3.13 + uv)
│   ├── pyproject.toml
│   ├── bridge/                 # Ollama, llama.cpp, MLX & deterministic fallback
│   ├── design_audit/           # WCAG contrast, 8pt spacing, touch target auditor
│   ├── training/               # Dataset exporter + Apple M4 MLX 4-bit LoRA trainer
│   └── eval/                   # Regression benchmark & adapter promotion gate
├── models/                     # LLM Language & Grammar Layer
│   ├── Modelfile.17bugs        # Custom local model persona & decoding params
│   └── grammars/               # Strict GBNF & JSON schemas for structured output
├── workbench/                  # Optional lightweight local Web UI (talks to 127.0.0.1)
└── docs/
    ├── 01-planning/
    ├── 02-design/
    ├── 03-development/
    ├── 04-testing/
    ├── 05-deployment/
    ├── 06-maintenance/
    └── 07-decisions/
```
