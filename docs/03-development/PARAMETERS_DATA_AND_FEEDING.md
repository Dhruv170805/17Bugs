# Parameters, Data Sources & Feeding Pipeline — 17 Bugs

> Exact engineering specification for **model parameter counts**, **decoding & LoRA hyperparameters**, **training dataset sizes**, **open data sources**, and the **offline feeding pipeline** tuned for **Apple M4 · 16 GB Unified RAM**.

---

## 1. Model Parameter Sizes (What Fits Your Apple M4 · 16 GB RAM)

You **do not** train a 7B+ model from scratch on 16 GB RAM. You start from an **open-weight base model** and adapt it with **LoRA** (small trainable adapter weights) + **SQLite FTS5 verified memory**.

| Role | Recommended Base Model | Total Parameters | Quantized RAM (4-bit) | Trainable LoRA Params (`r=16`) | Speed on M4 |
| :--- | :--- | :---: | :---: | :---: | :--- |
| **Daily Coding + Agents (Inference)** | `Qwen2.5-Coder-7B-Instruct` | **7.6B** | `~4.7 GB` | `~20M–40M` (`<0.6%`) | Fast |
| **Heavy Reasoning / UI-UX (Inference)** | `Gemma-3-12B-IT` or `Qwen3-8B` | **8B–12B** | `~5.2–8.0 GB` | Adapter optional | Medium |
| **Max Local Ceiling (Inference Only)** | `Qwen2.5-Coder-14B-Instruct` | **14.7B** | `~9.0 GB` | Not recommended to train on 16 GB | Slower |
| **Primary Self-Learning LoRA Trainer** | `Qwen2.5-Coder-3B-Instruct-4bit` | **3.1B** | `~2.0 GB` base (`~6–9 GB` peak train) | **`~15M–30M` params** | Comfortable |
| **Tiny From-Scratch Lab Model** | Custom GPT-style decoder | **10M–50M** | `< 0.5 GB` | All params | Fast (educational only) |

> [!NOTE]
> **Rule on 16 GB M4:** Keep only **one active local LLM** loaded in RAM at a time. Pause inference automatically while running `mlx-lm` LoRA training.

---

## 2. Exact Hyperparameters

### A. Deterministic Decoding Parameters (`models/Modelfile.17bugs`)
| Parameter | Value | Why |
| :--- | :---: | :--- |
| `temperature` | `0` | Greedy decoding — removes random token sampling |
| `top_k` | `1` | Always pick highest-probability valid token |
| `top_p` | `1.0` | No stochastic nucleus filtering needed when `top_k=1` |
| `seed` | `42` | Fixed RNG seed for reproducible runs |
| `num_ctx` | `8192` | Fits spec + recalled FTS5 patterns + code diff safely inside 16 GB RAM |
| `repeat_penalty` | `1.05` | Reduces degenerate loops without scrambling code syntax |

### B. Apple M4 LoRA Fine-Tuning Parameters (`ml/training/train_lora.py`)
| Parameter | Value (16 GB Safe) | Why |
| :--- | :---: | :--- |
| `lora_rank (r)` | `16` (or `8` for small data) | Strong pattern capacity without overfitting |
| `lora_alpha` | `32` (`2 × r`) | Standard stable LoRA scaling |
| `lora_dropout` | `0.05` | Light regularization |
| `batch_size` | `1` | Prevents OOM spikes on 16 GB Unified RAM |
| `grad_accumulation` | `4–8` | Simulates effective batch size `4–8` |
| `learning_rate` | `1e-5` to `2e-5` | Safe fine-tune rate (avoids catastrophic forgetting) |
| `iters / epochs` | `200–600` iters (start at `100`) | Stop early if validation loss stops improving |
| `max_seq_length` | `2048` (bump to `4096` if RAM allows) | Keeps M4 training fast and stable |
| `split_ratio` | `80% train / 20% valid` (fixed `seed=42`) | Honest holdout evaluation |

---

## 3. How Much Data You Actually Need

| Stage / Goal | Minimum Useful Data | Strong Production Quality | What Format |
| :--- | :---: | :---: | :--- |
| **Offline FTS5 Memory (RAG)** | **10–50** verified traces | **500–5,000+** traces | `SQLite FTS5` + JSONL |
| **Style / Format LoRA (e.g. Devil Council format)** | **200–500** examples | **1,000–3,000** examples | Chat JSONL (`system/user/assistant`) |
| **Domain Coding LoRA (Rust + Python + TS + UI/UX)** | **2,000–5,000** examples | **10,000–50,000** verified examples | Verified `problem → diff → exit 0` JSONL |
| **Bug-Repair LoRA (`stderr → verified fix`)** | **1,000** pairs | **5,000–20,000** pairs | `(error_log, broken_code) → fixed_diff` |
| **Tiny From-Scratch Model (educational)** | **50 MB–200 MB** raw text | **1 GB+** clean code/text | Plain text tokenized locally |

