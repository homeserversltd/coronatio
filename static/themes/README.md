# Coronatio theme projection

Shared sheets, the theme catalog, and author-face names live in xenia-kit `style/`; changes to them belong in xenia-kit.

The appliance theme default is `global.theme.name` in `/etc/appliance/config.json`, read through Caduceus. A browser's saved preference can take precedence for that browser.

Coronatio uses the firmware-owned embedded token catalog at xenia-kit `style/theme/catalog.json`; it is Rust build substrate, not user state authority and has no served sidecar. `/api/themes` projects the catalog and the appliance default into the browser-visible theme membrane:

```text
preferred-theme
browser themeData
style[data-theme-styles]
<html data-theme>
--theme-* CSS variables
legacy aliases: --background, --text, --primary, --primaryHover, --hiddenTabBackground, --hiddenTabText
```

The Theme Net is the sole paint speech: xenia-kit's shared theme script emits every catalog key as `--theme-*`; legacy names are pure CSS `var(--theme-…)` rebinds in the shell, never a copied JavaScript value map. The catalog includes color, status, spacing, sizing, radius, elevation, gradients, flags, transition, font-family, monospace font, font-size, font-weight, and line-height tokens. Production shell chrome binds those materials while preserving the original one-to-one port identity.

The visible theme control and persistence behavior must match the original Flask/React Header and ThemeComponent behavior unless an explicit divergence is recorded.
