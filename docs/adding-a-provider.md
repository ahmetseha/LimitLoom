# Adding a provider

Panel, settings, tray, alerts and measurement need no change. A provider consists of:

1. **Adapter.** Create `src-tauri/core/src/adapters/example/mod.rs` and implement `Provider` and `Source` from `src-tauri/core/src/application/ports.rs`. A tool that answers once per start only needs `adapters/cli.rs`, see `claude/mod.rs`. Use `SourceKind::Pull` if it can be asked for values and `SourceKind::Event` if it only reports. Convert everything to `Bucket` and `QuotaWindow`, and use `Percent::from_used` and `safe_label` for external input.
2. **Registration.** One entry in `src-tauri/core/src/adapters/mod.rs`:

   ```rust
   pub mod example;
   // in providers()
   Arc::new(example::ExampleProvider::for_current_user(app_data)),
   ```

3. **Texts.** In `src/i18n/locales/{tr,en,de}.json`, below `providers`:

   ```json
   "example": {
     "name": "Example",
     "source": "Local Example CLI",
     "summary": "One sentence shown before connecting.",
     "explanation": "What is started, read and stored."
   }
   ```

   Optional: `signIn` (label of the sign-in button). Add `"provider.example": "Example"` to `src/i18n/native/{tr,en,de}.json` for notifications.
4. **Tests.** Recorded answers without personal data, and failures: signed out, timeout, invalid answer, account change. `src-tauri/core/tests/support/fake_codex.rs` shows a stand-in process.
5. **Installation page.** An address in `src/brand.json`, `build.rs`, the `Link` enum in `ipc/mod.rs`, `HelpLink` in `src/bridge/gateway.ts` and `INSTALLATION` in `src/features/connections/useConnection.ts`.

Optional: `sign_in` runs the tool's own sign-in (set `can_sign_in`). Set `slow` if every reading starts a program.

Rules: only published interfaces, no reading of sign-in files or cookies, no paid requests, nothing starts before the user connects it. Send `IdentityChanged` whenever values could belong to another account.

`unfamiliar` in `src/test/fixtures.ts` is a permanent experiment with an unknown provider, three groups and one 15-minute window. It must keep working without texts of its own.
