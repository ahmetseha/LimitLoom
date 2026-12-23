# Development on Windows

## Requirements

| Tool | Check | Source |
| --- | --- | --- |
| Node.js 24 or newer LTS | `node --version` | <https://nodejs.org/en/download> |
| npm version from `package.json` | `npm --version` | `npm install --global npm@11.21.3` |
| Rust, MSVC toolchain | `rustup show` | <https://rustup.rs> |
| C++ Build Tools and Windows SDK, workload "Desktop development with C++" | `rustc` can link | <https://visualstudio.microsoft.com/visual-cpp-build-tools/> |
| WebView2 Runtime, part of Windows 11 | Installed apps | <https://developer.microsoft.com/microsoft-edge/webview2/> |

`src-tauri/rust-toolchain.toml` pins the Rust version. rustup installs it on first use. Background: <https://v2.tauri.app/start/prerequisites/>.

The Build Tools installer needs administrator rights. Without them, a GNU toolchain in the project folder works too: put `rustup`, `cargo` and `mingw64` into `.toolchain/` (ignored by git). `tools/environment.mjs` finds it for all npm scripts, `source tools/env.sh` for a Git Bash session. The first version was built this way. Release builds should use MSVC.

## Commands

```powershell
npm ci
npm run tauri dev            # app with live reload
npm run check                # all checks except browser and installer
npx playwright install chromium   # once
npm run e2e                  # browser tests
npm run tauri build          # installer in src-tauri/target/release/bundle/nsis
```

`npm run dev` alone serves two developer pages. They are not part of a build.

- <http://localhost:5317/catalog.html>: components in all states
- <http://localhost:5317/harness.html?scenario=critical&lang=de&theme=light>: windows on a fake core. Scenarios are in `src/test/fixtures.ts`. Other options: `surface=settings`, `pseudo`, `rtl`

## Development without your own accounts

`cargo build -p limitloom-core --bin fake-codex` creates a stand-in. Copy it as `codex.exe` into an empty folder, put that folder first in `PATH`, set `CODEX_HOME` to another empty folder and start the app. A file `scenario` in `CODEX_HOME` selects a behavior from `src-tauri/core/tests/support/fake_codex.rs`.

A development build uses the same data folder as an installed one. Quit the installed app first.
