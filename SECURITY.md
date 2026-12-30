# Security policy

## Reporting a vulnerability

Please report security problems **privately**, not in a public issue,
pull request or discussion:

- On GitHub, open the repository's **Security** tab and choose
  **Report a vulnerability** (GitHub's private vulnerability reporting).
  Only the maintainers see the report.

Include what you can: the version or commit, how to reproduce it (a
statement, a server's answer, a file), what an attacker gains,
and whether it is already known elsewhere.

What happens next:

- The report is acknowledged within **7 days**, with a first assessment
  (whether it is a vulnerability, how severe) within **14 days**.
- The fix is developed in a private security advisory; you are asked
  to check it, and credited in the advisory unless you prefer not to be.
- The advisory is published with the release that fixes it — a CVE is
  requested where one applies — and the release notes name it.  The aim
  is a fix within 90 days of the report; if it takes longer, you are
  told why and when.

Please give us that time before disclosing a problem publicly.

## Supported versions

None yet. Later, the newest release.

## Scope

There is no release yet, and the program itself opens no file, stores nothing and speaks
to no network. In scope today: the C interface between the window and the core
(`crates/ffi`), the rule that merges what devices send (`crates/share/src/merge.rs`), the hub's port and certificates (`crates/hub`), a device's
connection to it (`crates/share/src/reach.rs`), and reading, writing and locking a workbook file (`crates/book/src/file.rs`), none of which the window uses yet, what is built in ([THIRD_PARTY.md](THIRD_PARTY.md)), and this
repository's own workflows. What is opened, stored, sent or received is added
here with the change that brings it.

Known vulnerabilities of what is built in are looked up on every change and once
a week.

Problems of the database or its client belong to
[nucleus's own policy](https://github.com/davidsarosi92/nucleus/security/policy).
