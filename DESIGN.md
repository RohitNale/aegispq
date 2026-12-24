---
name: AegisPQ
description: Offline post-quantum SSH defense desktop app — dark slate console in Operate mode with a single cyan action accent.
colors:
  bg: "#0B0F14"
  sidebar: "#0D131A"
  topbar: "#0D131A"
  surface: "#111922"
  surface-2: "#16212C"
  surface-3: "#1B2937"
  border: "#22303D"
  border-strong: "#34495C"
  text: "#E8EEF4"
  text-muted: "#9CB0C0"
  text-faint: "#6E8497"
  accent: "#4CC2FF"
  accent-hover: "#82D8FF"
  accent-ink: "#06131C"
  accent-tint: "#4CC2FF1F"
  accent-border: "#4CC2FF66"
  success: "#5AD67D"
  success-tint: "#3FB95024"
  success-border: "#3FB95066"
  warning: "#E8B84B"
  warning-tint: "#E3B34124"
  warning-border: "#E3B34166"
  danger: "#FF7B72"
  danger-tint: "#F8514924"
  danger-border: "#F8514966"
  neutral-tint: "#9CB0C018"
typography:
  title:
    fontFamily: "Source Sans 3, sans-serif"
    fontSize: "22px"
    fontWeight: 600
    lineHeight: 1.3
  panel-heading:
    fontFamily: "Source Sans 3, sans-serif"
    fontSize: "16px"
    fontWeight: 600
    lineHeight: 1.35
  body:
    fontFamily: "Source Sans 3, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.45
  body-strong:
    fontFamily: "Source Sans 3, sans-serif"
    fontSize: "13px"
    fontWeight: 600
    lineHeight: 1.4
  detail:
    fontFamily: "Source Sans 3, sans-serif"
    fontSize: "11.5px"
    fontWeight: 400
    lineHeight: 1.4
  section-label:
    fontFamily: "Source Sans 3, sans-serif"
    fontSize: "11px"
    fontWeight: 600
    lineHeight: 1.25
    letterSpacing: "0.02em"
  metric:
    fontFamily: "JetBrains Mono, monospace"
    fontSize: "27px"
    fontWeight: 500
    lineHeight: 1.15
  mono:
    fontFamily: "JetBrains Mono, monospace"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.55
  mono-small:
    fontFamily: "JetBrains Mono, monospace"
    fontSize: "11px"
    fontWeight: 400
    lineHeight: 1.5
  kbd:
    fontFamily: "JetBrains Mono, monospace"
    fontSize: "10.5px"
    fontWeight: 400
    lineHeight: 1.3
rounded:
  caret: "1px"
  badge: "3px"
  control: "4px"
  nav-item: "5px"
  panel: "6px"
  modal: "8px"
spacing:
  hairline: "1px"
  xxs: "4px"
  xs: "6px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
  sidebar: "232px (64px collapsed)"
  topbar: "52px"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.accent-ink}"
    typography: "{typography.body-strong}"
    rounded: "{rounded.control}"
    height: "32px"
    padding: "0 13px"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  button-secondary:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.text}"
    rounded: "{rounded.control}"
    height: "32px"
    padding: "0 13px"
  button-ghost:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text-muted}"
    rounded: "{rounded.control}"
    height: "32px"
    padding: "0 13px"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    height: "34px"
    padding: "0 10px"
  input-focused:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.text}"
  choice-chip:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text-muted}"
    rounded: "{rounded.control}"
    height: "28px"
    padding: "0 10px"
  choice-chip-selected:
    backgroundColor: "{colors.accent-tint}"
    textColor: "{colors.accent}"
  panel:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.panel}"
  settings:
    layout: "secondary category navigation beside a single detail column"
    rows: "divided settings rows; no nested cards"
    sidebar: "232px expanded, 64px collapsed; settings action stays at the bottom"
  risk-badge-hybrid:
    backgroundColor: "{colors.success-tint}"
    textColor: "{colors.success}"
    typography: "{typography.section-label}"
    rounded: "{rounded.badge}"
    padding: "2px 7px"
  risk-badge-interim:
    backgroundColor: "{colors.warning-tint}"
    textColor: "{colors.warning}"
    typography: "{typography.section-label}"
    rounded: "{rounded.badge}"
    padding: "2px 7px"
  risk-badge-at-risk:
    backgroundColor: "{colors.danger-tint}"
    textColor: "{colors.danger}"
    typography: "{typography.section-label}"
    rounded: "{rounded.badge}"
    padding: "2px 7px"
---

# AegisPQ Design System

## Overview

AegisPQ is an **Operate-mode** desktop console: dense, quiet, and built for quick scanning and deliberate actions. The visual world is a dark slate instrumentation panel — near-black blue ground, one raised surface tone, hairline borders, crisp typography, and a single cyan accent reserved for primary actions, selection, focus, and live interactive values. Semantic green/amber/red appear only on risk badges, status, and metric values.

There is no decoration: no gradients, neon, glow, pulsing dots, glass effects, oversized marketing display type, or nested cards. Hierarchy comes from spacing, typography, and one level of panel elevation. Every screen answers "what is my state?" first and "what can I do?" second.

