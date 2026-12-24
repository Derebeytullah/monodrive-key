# Security Policy

monodrive key stores passwords, so security reports are taken seriously.

## Supported versions

Only the latest release receives security fixes.

## Reporting a vulnerability

Please **do not** open a public issue for security problems.

Report it privately through GitHub instead: open the repository's **Security** tab and choose
**Report a vulnerability** (GitHub private vulnerability reporting). Include:

- the affected version (shown on the lock screen) and platform,
- steps to reproduce or a proof of concept,
- the impact you expect.

You should get a reply within a week. Once a fix is released, the report will be credited in the
release notes unless you ask otherwise.

## Scope

In scope: anything that could expose vault contents or the PIN — cryptography, key handling,
memory wiping, clipboard handling, the on-disk database format.

Out of scope: attacks that require an already compromised user account or OS (keyloggers,
debuggers attached to the process, malware with the same privileges as the user).
