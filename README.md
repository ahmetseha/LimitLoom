# Limitloom

A small Windows tray app that shows how much of your Codex, Claude Code and Gemini limits is left, and when they reset. It is local, open source and has no account, server or tracking.

Limitloom is not affiliated with OpenAI, Anthropic or Google. [Türkçe kısa başlangıç](docs/tr/baslangic.md)

## Daily use

- Click the tray icon to open the panel, click it again or press Escape to close it. The icon gets a different badge when a limit is low or critical.
- Each meter is divided into the hours or days of its window. The small pointer below it marks how much of the window is left. Fill beyond the pointer means that you use less than an even pace.
- Click a source to see all its limit groups, exact reset times and the source of the data.
- **Start measurement** marks the current values. The panel then shows the difference in percentage points until you finish. It sends no model request. Other sessions of the same account also change the difference.
- Settings contain language (Turkish, English, German), theme (Windows, black, light), remaining or used percentages, order, alerts and quiet hours.

## What a connection needs

Open Settings → Connections and press **Connect**. If a sign-in is needed, a second button opens the official page in your browser.

| Source | Needs | How values arrive |
| --- | --- | --- |
| Codex | Codex CLI or the official VS Code extension, and a ChatGPT sign-in. It signs in the same Codex that you use elsewhere | Limitloom starts `codex app-server` in the background and reads the sign-in type and the limits. An API key sign-in has no subscription limits |
| Claude Code | Claude Code with a Pro or Max subscription | Claude Code passes limits to its status line. A helper stores the two percentages and reset times |
| Gemini | Google's [Antigravity CLI](https://antigravity.google/docs/getting-started/?tab=cli) (`agy`) 1.5.22 or newer, and a Google sign-in | Limitloom runs `agy usage --json` about every 5 minutes |

### Limits of the Claude Code status line

- Limitloom cannot ask Claude Code for a value. New values only arrive while you use it, and only after the first response of a session.
- Either limit can be absent. Limitloom then shows no value instead of a guess.
- The time shown is when the value was seen on this computer. After 10 minutes without a change it is marked as stale.
- **Connect** changes one file outside the app: it adds a `statusLine` entry to `~/.claude/settings.json` (or to the folder in `CLAUDE_CONFIG_DIR`) and first saves a copy as `settings.json.limitloom-backup` next to it. **Disconnect** removes the entry and the copy.
- An existing status line is never replaced. The connection then shows a line for your own script. A file that is a link or contains comments is not changed either.
- After switching to another Claude account, use **Reset local reading** in the connections.

## Data

| Data | Where | How long |
| --- | --- | --- |
| Settings, enabled connections with a random local id | `%LOCALAPPDATA%\studio.seha.limitloom\limitloom.db` | Until you clear it |
| Alert records: connection id, limit, reset time, level | Same database | Until the period ends |
| Last Claude Code percentages and reset times | `%LOCALAPPDATA%\studio.seha.limitloom\claude-bridge` | Until you switch the connection off |
| Copy of your Claude Code settings from before connecting | Next to the original | Until you disconnect |
| Codex and Gemini limits, measurements | Memory | Until you quit |
| Browser engine files of WebView2 | `%LOCALAPPDATA%\studio.seha.limitloom\EBWebView` | Until app data is deleted |

Limitloom does not read or store conversations, prompts, passwords, cookies, tokens or sign-in files. A sign-in happens on the provider's page, and the provider's own tool keeps it. The connected tools talk to their own providers.

## Disconnecting

- **Codex, Gemini:** the process ends and the values disappear. You stay signed in to the tool itself.
- **Claude Code:** the status line entry and the stored values are removed. A line in your own script has to be removed by you.
- **Everything:** Settings → Privacy → Clear local data. Your accounts stay unchanged.
- **Uninstalling** also removes the status line entry.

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