The app is a fixed shell (sidebar + main column) with four views: **Security Audit**, **SSH Keys**, **Secret Vault**, **SSH Hosts**, plus the command palette, migration sheet, update status, and About overlays.

## Colors

Tokens are defined in `src/theme.rs` as `u32` hex values and converted to GPUI `Hsla` via `c()` (opaque `#RRGGBB`) or `tint()` (8-digit `#RRGGBBAA`).

- **Ground & chrome:** `bg #0B0F14`; `sidebar` and `topbar` `#0D131A`; optional `border #22303D` separating regions.
- **Surfaces:** `surface #111922` (panels, inputs at rest); `surface-2 #16212C` (focused inputs, panel headers, hover fills, secondary buttons); `surface-3 #1B2937` (track backgrounds, pressed states).
- **Text:** `text #E8EEF4` primary; `text-muted #9CB0C0` supporting copy; `text-faint #6E8497` section labels, hints, timestamps.
- **Accent:** `accent #4CC2FF` is the only brand hue. Used for the primary button, selected nav marker, focused input border/caret, links, active chips, and TOTP codes. `accent-hover #82D8FF`, `accent-ink #06131C` (text on accent), `accent-tint #4CC2FF1F`, `accent-border #4CC2FF66`.
- **Semantic risk:** success `#5AD67D` (Hybrid PQC Safe), warning `#E8B84B` (Interim Stop-Gap), danger `#FF7B72` (At Risk / destructive), each with matching `-tint` and `-border` tokens. `neutral-tint #9CB0C018` backs quiet tags and info notices.
- **Rules:** never introduce purple, magenta, or a second saturated accent. Color is always paired with a text label or icon (risk badges say `Hybrid PQC Safe`, `Interim Stop-Gap`, `256-Bit Curve Warning`).

## Typography

Two bundled families, embedded in the binary from `assets/fonts/`:

- **Source Sans 3** (`FONT_SANS`) for all UI copy, headings, labels, buttons, and prose. Regular 400, Semibold 600, Bold 700. Titles are 22px/600; panel headings 16px/600; inputs and body 13px; supporting text 11.5–12px; section labels 11px/600 in `text-faint` (sentence or uppercase as authored).
- **JetBrains Mono** (`FONT_MONO`) for anything machine-generated or exact: fingerprints, public/private key material, recovery phrases, host aliases, identity paths, TOTP codes, generator output, keycaps, and metric numbers. Numbers in metrics are 27px/500 with a 12px unit beside them.
- Fingerprints and keys are rendered through `ui::mono_block` with explicit chunking (`ui::chunked`, e.g. 38–62 chars per line) and `whitespace_nowrap`. Recovery phrases use native word wrapping so line breaks follow the available width and zoom level.
- Line heights are set explicitly in px for dense blocks (17–19px for body copy; 1.55× for mono).

## Layout

- **Shell:** vertical flex with a **34px** GPUI Kit title bar spanning the window, followed by a horizontal layout. The title bar pairs a ghost-style, icon-and-label **Menu** control with the AegisPQ mark and wordmark, plus native window controls. Below it, a fixed **232px** sidebar (full height, right hairline border) has the clickable brand mark (56px), workspace nav, and bottom "offline-first by design" trust note. The main column has a **52px** topbar (breadcrumb and command-palette trigger), scrollable content area with **max-width 1200px** and **24px** padding, then a **28px** status bar with status message, clipboard countdown, vault state, and version.
- **Application menu:** GPUI Kit dropdown anchored to the title bar's Menu control; seven commands grouped under Actions, Display, and Window, with shortcut hints and accessible names. `Alt+M`/`F10` focus the menu trigger, which opens with Enter or Space. Keep action labels shared with the command palette.
- **Sidebar nav:** 36px rows with embedded 16px Lucide SVGs, 2px cyan selection bar on the left, label, and right-aligned contextual hint (e.g. `3 open`, `3 in ~/.ssh`, `Set up`, `6 hosts`). Collapsed rows center the icon and expose the label and shortcut in a tooltip.
- **Page rhythm:** 16px vertical gaps between major blocks; page header (title + 1-line subtitle, max 660px; trailing action cluster) followed by content.
- **Audit:** directory bar panel; one metric band (Posture Score, Keys Scanned, Hybrid PQC Coverage, Migration Queue) as a single bordered surface split by 1px vertical rules; risk-distribution panel with an 8px stacked bar and legend; inventory panel with key rows (fingerprint + comment/path, classification badge + algorithm meta, action).
- **SSH Keys:** two columns — flexible form panel (algorithm chips, badge + explanation, file name, comment, passphrase, deterministic toggle and phrase panel) and a fixed 400px result panel/stage.
- **Vault locked:** centered 468px panel. **Vault unlocked:** fixed 238px left column (categories + generator), flexible middle list (max ~392px preferred) and 392px right editor/detail, all 664px tall inside the scroll area.
- **Hosts:** config source line, filter bar (input + Select all), bordered table-style row list with header (Alias, Destination, IdentityFile, Reachability, action), then rotation panel with identity input and apply button.
- **Overlays:** absolute full-window backdrop `rgba(0x04080D, ~77%)`, top-anchored modals: command palette 580px wide (input, scrollable list, footer key hints), migration sheet 600px wide (body + footer), and concise update/About dialogs. Update status includes explicit failure and release-link states. Only overlays use `shadow_lg`.

