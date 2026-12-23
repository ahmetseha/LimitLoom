# Release checklist

Nothing here happens automatically. Each point needs its own evidence.

- [ ] **Identity.** Final name and `studio.seha.limitloom` confirmed. Later changes separate users from their data and updates
- [ ] **Brand check.** Name, icon and use of "Codex" and "Claude Code" reviewed for the target countries
- [ ] **Version** raised in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`
- [ ] **Checks.** CI green on the MSVC target, open points in [qa.md](qa.md) done on a real computer
- [ ] **Third-party notices** generated for the shipped npm and Rust packages, including the MPL-2.0 crates
- [ ] **Package signature.** Code signing certificate configured for the installer, app and helper. Without it SmartScreen warns
- [ ] **Update signature.** Key pair created by the owner outside the repository. The private key is only a CI secret (`TAURI_SIGNING_PRIVATE_KEY`)
- [ ] **Update endpoint.** Real HTTPS address, tested with an older version
- [ ] **Release build** with `LIMITLOOM_UPDATE_ENDPOINT`, `LIMITLOOM_UPDATE_PUBLIC_KEY` and `--config "{\"bundle\":{\"createUpdaterArtifacts\":true}}"`
- [ ] **Upgrade test.** Previous public version → new version keeps settings and connections. A wrong signature is refused
- [ ] **Owner approval** to publish

The two update variables are independent of the package signature. If one is missing, the app shows that updates are off and makes no request.
