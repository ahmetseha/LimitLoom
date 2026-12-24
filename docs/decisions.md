# Decisions

| Decision | Reason | Revisit when |
| --- | --- | --- |
| Tauri 2 with a separate core crate | Rules can be tested without a window. Small installer | – |
| Generated TypeScript types (`ts-rs`) | One definition. `npm run check` fails if the file is outdated | – |
| Complete state in every event | No patch or resync logic. The state is a few kilobytes | State grows far beyond a few groups |
| A period is identified by its exact reset time | A tolerance could join two periods and invent a difference | Real accounts show reset times that move by seconds |
| Lower usage in the same period from Claude Code is ignored and marks the measurement as contradictory | Several local sessions can report out of order | Claude Code sends a measurement time |
| Measurement of Claude Code is labeled as change reported by local sessions | The status line proves no complete account history | Same |
| Only announced alert levels are stored | Minimum data that prevents repeated alerts after a restart | – |
| The Codex account id is compared in memory only | Detects an account change without storing an identity | – |
| npm launchers are resolved to the native `codex.exe`, scripts are never run. Without a CLI, the `codex.exe` inside the official editor extension is used | No shell, no quoting problems, clean process end | Codex changes its package layout |
| A Windows job object owns the Codex process | It ends even if Limitloom crashes | – |
| The app adds its status line entry to the Claude Code settings only when the user presses Connect, after a backup, and removes only its own entry | Copying text by hand was too hard to use. Other status lines, links and files with comments are left alone | Claude Code offers a supported way |
| No Claude.ai sign-in and no reading of its token | Anthropic does not allow third-party apps to use that sign-in, and it could put the account at risk | Anthropic offers an interface |
| Codex and Gemini sign-ins run in the provider's own tool | The app never sees a password or token. Only `https://auth.openai.com/` is accepted as an address from Codex | – |
| The process of a Gemini sign-in may start independent programs | It opens the user's browser, which must not close together with Limitloom | – |
| Gemini through the Antigravity CLI, every 5 minutes | Documented command with JSON output. Each reading starts a program | Google offers a long-running interface |
| No Cursor connection | There is no official interface for personal limits | Cursor offers one |
| Updates need an endpoint and a public key at build time | Without both no request is possible | A release channel exists |
| Limit names from the provider's duration, otherwise primary or secondary | A slot position does not prove a length | – |
| The status line helper is a small native executable | It runs on every redraw and needs no installed runtime | – |
| Debug builds accept `LIMITLOOM_TEST_PORT` | Lets a local test drive the real windows. The code does not exist in release builds | – |

## Identity

`studio.seha.limitloom` is the permanent identifier for data, single instance and updates. The visible name comes from `src/brand.json` and `productName` in `src-tauri/tauri.conf.json`. A test in `tools/rules.test.mjs` keeps both apart. The Windows installer uses `productName` for its folder and uninstall entry. Renaming the product therefore keeps all data, but the old program entry must be removed by the new installer. Decide the final name and identifier **before the first public release**.

## Third-party licenses

Runtime dependencies use MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, CC0-1.0 or BSL-1.0. Five Rust crates (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`) use MPL-2.0 and are included unchanged. A release needs a generated notice file, see the [release checklist](release-checklist.md).
