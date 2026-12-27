# QA

State of 2026-12-27, version 0.1.0. Windows 11 Home 10.0.26300, 16 logical processors, 3840 px wide display at 125 %, WebView2 159.0.4402.78, GNU toolchain (MSVC only through CI, which has not run yet).

## Automated

| Command | Covers |
| --- | --- |
| `npm run check` | Rust format, Clippy, unit and scenario tests with stand-in Codex, Claude Code and Antigravity processes including sign-in, removal of the old status line in temporary folders, generated contract, types, ESLint, project rules, unit tests, production build without test data. Also passed in a clean copy after `npm ci` |
| `npm run e2e` | 18 panel images (3 languages × 2 themes × ready, missing, critical), forced colors, 40 % longer text, right to left, focus, first run, catalog. axe, overflow and keyboard order. The first images were reviewed by eye |
| `tools/check-installer.ps1` | Install, start, uninstall for the current user |

The reference images depend on Windows fonts. If CI renders them differently, review its images before replacing references.

## Checked in the real app on Windows

- First run, tray panel position, theme and language in both windows, persistence after a restart, second start opens the first instance
- Panel cannot change preferences or delete data, and settings cannot refresh or measure
- Real Codex CLI 0.180.0 without a sign-in: message "signed out", no process left
- Claude Code 2.1.347 and 2.1.358 with an empty configuration and with a made-up sign-in: the usage request answers in 0.4 to 1.2 s and causes no model request on a local stand-in server
- Isolated profile with stand-ins (2026-12-27): one press in the panel connects Claude Code, continues with the sign-in and shows the limits. The old status line entry is gone. No light frame around the panel
- Panel opened with the real overflow area open (2026-12-27, one monitor, 125 %, taskbar at the bottom): it sits at the taskbar and covers the area
- Opening and closing 50 times: same number of listeners, page nodes and processes
- Real Codex from the VS Code extension with an empty `CODEX_HOME`: sign-in starts with an `auth.openai.com` address and can be cancelled
- Connections in the real window with an isolated profile and stand-ins: connect, sign in, cancel, disconnect. The test settings file was identical afterwards.
- Real Antigravity CLI 1.6.3 signed out in an empty profile: version, status and exit codes as the adapter expects
- Ending the app by force leaves no child process
- Upgrade 0.1.0 → 0.1.1 while the app runs: old process ends, data unchanged. A build with update settings starts
- Installed app: 25 % → 4 % remaining stores one critical alert, and Windows recorded one notification
- Uninstall removes program, shortcut and entry, and keeps user data by default

## Performance, installed release build

Measured on 2026-12-23, before Claude Code was read by starting it.

Codex connected to the stand-in. The tray click was sent as a window message, the end is the first screen pixel of a meter.

| Value | Result | Target |
| --- | --- | --- |
| Warm panel opening, 30 runs | median 9 ms, p95 9 ms | p95 < 150 ms |
| Idle CPU over 600 s, panel hidden | 0.1 % of one core: app 31 ms, WebView2 563 ms, Codex stand-in 0 ms | < 1 % |
| Process start to painted panel, files already cached | 0.4 to 0.7 s | – |
| Private memory while idle | app 6 MB, WebView2 (6 processes) 176 MB | – |
| Installer / installed size | 4.4 MB / 13.9 MB | – |

The real Codex process needs its own memory and CPU, which is not included. A first start after a reboot was not measured.

## Open, needs a person or another computer

- [ ] Codex with a signed-in ChatGPT account, including account change and a real reset
- [ ] Complete Codex, Claude and Google sign-ins in the browser
- [ ] Gemini values of a signed-in Antigravity CLI. The format comes from published examples only
- [ ] Claude Code values of a signed-in subscription. The format comes from the published SDK types
- [ ] Narrator through panel and settings
- [ ] Look of the notification, and Focus / Do not disturb
- [ ] Physical click on the tray icon and in the overflow area, tray menu
- [ ] Scaling of 100, 150 and 200 %, several monitors, taskbar at other positions
- [ ] Sleep and resume in the real app (covered by engine tests only)
- [ ] Automatic start at sign-in. Not switched on during the tests on purpose
- [ ] Update from a real endpoint with a real signature
- [ ] MSVC build and CI
