# Icons, Emojis, Photos & Logo Studio Skill — 17 Bugs

> Complete offline visual asset skill (`ml/media/assets/` + `crates/bugs17-assets/`) covering **vector icons, semantic emojis, photos, and brand logos / app icons**.

---

## 1. Vector Icon System (`icons`)
- **Format:** Clean, semantic, monochrome inline **SVG** (24×24 viewBox, consistent `1.5–2px` stroke width, `currentColor` inheritance so **Light/Dark** themes adapt automatically).
- **Offline Library & Custom Generator:**
  - Bundled permissive icon set (Lucide / Tabler style, `MIT` / `ISC` licensed).
  - Local custom SVG generator & optimizer (strips editor junk, comments, and fixed HEX colors).
- **Accessibility:** Decorative icons get `aria-hidden="true"`; standalone icon buttons require `aria-label` and `>= 44×44pt` mobile touch targets.

## 2. Semantic Emoji Skill (`emojis`)
- **Offline Unicode Index:** Local searchable shortcode/category map (zero CDN fetches).
- **Strict UI Hygiene Rule (`devil-ux`):**
  - Emojis are allowed in **user content, docs, notes, and chat reactions**.
  - Emojis are **never** used to replace real UI navigation icons, status badges, or buttons (always use crisp vector SVGs there).
- **Accessibility:** Wrap expressive standalone emojis with descriptive `role="img"` and `aria-label` when conveying meaning.

## 3. Photo & Raster Image Pipeline (`photos`)
- **Local Generation:** Powered by `mflux` (Apple Silicon 4-bit MLX) or `diffusers` fallback with **automatic LLM RAM swap** on 16 GB M4.
- **Deterministic Optimization Pipeline (Python `Pillow` / Rust `image`):**
  - Convert to modern **WebP / AVIF** (keeping lossless PNG master in `.17bugs/objects/`).
  - Generate responsive widths (`400`, `800`, `1200`, `1600`) with explicit `width`/`height` attributes (prevents CLS layout shift).
  - **Privacy Strip:** Automatically strip EXIF/GPS camera metadata before export.
  - Enforce `loading="lazy"` on below-the-fold imagery and require descriptive `alt` text (`devil-ux` audit check).

## 4. Brand Logo & App Icon Studio (`logos`)
- **Vector-First Design:** Generates clean geometric **SVG** wordmarks and symbols (monochrome, dark-surface, and light-surface variants).
- **Automated Multi-Platform Export:**
  - `favicon.svg` + `favicon.ico` (`16×16`, `32×32`, `48×48`)
  - `apple-touch-icon.png` (`180×180`)
  - PWA / Manifest icons (`192×192`, `512×512`, maskable safe-area variant)
  - Future Tauri macOS `.icns` / Windows `.ico` / Linux `.png` bundle
- **Logo Quality Audit (`devil-ux`):**
  - Readable at `16×16` favicon size?
  - Passes contrast check on both Light (`#F5F7FA`) and Dark (`#0F1115`) surfaces?
  - Zero raster blur — master stored as pure vector SVG + SHA-256 versioned in `bugs17-store`.
