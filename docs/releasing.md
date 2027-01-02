# Releasing

A release starts with a version tag. GitHub Actions builds the installer from that source and creates a **draft**. Nothing is public until the draft is published by hand.

## Download address

This address always starts the download of the newest published version. Use it for the button on a website:

```
https://github.com/ahmetseha/LimitLoom/releases/latest/download/Limitloom-Setup.exe
```

It works after the first release is published. Drafts and pre-releases are ignored. The file name and the repository name are part of the address, so keep both. `tools/release.test.mjs` checks it.

| File of a release | Purpose |
| --- | --- |
| `Limitloom-Setup.exe` | The installer, for all users |
| `Limitloom-Setup.exe.sha256` | Its hash |
| `latest.json` | Read by installed apps when the user checks for updates |

## Once, before the first release

1. **Update key.** Create it outside the repository, with a password:

   ```powershell
   npx tauri signer generate -w "$HOME\limitloom-update.key"
   ```

   In the repository on GitHub, open Settings → Secrets and variables → Actions and add:

   | Kind | Name | Value |
   | --- | --- | --- |
   | Secret | `TAURI_SIGNING_PRIVATE_KEY` | Content of `limitloom-update.key` |
   | Secret | `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Its password |
   | Variable | `LIMITLOOM_UPDATE_PUBLIC_KEY` | Content of `limitloom-update.key.pub` |

   Keep a backup of the key and the password. If they are lost, installed apps can never be updated again. The workflow stops if the key is missing.
2. **Private security reports.** Turn on Settings → Advanced Security → Private vulnerability reporting. `SECURITY.md` links to it.
3. **Name and identifier.** `studio.seha.limitloom` must not change after the first release, see [decisions](decisions.md#identity).

## Every release

1. Set the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`. Then update both lock files and run the checks:

   ```powershell
   npm install
   cargo update --workspace --manifest-path src-tauri/Cargo.toml
   npm run check
   ```

2. Go through the open points in [testing.md](testing.md) that the change could affect.
3. Push the commit, wait for CI, then push the tag:

   ```powershell
   git tag v0.1.0
   git push origin v0.1.0
   ```

4. Open the draft on the Releases page. Install its file on a computer that never had Limitloom, and over the previous version.
5. Describe the changes and publish the draft as the latest release.
6. Open the download address in a private browser window.

If a published version is broken, publish a fixed one with a higher version. Do not replace files of a published release: hashes, attestations and winget entries refer to them.

## Fewer warnings on Windows

An unsigned installer causes a SmartScreen warning in every version, because [reputation starts at zero for each unsigned file](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation). Smart App Control can block it completely. The update key above does not change this.

| Way | Cost | State |
| --- | --- | --- |
| [SignPath Foundation](https://signpath.org/terms) signs open source projects | Free | Needs a published release and a [verifiable reputation](https://signpath.org/terms) first, a "Code signing policy" section in the README, two-factor sign-in and a manual approval per release. Acceptance is not guaranteed. New signed files can still show a warning until they have a reputation |
| [Microsoft Store](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/choose-distribution-path) as MSIX | Free signing | The only way without any SmartScreen warning. Needs an MSIX package, which this project does not build yet |
| [Azure Artifact Signing](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart) | From 9.99 USD a month | Only for individuals in the US and Canada and for organizations in listed countries |

The plan is to apply to SignPath once the project has users who can be seen from outside, such as stars, downloads and issues. Once signing is active, sign the app and the installer **before** the update signature and the hash are created, and remove the warning section from both README files.

## winget

After a release is public, [wingetcreate](https://github.com/microsoft/winget-create) prepares the entry from the address of that version and opens a pull request at Microsoft:

```powershell
wingetcreate new https://github.com/ahmetseha/LimitLoom/releases/download/v0.1.0/Limitloom-Setup.exe
wingetcreate update SehaStudio.Limitloom --version 0.2.0 --urls https://github.com/ahmetseha/LimitLoom/releases/download/v0.2.0/Limitloom-Setup.exe --submit
```

Microsoft accepted the first entry, 0.1.0, in January 2027, and the README files mention `winget install SehaStudio.Limitloom`. winget offers a new version only after its own pull request is merged, so run the `update` command after every release.
