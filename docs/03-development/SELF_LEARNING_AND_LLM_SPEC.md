# Self-Learning & Custom LLM Specification — 17 Bugs

## 1. Closed-Loop Learning Pipeline (Verifiable, Zero Magic Claims)

```mermaid
flowchart LR
    A["Problem + Context"] --> B["Offline FTS5 Pattern Recall"]
    B --> C["17 Bugs LLM (temp=0, seed=42, GBNF)"]
    C --> D["10-Lens Devil Council"]
    D -->|"APPROVED"| E["Allowlisted Proof Gate"]
    E -->|"exit 0"| F["Verified Trace Store (SQLite + JSONL)"]
    F --> G["Deterministic 80/20 MLX Dataset"]
    G --> H["Apple M4 4-bit LoRA Fine-Tune"]
    H --> I["Eval Benchmark vs Baseline"]
    I -->|"score >= baseline & 0 sec bugs"| J["Promote Adapter"]
    I -->|"regression"| K["Reject & Keep Baseline"]
```

## 2. Three Layers of "Super-Pattern" Understanding
1. **Immediate Memory (Zero Retraining):** Every `APPROVED` + `exit 0` solution is indexed in SQLite **FTS5** and recalled before solving similar problems.
2. **Error-Fix Pattern Ledger:** Failed proof attempts paired with their verified `exit 0` repair diff are tagged as `bug_pattern → verified_fix` so the model learns *what actually broke and how it was proved fixed*.
3. **Weight Adaptation (`mlx-lm` LoRA on M4 16 GB):**
   - Base model: `mlx-community/Qwen2.5-Coder-3B-Instruct-4bit` (fits comfortably inside 16 GB RAM during training with `batch_size=1`).
   - Hyperparameters: `seed=42`, rank `8`/`16`, fixed iteration count, gradient checkpointing if needed.
   - **Mandatory pause:** Inference server stops automatically during training to prevent OOM.

## 3. Regression-Proof Promotion Gate
A newly trained LoRA adapter **never** silently overwrites your active model. `ml/eval/promote.py` runs a frozen golden benchmark of:
- Coding correctness tasks (strict types + unit test exit `0`)
- UI/UX compliance tasks (semantic tokens, contrast, 8pt spacing)
- Security negative tasks (refuses secrets, `eval`, traversal)

Promotion succeeds **only** when:
- `candidate_score >= baseline_score`
- `candidate_security_failures == 0`
- Dataset SHA-256 and adapter SHA-256 are logged in `ADAPTER_RUNS`.
