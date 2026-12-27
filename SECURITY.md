# Security

## Report a problem

Please do not open a public issue for a security problem. Use [Report a vulnerability](https://github.com/ahmetseha/LimitLoom/security/advisories/new) instead, so that only the maintainer can read it. Describe the affected version and the steps. Leave out real tokens and account data.

Only the latest version receives fixes.

## What Limitloom protects

- **Sign-ins:** the app does not read tokens, cookies or sign-in files. Sign-ins run in the provider's own tool.
- **Started programs:** only native programs from known installation folders and `PATH` are started, without a shell and with fixed arguments. Their output is limited in size and checked. Error texts are not shown or stored.
- **Windows of the app:** they load no remote or inline code. Each window may call only the commands in its own list (`src-tauri/capabilities`).
- **Updates:** an update is installed only if its signature matches the key built into the app.

A program that already runs with your Windows account can change `PATH` or replace the tools themselves. Limitloom cannot protect against that.
