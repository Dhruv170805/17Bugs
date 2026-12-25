# Open Coding Models, Astryx, Chrome Modern Web, Apple Physics & Math Skill Pack — 17 Bugs

> Adds **permissive teacher/base model strategy**, **Meta Astryx**, **Chrome/Chromium Modern Web**, **Apple Fluid Motion**, and the **exact math & physics behind motion, typography, and color** into **`17 Bugs`** (`models/skills/` + SQLite FTS5).

---

## 1. Open-Source Coding Models & Training Strategy

| Track | Models (Check License Before Use) | Role in `17 Bugs` | Hardware Fit (M4 16 GB) |
| :--- | :--- | :--- | :--- |
| **Primary Inference** | `Qwen2.5-Coder-14B-Instruct` (`Q4_K_M`, Apache-2.0) | Max-quality daily coding, review & repair (`temp=0`, `seed=42`) | `~9.0 GB` RAM |
| **Fast Inference / Teacher** | `Qwen2.5-Coder-7B-Instruct` (Apache-2.0) | Fast coding & **verified** synthetic trace generation | `~4.7 GB` RAM |
| **Primary LoRA Trainer** | `Qwen2.5-Coder-7B-4bit` (`3B-4bit` fallback) | Local `mlx-lm` 4-bit QLoRA weight adaptation | `batch_size=1`, inference paused |
| **Optional Open Alternatives** | `StarCoder2` (BigCode OpenRAIL), `CodeLlama` (Llama license), `DeepSeek-Coder` (check model-specific license) | Secondary benchmark comparisons & domain testing | Single active model at a time |
| **From-Scratch Lab (Learning)** | Custom **10M–50M** param GPT-style Transformer (`PyTorch` / `MLX`) | Hands-on **Human-Brain-First** lab to learn tokenizers, attention & backprop from zero | `< 0.5 GB` RAM |

> [!NOTE]
> **Verified Distillation Rule:** Outputs from open teacher models only enter `train.jsonl` if they pass **10-Lens Devil Council `APPROVED`** AND **`exit 0` compiler/unit tests** — never distill unverified text.

---

## 2. Meta Astryx Design System Skill (`models/skills/astryx/`)
- Covers **`@astryxdesign/core`**, **`@stylexjs/stylex`**, **`@astryxdesign/cli`**, and **`@astryxdesign/theme-*`**.
- Rules indexed offline in FTS5:
  - CSS cascade layer ordering & theme token overrides
  - Zero runtime style bloat (compiled atomic StyleX `xstyle` overrides)
  - Component accessibility & upgrade/migration discipline

---

## 3. Chrome / Chromium Modern Web Skill (`models/skills/chrome-modern-web/`)
Offline distillation of **web.dev / Chrome DevTools** engineering guides:
- **Core Web Vitals:** LCP (`< 2.5s`), INP (`< 200ms`), CLS (`< 0.1`), render-blocking elimination, responsive image decoding.
- **Accessibility (`a11y`):** Semantic HTML, ARIA state integrity, focus-visible rings, keyboard navigation traps, screen-reader testing.
- **Security & Cookies:** `HttpOnly`, `Secure`, `SameSite`, `Partitioned`, CSP headers, HTTPS/TLS hygiene.
- **Performance & Memory:** Avoiding DOM/listener leaks, detached nodes, layout thrashing, and idle polling.

---

## 4. Apple Open-Source & Fluid Physics / Math Behind Motion (`models/skills/physics-math-ui/`)

Grounded in **Apple HIG / Designing Fluid Interfaces**, **Swift/MLX** open ecosystems, and **exact physics/math** so both `17 Bugs` and the **user's own brain** understand *why* interfaces feel natural:

### A. Damped Harmonic Oscillator (Physical Springs — Never Fixed Easing)
$$m \ddot{x} + c \dot{x} + k (x - x_{\text{target}}) = 0$$
- **Stiffness ($k$):** Controls snap speed (how tightly the spring pulls toward target).
- **Damping ($c$):** Controls overshoot/bounce (`dampingRatio` $\zeta = \frac{c}{2\sqrt{km}}$; $\zeta = 1$ critically damped, zero wobble).
- **Velocity Handoff:** Initial velocity $\dot{x}_0$ comes directly from the user's pointer velocity over the last `~100ms`.

### B. Momentum Projection (Gesture Release Target)
$$x_{\text{rest}} = x_0 + \frac{v_0 \cdot d}{1 - d}$$
where $d \in (0,1)$ is the deceleration factor (typically `0.998` per ms for Apple-style scroll momentum).

### C. Elastic Rubber-Banding (Boundary Resistance)
$$f(x, d, c) = \frac{x \cdot d \cdot c}{d + c \cdot |x|}$$
Prevents harsh hard clamps when pulling past scroll or sheet limits.

### D. WCAG 2.2 Relative Luminance & Contrast Math
$$L = 0.2126 R + 0.7152 G + 0.0722 B \quad\text{and}\quad \text{Contrast} = \frac{L_{\text{light}} + 0.05}{L_{\text{dark}} + 0.05}$$
- Body text requires **Contrast $\ge 4.5:1$**; large text (`>= 18pt` or `14pt` bold) and UI controls require **$\ge 3.0:1$**.

### E. Fluid Typography Interpolation (`clamp()`)
Linearly maps viewport width `vw` between min/max font sizes without abrupt breakpoint jumps, paired with `8pt` / `4pt` spatial ratios.
