# Typography, HTML/CSS/JS, Resolution & Precision Standards Skill — 17 Bugs

> Built-in engineering & design skill enforced across **LLM generation, `devil-ux`, `devil-dev`, `devil-qa`, and `bugs17-proof`**.

---

## 1. Font Styling & Optical Type Scale

| Role | Size (`rem` / `px`) | Weight | Line Height | Tracking | Notes |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Display / Hero** | `clamp(2.25rem, 5vw, 3.5rem)` (`36–56px`) | `700` | `1.08` | `-0.025em` | Tighter optical tracking for `>= 20pt` |
| **H1 (Page Title)** | `clamp(1.75rem, 3.5vw, 2.5rem)` (`28–40px`) | `700` | `1.15` | `-0.02em` | **Exactly one `<h1>` per page** |
| **H2 (Section)** | `1.5rem–1.75rem` (`24–28px`) | `600` | `1.25` | `-0.015em` | Balanced wrap (`text-wrap: balance`) |
| **H3 (Card / Group)** | `1.125rem–1.25rem` (`18–20px`) | `600` | `1.3` | `-0.01em` | Clear visual step above body |
| **Body (Default)** | `1rem` (`16px`, min `14px` dense UI) | `400` | `1.55` | `0em` | Max line width **`60–75ch`** |
| **Label / UI Control** | `0.875rem` (`14px`) | `500` | `1.4` | `+0.005em` | Never truncate primary actions |
| **Caption / Meta** | `0.75rem–0.8125rem` (`12–13px`) | `400` | `1.45` | `+0.01em` | Still `>= 4.5:1` contrast |
| **Code / Monospace** | `0.8125rem` (`13px`) | `400` | `1.55` | `0em` | `font-variant-numeric: tabular-nums` |

### Font Engineering Rules
- Use **system/local variable fonts** (zero mandatory external font CDNs — 100% offline!).
- If custom `.woff2` is bundled: `font-display: swap`, preload critical weight only, metric-matched fallback stack to prevent CLS.
- Use `tabular-nums` for prices, counters, timers, hashes, exit codes, and table columns.
- Never use font size `< 12px` for readable user text.

---

## 2. HTML Precision Standards
- Semantic landmarks: `<header>`, `<nav>`, `<main>`, `<section>`, `<article>`, `<footer>`.
- Strict heading outline (`h1 → h2 → h3`, never skip levels for styling).
- Use native `<button type="button|submit">` for actions and `<a href>` for navigation (never clickable `<div>`).
- Every form control has an explicit `<label htmlFor>` (or `aria-label` for icon-only controls).
- Every `<img>` specifies `width`, `height` (or CSS `aspect-ratio`), descriptive `alt`, and `loading="lazy"` below the fold.
- Unique `<title>`, meta description, OpenGraph/Twitter preview tags, dynamic copyright year, favicon/touch icons, and branded custom 404 page.
- Zero dead `#` links, zero placeholder text (`Lorem Ipsum` / `TODO`), zero inline `onclick` JS.

---

## 3. CSS Precision Standards
- **Tokens Only:** Reference semantic custom properties (`--bg-canvas`, `--bg-surface`, `--bg-elevated`, `--text-primary`, `--accent`); **zero raw `#000000` / `#FFFFFF`**.
- **Spacing Rhythm:** Strict `8pt` base / `4pt` subgrid (`4, 8, 12, 16, 24, 32, 48, 64`). No arbitrary values (`13px`, `19px`, `27px`).
- **Light / Dark Modes:** Elevate surfaces via luminance steps rather than heavy dark-mode drop shadows.
- **Motion:** Explicit `transition-[color,background-color,border-color,opacity,transform]` (never `transition-all`); respect `@media (prefers-reduced-motion: reduce)`.
- **Overflow Safety:** `overflow-x: clip` / `max-w-full` / `min-w-0` on flex/grid children so zero horizontal scrollbar appears at any width.
- **Logical Properties:** Prefer `padding-inline`, `margin-block`, `inset-inline-start` for RTL/i18n readiness.

---

## 4. JavaScript / TypeScript Precision Standards
- Strict mode (`strict: true`, `noUncheckedIndexedAccess: true`), **zero `any`**.
- Runtime boundary validation with schemas (`Zod` / `Pydantic` / `serde`).
- Explicit error handling (zero empty `catch {}` blocks); actionable user-facing error states & recovery hints.
- `AbortController` + explicit timeouts on async requests; `finally` resets loading states; re-entry guards on submit/mutation actions.
- Clean up every `useEffect`, listener, observer, and timer on unmount.
- XSS-safe rendering only (zero `eval`, `new Function`, or unsanitized `innerHTML`).

---

## 5. Responsive Resolution & Layout Matrix

| Breakpoint | Width | Layout Strategy | Outer Margin | Min Touch Target |
| :--- | :---: | :--- | :---: | :---: |
| **Compact Phone** | `320px–374px` | Single column, zero clip/scroll | `16px` | `44×44pt` |
| **Standard Phone** | `375px–430px` | Single column + safe-area insets | `16px` | `44×44pt` |
| **Tablet Portrait** | `768px` | 2-column fluid grid | `20px` | `44×44pt` |
| **Small Laptop** | `1024px` | Sidebar + main content | `24px` | `28×28pt` |
| **Desktop** | `1280px–1440px` | Full 3-pane workbench (`max-w-[1440px]`) | `24–32px` | `28×28pt` |
| **Ultrawide** | `1920px+` | Centered container, capped measure | `32px+` | `28×28pt` |

## 6. Automated Precision & QA Gates
- Zero horizontal overflow verified from `320px` to `1920px`.
- Contrast checked (`>= 4.5:1` body text, `>= 3:1` large text & UI controls).
- Core Web Vitals budget: **LCP < 2.5s**, **INP < 200ms**, **CLS < 0.1**, initial page load **< 3s**.
- Cross-browser validation across **Chromium (Blink)** and **Safari (WebKit)**.
- All checks enforced deterministically in `devil-ux`, `devil-dev`, and `bugs17-proof` (exit `0`).
