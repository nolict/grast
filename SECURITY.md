# Security Policy

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Report vulnerabilities privately through GitHub's Private Vulnerability Reporting on the repository's **Security** tab. Describe the affected component (`grast` CLI or `grast-mcp`), reproduction steps, and potential impact.

## Hardening Defaults

- **MCP file-access confinement:** Start `grast-mcp` with `--root <project-dir>` (repeatable) or `GRAST_MCP_ROOT=<dir>` whenever an agent may process untrusted inputs.
- **CLI filesystem sandboxing:** Pass `--no-fs` (or `--fs-root <dir>`) when evaluating untrusted scripts via `grast eval`.
- **Trust boundary:** GTA assets are not distributed here; verify exported assets in game before release.
