# Limitloom

Limitloom is a free, open source Windows tray app that shows how much of your Codex, Claude Code and Gemini usage limits is left and when they reset. Click the icon, look, get back to work.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/panel-dark.png">
  <img src="docs/images/panel-light.png" width="384" alt="The Limitloom panel with example values: Codex has 76% of its 5-hour limit and 64% of its 7-day limit left, Claude Code has 12% and 42%.">
</picture>

It has no account of its own and collects nothing. [Türkçe](README.tr.md)

## Download

**[Download Limitloom for Windows](https://github.com/ahmetseha/LimitLoom/releases/latest/download/Limitloom-Setup.exe)** (64-bit, about 5 MB)

Or install it from a terminal with winget:

```powershell
winget install SehaStudio.Limitloom
```

1. If you downloaded the file, open `Limitloom-Setup.exe`. Limitloom installs for your user only and does not ask for administrator rights.
2. Press **Connect** next to a tool you use. If you are not signed in to it, its official sign-in page opens in your browser.
3. Click the Limitloom icon in the tray whenever you want to see your limits. Windows hides new icons behind the **^** arrow. Drag the icon onto the taskbar to keep it visible.

Limitloom is made for Windows 11. It should also run on 64-bit Windows 10, but that is not tested. If the Microsoft WebView2 runtime is missing, the installer downloads it. Windows 11 already has it.

### If Windows shows a warning

The installer is not code signed yet, so Windows does not know its publisher.

- **The browser says the file is not commonly downloaded:** choose **Keep**.
- **"Windows protected your PC":** choose **More info**, then **Run anyway**.
- **Smart App Control blocked the file:** there is no button to continue. This Windows 11 feature stops most unsigned programs. Please do not turn it off just for Limitloom.

Download Limitloom only from this repository. To check a file first, compare its hash with the `.sha256` file on the [release page](https://github.com/ahmetseha/LimitLoom/releases/latest):

```powershell
Get-FileHash .\Limitloom-Setup.exe
```

With the GitHub CLI you can also confirm that the file was built from this source code by GitHub Actions:

```powershell
gh attestation verify .\Limitloom-Setup.exe --repo ahmetseha/LimitLoom
```

## What each tool needs

| Tool | You need | Read |
| --- | --- | --- |
| Codex | Codex CLI or the official VS Code extension, signed in with ChatGPT | Every 5 minutes, every minute while the panel is open |
| Claude Code | Claude Code in the terminal or the official VS Code extension, with a Claude subscription | Every 5 minutes |
| Gemini | Google's [Antigravity CLI](https://antigravity.google/docs/getting-started/?tab=cli) 1.5.22 or newer, with a Google sign-in | Every 5 minutes |

Limitloom asks these programs for your limits. It sends no prompt, so reading does not use up your limits. API key accounts have no subscription limits and are not supported.

The usage request of Claude Code comes from Anthropic's Agent SDK, which marks it as experimental. If a new version changes it, Limitloom tells you that the version is not supported. It does not guess a value.

## Features

- **Tray icon** that changes its shape when a limit is low or critical
- **Alerts**, if you turn them on: at 20%, at 5% and when a limit is used up, once per period, with quiet hours
- **Measurement:** press the clock before a task and see afterwards how many percentage points it used
- **Settings** for remaining or used values, order, light or black theme, and starting with Windows
- **Languages:** English, Turkish and German

## Questions

**Which limits does it show?** The 5-hour and the 7-day limit, each with the time until it resets. If a provider reports separate limits for some models, they appear too.

**Does it need an API key or my password?** No. It uses the sign-in of the tools on your PC.

**Does it work with tools inside WSL?** No. It finds only tools that are installed in Windows itself.

**Does it support Cursor or GitHub Copilot?** No, only Codex, Claude Code and Gemini. [Why Cursor is left out](docs/decisions.md).

**Is there a version for macOS or Linux?** No.

## Privacy

Limitloom has no server and no tracking. It goes online by itself for one thing only: when you press **Check for updates**, it asks GitHub for the latest version. The connected tools talk to their own providers.

It never reads or stores conversations, prompts, passwords, cookies, tokens or sign-in files. You sign in on the provider's page, and the provider's own tool keeps the sign-in.

| What is stored | Where | Until |
| --- | --- | --- |
| Settings and enabled connections | `%LOCALAPPDATA%\studio.seha.limitloom\limitloom.db` | You clear them |
| Which alerts were already shown | The same file | The limit resets |
| Limits and measurements | Memory only | You quit the app |
| Files of the WebView2 browser engine | `%LOCALAPPDATA%\studio.seha.limitloom\EBWebView` | You delete the app data |

## Update and remove

- **Update:** Settings → About → **Check for updates**. Limitloom installs an update only if its signature is valid.
- **Disconnect a tool:** Settings → Connections. You stay signed in to the tool itself.
- **Remove:** Windows Settings → Apps → Installed apps → Limitloom. Tick the box in the uninstaller to delete your settings too.

## Build it yourself

You need Node.js 24, Rust and the Microsoft C++ Build Tools. The [development guide](docs/development-windows.md) has the details.

```powershell
git clone https://github.com/ahmetseha/LimitLoom.git
cd LimitLoom
npm ci
npm run tauri dev
```

The app uses [Tauri](https://tauri.app), Rust and React. Start with the [architecture](docs/architecture.md). There are guides for adding [a tool](docs/adding-a-provider.md), [a language](docs/adding-a-language.md) or [a theme](docs/adding-a-theme.md).

Bug reports and pull requests are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems [privately](SECURITY.md).

## License

[MIT](LICENSE). Limitloom is an independent project and is not affiliated with OpenAI, Anthropic or Google.
