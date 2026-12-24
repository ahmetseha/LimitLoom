# Adding a provider

Panel, settings, tray, alerts and measurement need no change. A provider consists of:

1. **Adapter.** Create `src-tauri/core/src/adapters/example/mod.rs` and implement `Provider` and `Source` from `src-tauri/core/src/application/ports.rs`. Use `SourceKind::Pull` if it can be asked for values and `SourceKind::Event` if it only reports. Convert everything to `Bucket` and `QuotaWindow`, and use `Percent::from_used` and `safe_label` for external input.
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

   Optional: `signIn` (label of the sign-in button), `staleHint`, `waiting`. Add `"provider.example": "Example"` to `src/i18n/native/{tr,en,de}.json` for notifications.
4. **Tests.** Recorded answers without personal data, and failures: signed out, timeout, invalid answer, account change. `src-tauri/core/tests/support/fake_codex.rs` shows a stand-in process.
5. **Help link.** An address in `src/brand.json`, `build.rs`, the `Link` enum in `ipc/mod.rs`, `HelpLink` in `src/bridge/gateway.ts` and `HELP` in `src/features/connections/ConnectionList.tsx`.

Optional parts of `Provider`: `sign_in` runs the tool's own sign-in (set `can_sign_in`), and `install` / `uninstall` change a tool's settings when the user connects or disconnects. Set `slow` if every reading starts a program.

A new way to connect also needs a `ConnectionMethod` in `application/contract.rs`, `npm run types` and a state in `src/features/connections/describe.ts`.

Rules: only documented interfaces, no reading of sign-in files or cookies, no paid requests, nothing starts before the user connects it. Send `IdentityChanged` whenever values could belong to another account.

`unfamiliar` in `src/test/fixtures.ts` is a permanent experiment with an unknown provider, three groups and one 15-minute window. It must keep working without texts of its own.
