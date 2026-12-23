# Adding a theme

Example: `sand`. No component changes.

1. `src/design/tokens/tokens.css`: add primitives and one block that defines every semantic role:

   ```css
   [data-theme="sand"] {
     color-scheme: light;
     --color-canvas: var(--sand-50);
     /* all other --color-* roles of the existing themes */
   }
   ```

2. `src-tauri/core/src/domain/preferences.rs`: add `Sand` to `ThemePreference`, then run `npm run types`.
3. `src-tauri/src/platform/surface.rs`: add `SAND_CANVAS` and handle the theme in `apply_theme`. It colors the window before the page is painted.
4. `src/features/preferences/AppearanceSettings.tsx`: add `"sand"` to `THEMES`. Add `appearance.themes.sand` to `src/i18n/locales/*.json`.
5. Add the theme to `tests/e2e/panel.spec.ts` and look at the new images.

`npm run check` fails if a role is missing, a contrast is too low (4.5 for text, 3 for controls and meters) or the native color differs. Low and critical states always keep their words, so color is never the only sign.