## Elevation & Depth

Depth is conveyed by **tone and hairline borders**, not shadows: `bg` < `surface` < `surface-2` < `surface-3`, each separated by `border` (or `border-strong` on hover/focus edges). Panels are flat with a single 1px border and 6px radius. Nested cards are forbidden: inside a panel, use header bands (`surface-2` + bottom border), inset wells (`bg` + border, 4px radius), or hairline dividers instead of a second card. Modals are the only shadowed layer; the backdrop dims the shell behind them.

## Shapes

- Inputs, choice chips, buttons, inset wells: **4px** radius; buttons 32px tall, inputs 34px, chips 28px, inline link buttons 26px.
- Panels: **6px**; nav items: 5px; brand mark: 6px; modals: 8px.
- Badges/tags: **3px** (quiet tinted fill, 1px matching tint border, 11px semibold text); keycaps: 3px; selection markers/carets: 1–2px.
- Circles only for status dots (6px, used in status bar for clipboard/vault state).

## Components

- **Buttons (`theme::button`):** Primary (cyan fill, dark ink, semibold), Secondary (surface-2, strong border), Ghost (surface fill, muted text, hairline border), Danger (danger tint, danger text/border) for destructive confirmations. Disabled = 42% opacity, default cursor. Hover shifts background and keeps border.
- **Link buttons (`theme::link_button`):** Compact 26px bordered inline actions used in dense rows, entry headers, and panels. Text uses accent for the primary inline action, muted for tertiary, danger for delete.
- **Choice chips (`theme::choice_chip`):** Pill-like 28px toggle; selected = accent tint fill, accent border (solid), accent text, semibold; unselected = surface fill, border, muted text.
- **Inputs (`theme::input_field`):** Border-only field, 34px, 13px Source Sans (mono when set for paths/names). Empty shows faint placeholder. Focused: accent border, surface-2 fill, 2px accent caret at the end. Masked fields show bullets; reveal toggles are explicit text links. Inputs are hand-routed by the root key handler (click focuses; typing, Backspace, Enter, Tab, Esc handled centrally).
- **Checkboxes (`ui::checkbox`):** 18px square, 4px radius; checked = accent fill with dark check; used for mnemonic mode, remember-keyring, host selection.
- **Risk badges (`theme::risk_badge`):** `Hybrid PQC Safe` (success), `Interim Stop-Gap` (warning), `256-Bit Curve Warning` (danger on audit findings). Always text + tinted border/fill; never a bare colored dot.
- **Notice banners (`ui::notice_banner`):** Full-width inset strip with tone-matched border, tint fill, and 12px text for errors, warnings, info, and confirmations.
- **Tags & metadata:** quiet tags (`theme::tag`) for algorithm/version facts, kbd chips for shortcuts, section labels for group headings, `ui::hint` for helper copy.
- **Metric tiles (`ui::metric_tile`):** equal-width columns inside one surface, 16px padding, 6px gap; value color communicates health (success/warning/danger/default) while the label and detail text carry the meaning.
- **Panels (`theme::panel`):** The single raised surface. Header band pattern: `surface-2`, 10–12px vertical padding, bottom border, section label left, count/meta right.
- **Empty states (`theme::empty_state`):** centered, 56px vertical padding, 16px semibold heading, quiet explanation, optional single action.
- **Command palette:** dark modal with prompt row (cyan `›`, query/placeholder, cyan caret, Esc kbd), list rows with 2px accent selection bar and keycap hints, footer with `↑↓ Navigate`, `Enter Run`, `Esc Close`.

## Do's and Don'ts

**Do**

- Keep the shell fixed and let the content area scroll; never let panels overflow horizontally.
- Put long machine strings (fingerprints, public keys, phrases) in `ui::mono_block` with explicit chunking and `min_w(px(0.))` on flexible wrappers so text wraps instead of clipping.
- Reserve cyan for primary actions, focus, selection, and live interactive values; use semantic tokens for risk.
- Pair every color-coded risk or state with a text label.
- Use backups, confirmation copy, and explicit outcome banners for any state-changing action (rotate IdentityFile, delete entry, migrate).
- State limits plainly in UI copy (no password recovery, clipboard best-effort, OpenSSH 10.6+ for hybrid keys).

**Don't**

- Don't add gradients, neon glows, glow shadows, pulsing/breathing dots, glassmorphism, or background imagery.
- Don't use purple/magenta or a second saturated highlight color.
- Don't stack cards inside cards; switch to panel header bands, inset wells, or dividers.
- Don't use rounded-full blobs, oversized marketing headers, or playful illustrations in this Operate surface.
- Don't rely on color alone, and don't hide destructive actions behind icon-only buttons.
- Don't hard-code colors outside `src/theme.rs`; add tokens there and reference them everywhere.
