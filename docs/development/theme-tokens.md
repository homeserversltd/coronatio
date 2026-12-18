# Theme tokens

Shared sheets, the theme catalog, and author-face names live in xenia-kit `style/`; changes to them belong in xenia-kit.

Coronatio themes are JSON maps projected into CSS custom properties. One catalog supplies the whole crown: shell, native panes, controls, cards, modals, and cartridge-facing visual roles.

The catalog lives at xenia-kit `style/theme/catalog.json`. It currently contains `light`, `dark`, and `radioactive`. The appliance default comes from `global.theme.name` in `/etc/appliance/config.json` through Caduceus; a browser's saved preference can take precedence. The catalog provides the corresponding firmware values.

## How a token travels

A catalog key such as `surface-1` becomes the CSS variable `--theme-surface-1`. Rust serves the catalog, and xenia-kit's shared theme script projects it through an adopted stylesheet (or `style[data-theme-styles]` fallback) and `<html data-theme>` state.

The flat string map is intentional. Colors, dimensions, shadows, gradients, opacities, and feature flags can travel through the same validated route without a parallel schema per CSS value type.

## Choose a name by purpose

Prefer a role over a literal appearance:

- `surface-*` and `on-surface*` for layered backgrounds and their text;
- `role-*` and `role-on-*` for semantic color pairs;
- `status-*` for success, warning, error, and information;
- `outline*`, `focus-*`, and `state-*-opacity` for interaction;
- `spacing-*`, `font-*`, `radius-*`, and `elevation-*` for shared geometry;
- `component-*` only when a component cannot honestly use a broader role.

Avoid names such as `blue-card` or `dark-border`: they describe one theme rather than the token's job.

## Add or change a token

1. Add the key to every theme in xenia-kit `style/theme/catalog.json`. A `component-*` key may instead be declared by only some themes when its consumer supplies a fallback; portal `component-keycap-*` keys are one example.
2. Keep values as JSON strings, including numbers represented for CSS such as `".12"`.
3. Consume the projected `--theme-<key>` variable in the owning CSS surface.
4. Demonstrate a new visual primitive on the xenia-kit Test tab before spreading it across production panes when the primitive is genuinely new.
5. Run the owning program and inspect the rendered light, dark, and radioactive themes: a present variable can still be an unreadable pairing.

```bash
cargo fmt --check
```

## Compatibility

Existing keys are part of the visible appliance grammar. Rename or remove one only after updating every consumer and proving all themes. Adding an alias forever is not preferable to one bounded migration, but silently leaving one pane on an old literal color is worse.

The appliance configuration provides the household default; browser-local preference is separate from that default.
