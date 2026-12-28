# Architecture

```
Codex CLI ── JSON lines over stdio ─┐
Claude Code ── JSON, one start ─────┼─ adapters ─ events ─► runtime ─► engine ─► ViewState ─► windows, tray, alerts
Antigravity CLI ── JSON, one start ─┘                          │
                                                               └─► SQLite
```

## Parts

| Path | Responsibility |
| --- | --- |
| `src-tauri/core/src/domain` | Pure rules: percentages, risk, periods, alerts, measurement |
| `src-tauri/core/src/application` | `engine.rs` turns events and explicit times into effects. `runtime.rs` owns the only thread that runs it. `ports.rs` lists what it needs |
| `src-tauri/core/src/adapters` | Codex, Claude Code, Antigravity (Gemini), SQLite, clock. `cli.rs` runs tools that answer once per start |
| `src-tauri/src` | Tauri shell: windows, tray, commands, autostart, updates |
| `src/bridge` | `Gateway` interface, its Tauri implementation, state store, generated contract |
| `src/design` | Tokens, atoms, molecules, organisms, templates |
| `src/features`, `src/pages`, `src/app` | Presentation of the state, two windows, composition |

The core has no Tauri dependency. The user interface contains no quota rules: risk, freshness and allowed actions arrive with the state.

## Data flow

1. A source delivers `SourceEvent`s. It never touches state.
2. The runtime puts events, commands and timers into one queue. The engine handles them one by one.
3. Every visible change publishes a complete `ViewState` with a higher `revision`. A window subscribes first, then reads, and ignores older revisions. A lost event is repaired by the next one.
4. Commands return an `AppErrorCode`. Settings are saved before they become visible. `expectedVersion` rejects a change based on old values.

## Transport boundaries

- Codex output is limited to 1 MiB per line, checked and reduced to the fields in `codex/wire.rs`. Error texts of the tool are neither shown nor stored.
- A sign-in runs in a separate process of the provider's tool, ends after 10 minutes at the latest and reports only success or failure. Its address goes to the browser and never into the state.
- Claude Code is started in an empty folder, without the user's settings, tools and API variables, with one `get_usage` line as its whole input.
- The two windows have separate command permissions (`src-tauri/capabilities`). Both can connect tools. The panel cannot change preferences or delete data. The content security policy blocks remote and inline code.
- External links are a fixed list in `src/brand.json`.

## Connection generation

Every connection has a random local id and a generation. Disconnecting or an account change raises the generation. Old values, alert records and running measurement rows lose their link at that moment. Each started source also has a run id, so a late answer of a stopped process is ignored.

## Errors

| Class | Examples | Behavior |
| --- | --- | --- |
| Needs the user | not found, signed out, API key account, incompatible version | One action, no automatic retry |
| Temporary | offline, timeout, lost connection, invalid answer | Retry with growing pauses, last value stays as stale while the identity is certain |
| Local | database damaged or newer | App continues with defaults, never deletes the file on its own |

## Timing

Codex is read every minute while the panel is visible, otherwise every 5 minutes, and 3 seconds after a known reset. A manual refresh has a pause of 15 seconds. A value is stale after 10 minutes without confirmation. Claude Code and Gemini are read every 5 minutes. Durations use a monotonic clock, instants are UTC.

## Storage

SQLite with numbered migrations in transactions (`core/src/adapters/storage`, `core/migrations`). It contains settings, connections and alert records. Limits and measurements are never written to it. The [README](../README.md#privacy) lists all files.
