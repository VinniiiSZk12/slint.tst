# Privacy and data handling

## Policy

GC Launcher is designed to operate locally alongside an existing Assetto Corsa installation. The application must not intentionally transmit user data.

## Prohibited by default

- Telemetry, analytics, usage tracking, advertising identifiers, and fingerprinting.
- Automatic crash reporting or crash-dump uploads.
- Cloud synchronization or remote configuration.
- Unnecessary network requests during normal launcher operation.
- Collection or persistence of account credentials, device identifiers, IP addresses, or hardware fingerprints.
- Logging complete user-specific filesystem paths, environment variables, or arbitrary process output.

## Local data

Any configuration required by the launcher must remain local. The implementation should document each file it reads or writes and why that access is necessary. Temporary files must be limited to an application-owned temporary directory and cleaned up when no longer needed.

## Diagnostics

Diagnostics should be disabled by default where feasible. If enabled, logs must be minimal and sanitized. They must not contain credentials, full personal paths, machine identifiers, or unrelated environment data. The launcher must never upload logs automatically.

## Network behavior

Network access is not part of the initial runtime design. If a future feature requires network access, it must be separately justified, clearly disclosed, narrowly scoped, and disabled unless the user explicitly invokes that feature.

## Repository and build metadata

This repository is public. Git hosting necessarily exposes repository contents and may expose commit timestamps, contributor identity, and other platform metadata. Do not commit personal files, local configuration, screenshots containing private information, logs, crash dumps, tokens, or machine-specific paths.

GitHub Actions may process source code and produce build logs. Workflows must use least-privilege permissions and must not print secrets or upload user files.

## Verification status

This document defines requirements, not proof of implementation. Privacy claims must be checked against source code, dependencies, build workflows, and produced artifacts before each release.
