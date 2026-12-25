# Deep LLM & Coding-Model Details — Missing Questions Audit

> Brutal honesty check: before building Month 2–3's real model & training engine, these **12 deep LLM internals** must be decided explicitly. Ignoring any of them breaks real-world local model quality.

---

## Complete Checklist of Deep LLM / Coding-Model Gaps

| # | Area | Exact Real-World Risk If Ignored | Status |
| :---: | :--- | :--- | :---: |
| **G01** | **Storage / 24 GiB Free Disk Blocker** | Free ~20–30 GB on internal SSD before Month 2 model pulls. | `LOCKED` |
| **G02** | **Chat Template & Special Tokens** | Lock Qwen ChatML (`<\|im_start\|>` / `<\|im_end\|>`) with explicit EOS stop tokens verified by roundtrip tokenizer test before training. | `LOCKED` |
| **G03** | **Adapter → Serving Format (`MLX` vs `GGUF`)** | Serve fine-tuned adapters directly via **`mlx-lm` natively on Apple Silicon** (no fragile GGUF conversion). Keep Ollama optional for cross-platform non-Mac targets. | `LOCKED` |
| **G04** | **Diff / Patch Output Format** | **Exact Search/Replace blocks** (`<<<SEARCH` / `===` / `>>>REPLACE`) validated for unique match inside target file before applying. | `LOCKED` |
| **G05** | **Tool-Calling Protocol** | **Multi-tool batch calls per turn** validated strictly as a JSON/GBNF array: Rust validates *every* call against schema + sandbox **before** executing any write; rolls back snapshot on partial failure. | `LOCKED` |
| **G06** | **Context Window & KV-Cache RAM Math** | **`num_ctx = 8,192` tokens** with **`q8_0` quantized KV cache** (safe headroom for `14B` on 16 GB M4). | `LOCKED` |
| **G07** | **Dataset Mix & Leakage Prevention** | **Repo / file-hash-grouped 80/20 split** (`seed=42`) — never random row split — so near-duplicate files never leak into `valid.jsonl`. | `LOCKED` |
| **G08** | **Negative / Refusal & Repair Ratios** | **50% coding/tests · 25% bug-repair (`stderr → fix`) · 15% UI/UX & docs · 10% security refusals.** | `LOCKED` |
| **G09** | **Golden Eval Set Size & Contamination** | **100 frozen golden tasks** (never in train set), tracking both `pass@1` and `pass@verify(10)` + latency/tokens-per-sec. | `LOCKED` |
| **G10** | **Hung Generation / Loop Watchdog** | Hard `max_tokens=4096`, `repeat_penalty=1.05`, repetition detector, and wall-clock watchdog auto-aborting stuck `mlx-lm` / Ollama calls. | `LOCKED` |
| **G11** | **Multi-File Refactoring Strategy** | Decompose multi-file edits using **CodeGraph topological order** (dependencies first → callers last) with atomic snapshot revert. | `LOCKED` |
| **G12** | **In-TUI Feedback Labeling** | 1-keystroke TUI labels: **`a`** accept-to-dataset, **`f`** I-fixed-it repair pair, **`r`** reject-bad. | `LOCKED` |

---

## Status: G01–G12 Locked · Round 2 Deep ML Internals (`G13`–`G22`)

| # | Area | Exact Real-World Risk If Ignored | Status |
| :---: | :--- | :--- | :---: |
| **G13** | **LoRA Target Modules & LR Schedule** | **All-linear LoRA** (`q/k/v/o/gate/up/down`, `r=16`, `alpha=32`, cosine decay + warmup). | `LOCKED` |
| **G14** | **Completion-Only Loss Masking** | **`mask_prompt=True`** — computes cross-entropy loss **only** on assistant response tokens. | `LOCKED` |
| **G15** | **Catastrophic Forgetting & Replay Buffer** | Mix **20% frozen verified anchor replay** into every LoRA training run. | `LOCKED` |
| **G16** | **Metal FP16 Reproducibility Caveat** | Even at `temp=0`, GPU Metal rounding can vary slightly across macOS/MLX updates. Pin exact `mlx-lm` version, model SHA-256, and tolerate only proof-equivalent outputs. | `LOCKED` |
| **G17** | **Immutable Model Weight Pinning** | Silent upstream model updates invalidate eval baselines. Store SHA-256 of base weights in `ADAPTER_RUNS`; refuse to run if digest mismatches. | `LOCKED` |
| **G18** | **8,192-Token Context Budget Allocation** | Priority order when truncating: **(1) System/Schema → (2) Target File + CodeGraph Symbols → (3) Proof `stderr` → (4) FTS5 Recalls → (5) Skill Packs → (6) Chat History**. | `LOCKED` |
| **G19** | **AST Pre-Write Syntax Gate** | Parse generated Rust/Python/TS/HTML with **Tree-sitter** *in memory* before writing to disk; reject truncated/broken braces instantly. | `LOCKED` |
| **G20** | **Best-of-N Proof-Ranked Generation** | Trigger **Best-of-3 candidate patches** automatically when a proof fails after **attempt 2**, ranked by Council + Proof Gate `exit 0`. | `LOCKED` |
| **G21** | **Quantization Precision (`7B Q8` vs `14B Q4`)** | **`14B Q4_K_M` (~9 GB)** default for reasoning + **`7B Q8_0` (~8.1 GB)** optional high-precision profile. | `LOCKED` |
| **G22** | **Extended Real-World Metrics** | Track `compile_rate`, `test_pass_rate`, `repair_avg`, `hallucinated_import_rate`, `tok/s`, `peak_ram_gb` + monthly blind review of 10 random outputs. | `LOCKED` |

---

## Status: ALL 22/22 DEEP LLM & ML GAPS LOCKED (`0` Open Technical Gaps)
