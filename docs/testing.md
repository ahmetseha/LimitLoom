# Testing

## Automated

| Command | Covers |
| --- | --- |
| `npm run check` | Formatting, Clippy, ESLint, types, project rules, unit tests, scenarios with stand-in Codex, Claude Code and Antigravity programs, generated contract, production build without test data |
| `npm run e2e` | Reference images of the panel in 3 languages and 2 themes, forced colors, longer text, right to left, keyboard order, overflow and axe |
| `tools/check-installer.ps1 <setup.exe>` | Install, start and uninstall for the current user. Refuses to run if Limitloom is installed |

CI runs all three on every push. No test needs an account. The reference images depend on Windows fonts.

## Checked by hand

Windows 11 Home 10.0.26300, one 3840 px wide display at 125 %, December 2026:

- Codex Plus and Claude Pro limits of signed-in accounts appear in the panel
- First run, theme and language in both windows, persistence after a restart, second start opens the first instance
- The panel sits at the taskbar, also with the overflow area open
- The Claude Code usage request answers in 0.4 to 1.2 s and causes no model request on a local stand-in server (2.1.347 and 2.1.358)
- Real Codex and Antigravity programs without a sign-in: correct message, no process left
- Ending the app by force leaves no child process
- Upgrade while the app runs: the old process ends, the data stays
- One critical limit causes one Windows notification
- Uninstalling removes program, shortcut and entry, and keeps the user data by default

## Performance

Installed release build with a stand-in Codex, December 2026.

| Value | Result | Target |
| --- | --- | --- |
| Opening the panel, 30 runs | p95 9 ms | < 150 ms |
| Idle CPU over 600 s, panel hidden | 0.1 % of one core | < 1 % |
| Private memory while idle | App 6 MB, WebView2 176 MB | – |

The connected tools need their own memory and CPU, which is not included.

## Open

- [ ] Complete browser sign-ins started from Limitloom for Codex, Claude Code and Gemini
- [ ] Gemini limits of a signed-in account
- [ ] Windows 10, and Windows 11 on ARM
- [ ] Scaling of 100, 150 and 200 %, several monitors, taskbar at other positions or hidden
- [ ] Narrator through panel and settings
- [ ] Sleep and resume, automatic start, Do not disturb
- [ ] Update from a published version to the next one
