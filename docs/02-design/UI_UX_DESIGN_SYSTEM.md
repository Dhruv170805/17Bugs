# UI/UX Design System — 17 Bugs

## 1. Visual Philosophy
- **Zero generic AI clutter:** No random gradient washes, no glowing blur orbs, no excessive card nesting, no emojis as UI icons.
- **Calm Engineering Workbench:** High contrast, sharp hierarchy, intentional whitespace, instant tactile press feedback.

## 2. Semantic Token System

| Token | Dark Surface | Light Surface | Usage |
| :--- | :--- | :--- | :--- |
| `--bg-canvas` | `#0F1115` | `#F5F7FA` | Base workspace background |
| `--bg-surface` | `#151821` | `#ECEFF4` | Panels, rails, editors |
| `--bg-elevated` | `#1C202B` | `#E3E8F0` | Popovers, active tabs, toolbars |
| `--border-subtle` | `rgba(226,232,240,0.10)` | `rgba(15,23,42,0.10)` | Section borders |
| `--text-primary` | `#E8ECF2` | `#111827` | Headings & primary copy (`>= 4.5:1`) |
| `--text-secondary` | `#9AA4B4` | `#475569` | Labels & helper copy |
| `--accent` | `#3B82F6` | `#2563EB` | Primary CTA & active stage |
| `--status-ok` | `#22C55E` | `#16A34A` | `APPROVED`, `exit 0` |
| `--status-warn` | `#F59E0B` | `#D97706` | `REJECTED` scope, offline fallback |
| `--status-err` | `#EF4444` | `#DC2626` | `BLOCKED`, `exit != 0` |

*Raw `#000000` and `#FFFFFF` are banned in component markup.*

## 3. Spatial Grid, Typography & Motion
- **Grid:** Strict `8pt` base (`4 / 8 / 16 / 24 / 32 / 48`).
- **Touch Targets:** Minimum `44×44pt` on mobile, `>= 28×28pt` on desktop.
- **Responsive Bounds:** Zero horizontal scroll from `320px` mobile to `1440px+` desktop.
- **Motion:** Explicit `transition-[...]` properties (never `transition-all`), immediate `0ms` press feedback, full `@media (prefers-reduced-motion: reduce)` support.
- **Live Preview Isolation:** UI prototype renders inside `<iframe sandbox="allow-scripts">` (never `allow-same-origin` with untrusted markup).
