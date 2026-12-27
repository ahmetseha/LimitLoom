# Progress

Last update: 2026-12-27

| Stage | State |
| --- | --- |
| A Risk experiment | Done |
| B Skeleton | Done |
| C Codex | Done. Not tested with a signed-in account |
| D Claude Code | Done, replaced on 2026-12-27 |
| E Daily use | Done |
| F Release candidate | Done locally: unsigned installer, upgrade, performance, CI workflow, documentation. CI has not run, because there is no remote repository |

## Direct connections and new design (2026-12-23)

| Part | State |
| --- | --- |
| Codex: sign-in with ChatGPT from the app | Done. Not completed with a real account |
| Claude Code: connect and disconnect with one button | Done. Tested in temporary folders only |
| Gemini through the Antigravity CLI | Done. Not tested with a signed-in account |
| Panel, connections and first run redesigned | Done |
| Cursor | Left out, see [decisions](decisions.md) |

## Connections in the panel (2026-12-27)

| Part | State |
| --- | --- |
| Claude Code: limits on request instead of the status line, sign-in from the app | Done. Not tested with a signed-in account |
| Connect and sign in directly in the panel, with one press | Done |
| Panel, connections and first run simplified, light window frame removed | Done |
| Panel sits at the taskbar when its icon is in the overflow area | Done |

The version stays at 0.1.0 until the owner asks for a new one.

Results and open points: [qa.md](qa.md). Before a release: [release-checklist.md](release-checklist.md).

Package: `src-tauri/target/release/bundle/nsis/Limitloom_0.1.0_x64-setup.exe`
