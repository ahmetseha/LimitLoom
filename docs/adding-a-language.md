# Adding a language

Example: French.

1. Copy `src/i18n/locales/en.json` to `fr.json` and `src/i18n/native/en.json` to `fr.json`, then translate. Provide every plural form of the language, for example `_one`, `_many` and `_other`.
2. `src/i18n/index.ts`: import the file, add it to `resources`, and add its own name to `LANGUAGE_NAMES`:

   ```ts
   fr: "Français",
   ```

3. Rust, the compiler lists every missing place:
   - `Language` in `src-tauri/core/src/application/contract.rs`
   - `LanguagePreference` in `src-tauri/core/src/domain/preferences.rs`
   - `ALL`, `tag` and `resolve` in `src-tauri/core/src/application/locale.rs`
   - the catalog list in `src-tauri/src/native_text.rs`
4. Run `npm run types`.
5. Add the language to the lists in `tools/rules.test.mjs`, `src/test/mount.tsx` and `tests/e2e/panel.spec.ts`, run `npm run e2e -- --update-snapshots` and look at the new images.

Numbers, dates and units come from `Intl`. Do not build sentences from parts. For a right-to-left language pass `direction="rtl"` to `App` in `src/app/main.tsx`; components already use logical directions (`panel.spec.ts` checks it).
