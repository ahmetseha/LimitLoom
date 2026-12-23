# Limitloom

A small Windows tray app that shows how much of your Codex and Claude Code limits is left, and when they reset. It is local, open source and has no account, server or tracking.

Limitloom is not affiliated with OpenAI or Anthropic. [Türkçe kısa başlangıç](docs/tr/baslangic.md)

## Daily use

- Click the tray icon to open the panel, click it again or press Escape to close it. The icon gets a different badge when a limit is low or critical.
- Click a source to see all its limit groups, exact reset times and the source of the data.
- **Start measurement** marks the current values. The panel then shows the difference in percentage points until you finish. It sends no model request. Other sessions of the same account also change the difference.
- Settings contain language (Turkish, English, German), theme (Windows, black, light), remaining or used percentages, order, alerts and quiet hours.

## What a connection needs

| Source | Needs | How values arrive |
| --- | --- | --- |
| Codex | Codex CLI, signed in with ChatGPT | Limitloom starts `codex app-server` in the background and reads the sign-in type and the limits. An API key sign-in has no subscription limits |
| Claude Code | Claude Code with a Pro or Max subscription, and a status line entry that you add yourself | Claude Code passes limits to its status line. A helper stores the two percentages and reset times |

### Limits of the Claude Code status line

- Limitloom cannot ask Claude Code for a value. New values only arrive while you use it, and only after the first response of a session.
- Either limit can be absent. Limitloom then shows no value instead of a guess.
- The time shown is when the value was seen on this computer. After 10 minutes without a change it is marked as stale.
- Limitloom never edits your Claude Code configuration. Settings → Connections shows the text to copy, also for an existing status line script.
- After switching to another Claude account, use **Reset local reading** in the connections.

## Data

| Data | Where | How long |
| --- | --- | --- |
| Settings, enabled connections with a random local id | `%LOCALAPPDATA%\studio.seha.limitloom\limitloom.db` | Until you clear it |
| Alert records: connection id, limit, reset time, level | Same database | Until the period ends |
| Last Claude Code percentages and reset times | `%LOCALAPPDATA%\studio.seha.limitloom\claude-bridge` | Until you switch the connection off |
| Codex limits, measurements | Memory | Until you quit |
| Browser engine files of WebView2 | `%LOCALAPPDATA%\studio.seha.limitloom\EBWebView` | Until app data is deleted |

Limitloom does not read or store conversations, prompts, passwords, cookies, tokens or the Codex sign-in file. The connected tools talk to their own providers.

## Disconnecting

- **Codex:** switch it off in the connections. The process ends and its values disappear.
- **Claude Code:** first remove the status line entry you added, then switch the connection off. The stored values are deleted.
- **Everything:** Settings → Privacy → Clear local data. Your Codex and Claude Code accounts and settings stay unchanged.

## Alerts

Alerts are off until you turn them on. There is one per limit, level and period, at 20 % and 5 % remaining by default and when a limit is used up. The first value after a start or a new period never alerts. Stale values never alert. Alerts during quiet hours are dropped, not collected. Without a known reset time, repeated alerts are only prevented until you quit.

## Install on Windows

Requires 64-bit Windows 10 or 11. There is no public download yet. Build the installer as described in the [development guide](docs/development-windows.md). It installs for the current user and needs no administrator rights. The package is not signed yet, so Windows SmartScreen can warn. Updates are off in builds without an update address and key.

## Development

- [Development on Windows](docs/development-windows.md)
- [Architecture](docs/architecture.md) and [decisions](docs/decisions.md)
- Add [a provider](docs/adding-a-provider.md), [a language](docs/adding-a-language.md) or [a theme](docs/adding-a-theme.md)
- [Contributing](CONTRIBUTING.md), [QA](docs/qa.md), [release checklist](docs/release-checklist.md)

License: [MIT](LICENSE)
