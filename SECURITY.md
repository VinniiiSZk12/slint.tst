# Security policy

## Scope

This project is a local launcher for an existing Assetto Corsa installation. It is not intended to provide account authentication, remote control, cloud storage, or network services.

## Reporting

Please report suspected vulnerabilities privately through GitHub's repository security advisory feature when available. Do not publish working exploit details in a public issue.

## Development requirements

- Never commit tokens, passwords, private keys, personal configuration, or local logs.
- Keep dependencies minimal and review dependency changes.
- Pin direct dependency versions and commit Cargo.lock for the application.
- Use least-privilege GitHub Actions permissions.
- Do not expose environment variables, secrets, or full local paths in CI logs.
- Review generated release artifacts before publishing.
- Treat files discovered inside a user's Assetto Corsa directory as untrusted input.

## Limitations

No software can be guaranteed free of vulnerabilities. A clean public repository and a successful CI build do not constitute a security audit.
