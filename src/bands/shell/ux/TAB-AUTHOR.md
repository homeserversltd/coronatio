# Theme Net tab author cookbook

Shared sheets, the theme catalog, and author-face names live in xenia-kit `style/`; changes to them belong in xenia-kit.

This guide is for contributors adding a Coronatio tab or cartridge.

The shell uses the full theme system. Tab authors use a smaller set of tokens from that same system, the author face, so tabs follow the active theme without depending on shell internals.

## Build ladder

1. Compose existing `.ux-*` and `ui-*` library classes first (`.ux-stack`, `.ux-row`, `.ux-grid`, `.ux-card`, `.ux-button`, `.ux-tab`, `.ux-field`, `.ux-badge`, `.ui-progress-bar` and its `__container`, `__fill`, `__labels`, `__text`, size, variant, state, and indeterminate classes, plus other focused library components).
2. Add small pack CSS only when composition cannot express the domain need.
3. In pack CSS, use `var(--name)` only from the author face below.
4. If a domain needs a local emphasis, rebind one author-face name at its root:

```css
[data-domain="storage"] {
  --accent: var(--info);
  --surface-soft: var(--background-alt);
}
```

Do not invent hex colors. Do not use `--theme-role-*`, `--theme-surface-*`, `--theme-gradient-*`, `--theme-elevation-*`, flags, components, or another token catalog in a tab pack. Shell CSS owns deep materials. A pack may not call any variable outside this list.

## Author-face allowlist

The canonical names are in xenia-kit `style/author-face.json`.

The machine-readable source is xenia-kit `style/author-face.json`. Review `packs/**/*.css` against that source, build the release, and verify the rendered tab on an authorized running instance. If you need a recurring variable name from the legacy UI, add one shell rebind and update this list in the same change. Rewrite one-off names to an existing author-face variable instead.

## Raising a toast from a fragment

Return a request beside the pane's HTML in the same HTMX response:

```html
<div hx-swap-oob="beforeend:[data-coronatio-toast-stack]">
  <span hidden data-coronatio-toast-request data-toast-kind="success" data-toast-timeout-ms="5000">Saved &amp; ready.</span>
</div>
```

Keep the outer swap wrapper separate: HTMX `beforeend` strips that wrapper and
appends its children to the crown stack. The crown consumes every nested request
on `htmx:afterSettle`, removes it, and constructs its own toast. Emit only escaped
message text in the marker, never a guest toast element or script; the crown reads
`textContent`, not HTML. Empty messages create no toast.

`data-toast-kind` supports `info`, `success`, `warning`, and `error`; missing or
unknown kinds use `info`. Optional `data-toast-timeout-ms` is a whole number from
1 through 2147483647 milliseconds (the browser's signed 32-bit timer range).
Missing, empty, nonnumeric, fractional, or out-of-range values use the existing
3000ms default. Existing hover-pause and dismissal behavior stays crown-owned.

## One-to-one port

Preserve the original HomeServer interface's visible behavior when porting a tab. Use the author-face tokens for tab styling and leave the rest of the theme system to the shell.
