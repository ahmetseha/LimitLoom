# Limitloom

A small Windows tray app that shows how much of your Codex, Claude Code and Gemini limits is left, and when they reset. It is local, open source and has no account, server or tracking.

Limitloom is not affiliated with OpenAI, Anthropic or Google. [Türkçe kısa başlangıç](docs/tr/baslangic.md)

## Daily use

- Click the tray icon to open the panel, click it again or press Escape to close it. The icon gets a different badge when a limit is low or critical.
- Each limit is one line with the time until its reset, the share that is left, and a meter.
- Click a source to see all its limit groups, exact reset times and the source of the data.
- The clock button starts a measurement. It marks the current values. The panel then shows the difference in percentage points until you finish. It sends no model request. Other sessions of the same account also change the difference.
- Settings contain language (Turkish, English, German), theme (Windows, black, light), remaining or used percentages, order, alerts and quiet hours.

## What a connection needs

Press **Connect** next to a tool, in the panel or in Settings → Connections. If a sign-in is needed, the official page opens in your browser. The values appear as soon as you are done.

| Source | Needs | How values arrive |
| --- | --- | --- |
| Codex | Codex CLI or the official VS Code extension, and a ChatGPT sign-in. It signs in the same Codex that you use elsewhere | Limitloom starts `codex app-server` in the background and reads the sign-in type and the limits. An API key sign-in has no subscription limits |
| Claude Code | Claude Code in the terminal or its official VS Code extension, and a Claude subscription | Limitloom starts Claude Code about every 5 minutes and asks it for the plan usage. No prompt is sent, and your hooks, plugins and MCP servers do not start |
| Gemini | Google's [Antigravity CLI](https://antigravity.google/docs/getting-started/?tab=cli) (`agy`) 1.5.22 or newer, and a Google sign-in | Limitloom runs `agy usage --json` about every 5 minutes |

The usage request of Claude Code belongs to Anthropic's published Agent SDK, which still marks it as experimental. If a new version changes it, Limitloom says that the version is not supported instead of guessing a value.

Earlier builds added a status line to `~/.claude/settings.json`. Connecting Claude Code removes that entry and its backup copy. A status line of your own is never touched.

## Data

| Data | Where | How long |
| --- | --- | --- |
| Settings, enabled connections with a random local id | `%LOCALAPPDATA%\studio.seha.limitloom\limitloom.db` | Until you clear it |
| Alert records: connection id, limit, reset time, level | Same database | Until the period ends |
| Limits and measurements | Memory | Until you quit |
| Browser engine files of WebView2 | `%LOCALAPPDATA%\studio.seha.limitloom\EBWebView` | Until app data is deleted |

Limitloom does not read or store conversations, prompts, passwords, cookies, tokens or sign-in files. A sign-in happens on the provider's page, and the provider's own tool keeps it. The connected tools talk to their own providers.

## Disconnecting

- **One tool:** its process ends and the values disappear. You stay signed in to the tool itself.
- **Everything:** Settings → Privacy → Clear local data. Your accounts stay unchanged.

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
