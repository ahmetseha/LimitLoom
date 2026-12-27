# Decisions

| Decision | Reason | Revisit when |
| --- | --- | --- |
| Tauri 2 with a separate core crate | Rules can be tested without a window. Small installer | – |
| Generated TypeScript types (`ts-rs`) | One definition. `npm run check` fails if the file is outdated | – |
| Complete state in every event | No patch or resync logic. The state is a few kilobytes | State grows far beyond a few groups |
| A period is identified by its exact reset time | A tolerance could join two periods and invent a difference | Real accounts show reset times that move by seconds |
| Lower usage in the same period from a source that only reports is ignored and marks the measurement as contradictory. No current provider is of this kind | Several local sessions can report out of order | Such a provider is added |
| Only announced alert levels are stored | Minimum data that prevents repeated alerts after a restart | – |
| The Codex account id is compared in memory only | Detects an account change without storing an identity | – |
| npm launchers are resolved to the native `codex.exe`, scripts are never run. Without a CLI, the `codex.exe` inside the official editor extension is used | No shell, no quoting problems, clean process end | Codex changes its package layout |
| A Windows job object owns the Codex process | It ends even if Limitloom crashes | – |
| Claude limits come from the installed Claude Code through `get_usage`, a request of Anthropic's published Agent SDK | One press connects, no waiting for a message, works with the VS Code extension. It sends no prompt: checked against a local stand-in server. The SDK marks it as experimental, so all fields are optional and a refusal is shown as an unsupported version. | The SDK changes or documents it |
| No own Claude sign-in and no reading of its token. The button starts `claude auth login` | Anthropic does not allow third-party apps to use that sign-in, and it could put the account at risk. Signing in to the unmodified Claude Code is allowed | Anthropic offers an interface |
| Sign-ins run in the provider's own tool | The app never sees a password or token. Only `https://auth.openai.com/` is accepted as an address from Codex | – |
| The process of a Claude or Gemini sign-in may start independent programs | It opens the user's browser, which must not close together with Limitloom | – |
| Gemini through the Antigravity CLI, every 5 minutes | Documented command with JSON output. Each reading starts a program | Google offers a long-running interface |
| No Cursor connection | There is no official interface for personal limits | Cursor offers one |
| Updates need an endpoint and a public key at build time. Only the release workflow sets them | A build of your own never replaces itself with an official one | – |
| Limitloom looks for updates only when asked | The app makes no request that the user did not start | Many people stay on old versions |
| One installer with a fixed file name, no portable version | One address starts the download on any website, and there is nothing to choose. A portable copy could not update itself | People ask for it |
| A release starts as a draft, and its signing key is available only to the build step | A mistake or a changed package cannot publish anything by itself | – |
| Limit names from the provider's duration, otherwise primary or secondary | A slot position does not prove a length | – |
| Connecting continues with the sign-in by itself. Starting the app does not | One press is enough, but a browser never opens without one | – |
| The panel always sits at the taskbar, also when its icon is in the overflow area. It then covers that area | Placed above the hidden icon, it stayed in mid-air after the overflow area closed | Windows changes the overflow area |
| The panel has rounded corners from Windows 11 and no classic shadow | The shadow of a fixed-size window without a title bar shows a light frame | Windows or Tauri changes this |
| Debug builds accept `LIMITLOOM_TEST_PORT` | Lets a local test drive the real windows. The code does not exist in release builds | – |

## Identity

`studio.seha.limitloom` is the permanent identifier for data, single instance and updates. The visible name comes from `src/brand.json` and `productName` in `src-tauri/tauri.conf.json`. A test in `tools/rules.test.mjs` keeps both apart. The Windows installer uses `productName` for its folder and uninstall entry. Renaming the product therefore keeps all data, but the old program entry must be removed by the new installer. Decide the final name and identifier **before the first public release**.

## Third-party licenses

Runtime dependencies use MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, CC0-1.0 or BSL-1.0. Five Rust crates (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`) use MPL-2.0 and are included unchanged. A release installs all license texts as `LICENSES.txt`, written by `tools/licenses.mjs`.