> [!WARNING]
> **Quality beats volume:** **500 verified `exit 0` examples** consistently outperform **50,000 noisy, unverified scraped snippets** for local LoRA fine-tuning.

---

## 4. Clean, Legal, Offline-Ready Data Sources

### Tier 1: Your Own Highest-Value Data (Private & Exact Fit)
1. **Your own `17 Bugs` verified traces** — every task that passes `APPROVED` + `exit 0`.
2. **Your own Rust / Python / TypeScript repositories** — clean commits, tests, PR diffs, and ADRs (excluding `.env`, secrets, and vendor folders).
3. **Your own Devil Council reviews & UI/UX design tokens** — teaches your exact taste, spacing, and standards.

### Tier 2: Official Open Docs (Permissive Licenses — Great for FTS5 Memory + Grounding)
- **Rust:** The Rust Book, Rust Reference, Clippy lint docs (`MIT` / `Apache-2.0`).
- **Python:** Official Python docs, Pydantic v2 docs, `pytest` / `ruff` guides.
- **UI/UX & Accessibility:** W3C WCAG 2.2 specs, MDN Web Docs (`CC-BY-SA`), Apple HIG rules summary.
- **Security:** OWASP Cheat Sheet Series (`CC-BY-SA`), CWE Top 25 descriptions.

### Tier 3: Open Fine-Tuning Datasets (Download Once, Verify Locally)
- **Code & Instruction Datasets** on Hugging Face (check each dataset's license before use!):
  - **The Stack v2** / **StarCoderData** (permissively licensed source code)
  - **CodeContests** / **APPS** / **MBPP** / **HumanEval** (tasks *with executable unit tests* — perfect for `exit 0` filtering!)
  - **Magicoder / Evol-Instruct-Code** (instruction-following coding pairs)
  - **SWE-bench / CommitPackFT** (real `(bug/issue → patch)` examples)

---

## 5. Exact Data Feeding Pipeline (Step-by-Step)

```mermaid
flowchart LR
    S["1. Collect (Your Repos / Docs / Open Datasets)"] --> C["2. Clean & Normalize (UTF-8, strip binaries/comments)"]
    C --> SEC["3. Secret & License Gate (block keys, tokens, .env)"]
    SEC --> D["4. Deduplicate (SHA-256 content_hash)"]
    D --> V{"5. Verify / Tag"}
    V -->|"Docs / Guides"| FTS["SQLite FTS5 Knowledge Base (Instant Recall)"]
    V -->|"Code + Exit 0 + Council APPROVED"| JSONL["train.jsonl / valid.jsonl (80/20 seed=42)"]
    JSONL --> T["mlx-lm 4-bit LoRA Train (M4 16GB)"]
    T --> E["Golden Eval Benchmark"]
    E -->|"score >= baseline & 0 sec bugs"| P["Promote Adapter"]
```

### The 3 Exact Ways to Feed Data Into `17 Bugs`
1. **Automatic Live Capture (Best & Safest):**
   - Whenever you complete a task in **17 Bugs** and it passes `council = APPROVED` + `proof = exit 0`, it is automatically saved to `.17bugs/ledger.db` (FTS5) and `.17bugs/logs/verified-traces.jsonl`.
2. **Bulk Local Repo / Docs Ingestion (`bugs17 ingest`):**
   - Point **17 Bugs** at any local folder (`~/my-projects/` or downloaded docs).
   - Rust scans safely → skips `.env`, `node_modules`, `target/`, secrets → chunks docs into `512–1024` token passages → indexes into SQLite **FTS5** for immediate offline recall.
3. **Training Dataset Import (`ml/training/prepare_dataset.py`):**
   - Converts verified traces + permissively licensed open JSONL files into strict chat format:
   ```json
   {
     "messages": [
       { "role": "system", "content": "17 Bugs Verified Pattern (exit_code=0, council=APPROVED)" },
       { "role": "user", "content": "Problem statement + constraints + error log (if repair)" },
       { "role": "assistant", "content": "Verified structured spec, diff, or UI token output" }
     ],
     "metadata": {
       "content_hash": "sha256...",
       "license": "MIT",
       "proof_exit_code": 0
     }
   }
   ```
   - Runs `python3 ml/training/train_lora.py --dry-run` first to validate **100% of rows** before touching weights.
   - Runs `eval/promote.py` after training so a worse model is **never** promoted.
