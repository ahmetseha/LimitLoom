# Contributing

1. Set up the tools with the [Windows guide](docs/development-windows.md).
2. Keep a change small and add a test that fails without it.
3. Run `npm run check` and, for visible changes, `npm run e2e`. Look at every changed reference image before you commit it.

Rules that the checks enforce:

- Design components import only lower design layers. They know no providers, texts or Tauri.
- Only `src/bridge` talks to Tauri. Only `src/design/tokens/tokens.css` contains colors.
- All texts exist in every language. `src/bridge/contract.ts` is generated with `npm run types`.
- Test data stays in `src/test` and never reaches a build.

Code, comments and technical documents are in English. Never commit real account data, tokens or signing keys. By contributing you agree to the [MIT license](LICENSE).
