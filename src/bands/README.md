# Coronatio source bands

Shared sheets, the theme catalog, and author-face names live in xenia-kit `style/`; changes to them belong in xenia-kit.

`src/main.rs` is the thin Rust process face. These bands hold the Coronatio crown contracts, runtime router, Caduceus membrane, legacy-compatible route readbacks, crown law, shell, and tests in infinite-infinite order.

## Compatibility with the original interface

Coronatio aims to match the original Flask/React HomeServer interface. Given the same viewport, theme, session, configuration, and data, the controls, placement, labels, action outcomes, and layout should match. Preserve state transitions, persistence keys, and data boundaries unless a deliberate difference is documented.

Compare what the user sees and what happens when they use a control. Checking for matching labels alone does not establish compatibility.


## Central HomeServer state authority

Coronatio reads active settings from `/etc/appliance/config.json`, including the theme, favorites, tabs, portals, upload defaults, and the default tab. Sidecar JSON can supply development fixtures or shipped defaults, but it does not store active user settings.

## Favorites and first load

In `/etc/appliance/config.json`, `tabs.starred` stores the appliance's default tab, and `tabs.<tab>.config` and `tabs.<tab>.visibility` define tab access and visibility. A regular tab is eligible as the appliance default only if it is visible, enabled, and available outside admin mode. `/api/favorites` and `/api/get_starred_tab` read that configuration, not a separate favorites file. In admin mode, the eye control hides or shows a tab without removing it, disabling it, or changing its health.

## Adding a crown pane

Coronatio SHALL add a crown pane through this five-step ladder:

1. Add one `CrownPane` literal to `native_crown_panes()` with a lowercase-hyphen `id`, an `order`, `route: /#<id>`, and `state_route: /api/panes/<id>`.
2. Write `render_<pane>()` returning `<section class="pane" data-pane-panel="<id>" data-view-panel="<id>">`. Render the pane's UI with `xenia_kit::ux::*` and `xenia_kit::composite::*` builders demonstrated on the Test tab.
3. Splice the pane through a `__PLACEHOLDER__` in `render_crown_shell()` so the shell owns placement while the pane owns its body.
4. Put visible CSS in the right UX hierarchy home: xenia-kit `style/library/` for shared primitives, `src/bands/shell/ux/packs/` for crown-only pane packs, and `src/bands/shell/ux/shell/` for crown-only shell substrate; then add the file to `src/bands/shell/ux/index.json` in serve order.
4. Deliver server state as HTMX `/admit/<pane>` fragments with `Cache-Control: no-store`.
5. Bind interactivity through delegated body listeners keyed by `data-*` attributes. Do not bind listeners when a pane fragment initializes: HTMX swaps replace the fragment, but the delegated body listeners remain.

Do not hand-copy raw `ui-*` markup into `format!` strings. If the kit lacks a pattern, land its builder and Test tab specimen in xenia-kit before using it here (`pali:workflow-xenia-kit-mandatory-ui-builder-protocol-law-20261209`).
