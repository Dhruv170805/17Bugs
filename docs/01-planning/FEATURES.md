# Complete Feature Catalog — 17 Bugs

| Domain | Feature | Engine Owner | Offline? | Proof Gate |
| :--- | :--- | :--- | :---: | :--- |
| **Custom Model** | `17 Bugs` custom `Modelfile` (`temp=0`, `top_k=1`, `seed=42`, `num_ctx=8192`) | LLM Layer | Yes | Replay hash check |
| **Custom Model** | GBNF / JSON Schema grammar-constrained decoding | LLM + Python | Yes | Strict schema parse |
| **Custom Model** | Single-model hot swapper (respects 16 GB M4 RAM) | Python Bridge | Yes | RAM telemetry check |
| **Custom Model** | Zero-dependency deterministic fallback engine (works before Ollama install) | Rust Core | Yes | Unit tests |
| **Coding Agent** | Workspace file tree explorer (sandboxed read/write) | Rust Core | Yes | Path traversal tests |
| **Coding Agent** | Atomic multi-file unified diff generator & applier | Rust Core | Yes | Dry-run + snapshot test |
| **Coding Agent** | Pre-patch snapshot & instant 1-click undo | Rust Core | Yes | Revert integration test |
| **Coding Agent** | Bounded autonomous repair loop (`exit != 0` → diagnose → patch → re-verify) | Rust + Python | Yes | Max-iteration test |
| **UI/UX Engine** | Design token generator (semantic surface steps, 8pt grid, type scale) | Python + LLM | Yes | Token lint audit |
| **UI/UX Engine** | WCAG AA contrast & `44pt` touch-target automated auditor | Python | Yes | Unit tests on fixtures |
| **UI/UX Engine** | Sandboxed live preview (`Desktop` / `Tablet` / `Mobile` `320px+`) | Workbench UI | Yes | Manual + CSP check |
| **Multi-Devil Council** | 10-lens deterministic review engine (`Dev` → `Scope-Cutter`) | Rust Core | Yes | Golden rule tests |
| **Multi-Devil Council** | Explicit Scope-Cutter Rejection Ledger | Rust Core | Yes | Always emitted check |
| **Multi-Devil Council** | Secret/credential & unsafe code pattern scanner | Rust Core | Yes | Attack fixture tests |
| **Proof Engine** | Allowlisted non-shell `Command` runner (`cargo`, `pytest`, `ruff`, `tsc`) | Rust Core | Yes | Injection tests |
| **Proof Engine** | Content-addressed SHA-256 artifact & receipt store | Rust Core | Yes | Digest roundtrip test |
| **Self-Learning** | Proof-gated verified trace store (`exit=0` + `APPROVED` only) | Rust + SQLite | Yes | Negative rejection test |
| **Self-Learning** | Offline pattern recall (SQLite FTS5 BM25 + token overlap) | Rust Core | Yes | Retrieval accuracy test |
| **Self-Learning** | Deterministic `train.jsonl` / `valid.jsonl` exporter (80/20 fixed seed) | Python | Yes | Schema validator |
| **Self-Learning** | Apple Silicon **MLX-LM 4-bit LoRA** fine-tuning pipeline | Python | Yes | Dry-run + smoke eval |
| **Self-Learning** | Regression-proof eval benchmark & adapter promoter | Python + Rust | Yes | Promotion gate test |
| **Deploy & Monitor** | Proof-gated release manifest with checksums & rollback command | Rust Core | Yes | Rollback simulation |
| **Deploy & Monitor** | Atomic symlink swap for local releases | Rust Core | Yes | Swap & revert test |
| **Deploy & Monitor** | Structured JSONL telemetry, latency, RAM, and drift dashboard | Rust Core | Yes | Health endpoint test |
| **Deploy & Monitor** | Local backup/restore archive command (`bugs17 backup` / `restore`) | Rust Core | Yes | Roundtrip test |
| **CodeGraph Memory** | Incremental AST auto-indexing (Tree-sitter + SQLite `codegraph.db`) | Rust Core | Yes | Reindex hash test |
| **CodeGraph Memory** | Pre-patch impact & blast-radius trace (`bugs17 impact <symbol>`) | Rust Core | Yes | Caller/callee graph test |
| **Versioned Memory** | Version timeline (`v1 → v2 → v3`) for code, specs, UI & ADRs + time-travel diff/restore | Rust Core | Yes | Snapshot diff/revert test |
| **Offline Image Gen** | Local `mflux` / `diffusers` asset generator (fixed seed + auto LLM RAM swap) | Python (`ml/media/`) | Yes | RAM swap + SHA-256 test |
| **Ask-User-First Gate** | Interactive clarification prompt before guessing ambiguous specs/choices | Rust TUI + CLI | Yes | Ambiguity pause test |
| **Human-Brain-First** | Mentor / Deep Study modes: hints, explain-before-apply, Socratic recall checks | Rust + LLM | Yes | Policy checklist |
| **Visual Asset Skill** | SVG icon manager/optimizer + offline Unicode emoji map (`devil-ux` hygiene) | Rust + Python | Yes | SVG & a11y test |
| **Visual Asset Skill** | Photo optimizer (WebP/AVIF, resize, EXIF/GPS privacy strip, CLS dims) | Python + Rust | Yes | Roundtrip & EXIF test |
| **Logo Studio Skill** | Vector SVG logo variants (light/dark/mono) + favicon/Apple/PWA/Tauri icon exporter | Python + Rust | Yes | Multi-size export test |
| **Typography & Web Precision** | Optical type scale, `tabular-nums`, offline font hygiene, `clamp()` fluid sizing | Python + Rust | Yes | Token & CSS audit |
| **HTML/CSS/JS Rules Skill** | Semantic HTML, 8pt CSS tokens, strict TS/JS, `320px–1920px` resolution & CWV precision gates | Rust + Python | Yes | Static & `devil-ux` tests |
| **Intent & Auto-Correct** | Offline spell checker (shields code/paths) + personal typo lexicon + slow-think restatement | Rust Core | Yes | Fuzzy & shield unit tests |
