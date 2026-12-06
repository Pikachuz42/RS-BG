# Security Policy

## Supported versions

Security fixes are applied to the latest `0.4.x` release. Older releases may
receive fixes at the maintainer's discretion.

## Reporting a vulnerability

Please do **not** open a public issue for a security problem.

Use GitHub's private vulnerability reporting:

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability**.
3. Include the affected version, a minimal reproduction, and any relevant log
   excerpt.

If private reporting is unavailable, contact the maintainer through the GitHub
profile before disclosing details publicly.

## Scope

RustBorderless is a local Windows desktop application. It reads local Steam and
Riot metadata, manages Win32 window state, and optionally launches games through
Steam or Riot Client. It does not require a network account or API key.

Please report:

- Memory-safety or process-handling defects in the Win32 code.
- Path traversal or unsafe file handling in configuration/log parsing.
- Privilege or integrity-level bypasses.
- Unexpected network activity.
- Installer or update-chain issues.

Do not include credentials, personal config files, or full local paths in public
reports. Redact them first.
